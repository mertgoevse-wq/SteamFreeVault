use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Default media cache budget: 1 GiB.
pub const DEFAULT_MEDIA_CACHE_BUDGET_BYTES: u64 = 1_073_741_824;
/// Default maximum single image download size: 10 MiB.
pub const DEFAULT_MAX_DOWNLOAD_BYTES: usize = 10 * 1024 * 1024;
/// Default maximum decoded pixel dimension (width or height).
pub const DEFAULT_MAX_DIMENSION: u32 = 4096;

#[derive(Debug, Error)]
pub enum MediaCacheError {
    #[error("unsupported media MIME type: {0}")]
    UnsupportedMime(String),

    #[error("media magic bytes ({detected}) do not match declared MIME ({declared})")]
    MagicByteMismatch { declared: String, detected: String },

    #[error("media size {actual} bytes exceeds maximum allowed {max} bytes")]
    DownloadSizeExceeded { actual: usize, max: usize },

    #[error("image dimensions {width}x{height} exceed maximum {max_dimension}px")]
    DimensionExceeded {
        width: u32,
        height: u32,
        max_dimension: u32,
    },

    #[error("invalid or unsupported image header: {0}")]
    InvalidHeader(String),

    #[error("invalid media cache key: {0}")]
    InvalidCacheKey(String),

    #[error("media cache I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaImageFormat {
    Png,
    Jpeg,
    WebP,
}

impl MediaImageFormat {
    #[must_use]
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::WebP => "image/webp",
        }
    }

    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatedImageMeta {
    pub format: MediaImageFormat,
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
    pub byte_size: u64,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaCacheConfig {
    pub root_dir: PathBuf,
    pub max_budget_bytes: u64,
    pub max_download_bytes: usize,
    pub max_dimension: u32,
}

impl MediaCacheConfig {
    #[must_use]
    pub fn with_defaults(root_dir: PathBuf) -> Self {
        Self {
            root_dir,
            max_budget_bytes: DEFAULT_MEDIA_CACHE_BUDGET_BYTES,
            max_download_bytes: DEFAULT_MAX_DOWNLOAD_BYTES,
            max_dimension: DEFAULT_MAX_DIMENSION,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaCacheEntry {
    pub cache_key: String,
    pub source_url: String,
    pub local_rel_path: String,
    pub mime_type: String,
    pub byte_size: u64,
    pub width: u32,
    pub height: u32,
    pub sha256: String,
    pub last_accessed_at: DateTime<Utc>,
    #[serde(skip)]
    access_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaCacheStats {
    pub entry_count: usize,
    pub total_bytes: u64,
    pub budget_bytes: u64,
    pub evicted_count: u64,
}

#[derive(Debug)]
pub struct SafeMediaCache {
    config: MediaCacheConfig,
    entries: HashMap<String, MediaCacheEntry>,
    total_bytes: u64,
    evicted_count: u64,
    next_seq: u64,
}

impl SafeMediaCache {
    pub fn new(config: MediaCacheConfig) -> Result<Self, MediaCacheError> {
        fs::create_dir_all(&config.root_dir)?;
        Ok(Self {
            config,
            entries: HashMap::new(),
            total_bytes: 0,
            evicted_count: 0,
            next_seq: 0,
        })
    }

    pub fn put_validated(
        &mut self,
        cache_key: &str,
        source_url: &str,
        bytes: &[u8],
        declared_mime: Option<&str>,
    ) -> Result<MediaCacheEntry, MediaCacheError> {
        let safe_key = sanitize_cache_key(cache_key)?;
        let meta = validate_media_bytes(
            bytes,
            declared_mime,
            self.config.max_download_bytes,
            self.config.max_dimension,
        )?;
        if meta.byte_size > self.config.max_budget_bytes {
            return Err(MediaCacheError::DownloadSizeExceeded {
                actual: bytes.len(),
                max: usize::try_from(self.config.max_budget_bytes).unwrap_or(usize::MAX),
            });
        }

        if let Some(prev) = self.entries.remove(&safe_key) {
            self.total_bytes = self.total_bytes.saturating_sub(prev.byte_size);
            let old_path = self.config.root_dir.join(&prev.local_rel_path);
            if old_path.exists() {
                fs::remove_file(old_path)?;
            }
        }

        self.evict_for_space(meta.byte_size)?;

        let rel_path = format!("{safe_key}.{}", meta.format.extension());
        let full_path = self.config.root_dir.join(&rel_path);
        fs::write(&full_path, bytes)?;

        self.next_seq = self.next_seq.saturating_add(1);
        let entry = MediaCacheEntry {
            cache_key: safe_key.clone(),
            source_url: source_url.to_string(),
            local_rel_path: rel_path,
            mime_type: meta.mime_type,
            byte_size: meta.byte_size,
            width: meta.width,
            height: meta.height,
            sha256: meta.content_hash,
            last_accessed_at: Utc::now(),
            access_seq: self.next_seq,
        };

        self.total_bytes = self.total_bytes.saturating_add(entry.byte_size);
        self.entries.insert(safe_key, entry.clone());
        Ok(entry)
    }

    /// Performs an offline cache lookup, updating LRU access order when found on disk.
    pub fn get(
        &mut self,
        cache_key: &str,
    ) -> Result<Option<(MediaCacheEntry, Vec<u8>)>, MediaCacheError> {
        let safe_key = sanitize_cache_key(cache_key)?;
        let Some(entry) = self.entries.get_mut(&safe_key) else {
            return Ok(None);
        };
        let full_path = self.config.root_dir.join(&entry.local_rel_path);
        if !full_path.exists() {
            let removed = self.entries.remove(&safe_key);
            if let Some(r) = removed {
                self.total_bytes = self.total_bytes.saturating_sub(r.byte_size);
            }
            return Ok(None);
        }
        let bytes = fs::read(full_path)?;
        self.next_seq = self.next_seq.saturating_add(1);
        entry.last_accessed_at = Utc::now();
        entry.access_seq = self.next_seq;
        Ok(Some((entry.clone(), bytes)))
    }

    #[must_use]
    pub fn stats(&self) -> MediaCacheStats {
        MediaCacheStats {
            entry_count: self.entries.len(),
            total_bytes: self.total_bytes,
            budget_bytes: self.config.max_budget_bytes,
            evicted_count: self.evicted_count,
        }
    }

    pub fn clear(&mut self) -> Result<(), MediaCacheError> {
        for entry in self.entries.values() {
            let path = self.config.root_dir.join(&entry.local_rel_path);
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        self.entries.clear();
        self.total_bytes = 0;
        Ok(())
    }

    fn evict_for_space(&mut self, incoming_bytes: u64) -> Result<(), MediaCacheError> {
        while self.total_bytes.saturating_add(incoming_bytes) > self.config.max_budget_bytes {
            let victim_key = self
                .entries
                .values()
                .min_by_key(|e| (e.access_seq, e.last_accessed_at))
                .map(|e| e.cache_key.clone());
            let Some(key) = victim_key else {
                break;
            };
            if let Some(removed) = self.entries.remove(&key) {
                self.total_bytes = self.total_bytes.saturating_sub(removed.byte_size);
                self.evicted_count = self.evicted_count.saturating_add(1);
                let path = self.config.root_dir.join(&removed.local_rel_path);
                if path.exists() {
                    fs::remove_file(path)?;
                }
            }
        }
        Ok(())
    }
}

fn sanitize_cache_key(raw: &str) -> Result<String, MediaCacheError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 128
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(MediaCacheError::InvalidCacheKey(raw.to_string()));
    }
    Ok(trimmed.to_string())
}

/// Validates downloaded image bytes against bounded size, PNG/JPEG/WebP magic bytes,
/// declared MIME type, and maximum image dimensions.
pub fn validate_media_bytes(
    bytes: &[u8],
    declared_mime: Option<&str>,
    max_download_bytes: usize,
    max_dimension: u32,
) -> Result<ValidatedImageMeta, MediaCacheError> {
    if bytes.len() > max_download_bytes {
        return Err(MediaCacheError::DownloadSizeExceeded {
            actual: bytes.len(),
            max: max_download_bytes,
        });
    }

    let (format, width, height) = detect_format_and_dimensions(bytes)?;

    if let Some(mime_raw) = declared_mime {
        let norm_mime = mime_raw
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let accepted = match norm_mime.as_str() {
            "image/png" => Some(MediaImageFormat::Png),
            "image/jpeg" | "image/jpg" => Some(MediaImageFormat::Jpeg),
            "image/webp" => Some(MediaImageFormat::WebP),
            "" => None,
            other => return Err(MediaCacheError::UnsupportedMime(other.to_string())),
        };
        if let Some(expected_fmt) = accepted {
            if expected_fmt != format {
                return Err(MediaCacheError::MagicByteMismatch {
                    declared: norm_mime,
                    detected: format.mime_type().to_string(),
                });
            }
        }
    }

    if width == 0 || height == 0 {
        return Err(MediaCacheError::InvalidHeader(
            "image dimensions must be positive".to_string(),
        ));
    }
    if width > max_dimension || height > max_dimension {
        return Err(MediaCacheError::DimensionExceeded {
            width,
            height,
            max_dimension,
        });
    }

    Ok(ValidatedImageMeta {
        format,
        mime_type: format.mime_type().to_string(),
        width,
        height,
        byte_size: bytes.len() as u64,
        content_hash: sha256_hex(bytes),
    })
}

fn detect_format_and_dimensions(
    bytes: &[u8],
) -> Result<(MediaImageFormat, u32, u32), MediaCacheError> {
    if bytes.len() >= 24 && bytes[0..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        if &bytes[12..16] != b"IHDR" {
            return Err(MediaCacheError::InvalidHeader(
                "PNG missing IHDR chunk".to_string(),
            ));
        }
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return Ok((MediaImageFormat::Png, width, height));
    }

    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let (width, height) = parse_jpeg_dimensions(bytes)?;
        return Ok((MediaImageFormat::Jpeg, width, height));
    }

    if bytes.len() >= 30 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let (width, height) = parse_webp_dimensions(bytes)?;
        return Ok((MediaImageFormat::WebP, width, height));
    }

    Err(MediaCacheError::InvalidHeader(
        "unrecognized image signature (only PNG, JPEG, and WebP are permitted)".to_string(),
    ))
}

fn parse_jpeg_dimensions(bytes: &[u8]) -> Result<(u32, u32), MediaCacheError> {
    let mut i = 2usize;
    while i + 4 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = usize::from(u16::from_be_bytes([bytes[i], bytes[i + 1]]));
        if seg_len < 2 || i + seg_len > bytes.len() {
            return Err(MediaCacheError::InvalidHeader(
                "truncated JPEG segment".to_string(),
            ));
        }
        if matches!(marker, 0xC0..=0xC3) && seg_len >= 7 {
            let height = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let width = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            return Ok((width, height));
        }
        i += seg_len;
    }
    Err(MediaCacheError::InvalidHeader(
        "JPEG missing SOF dimension marker".to_string(),
    ))
}

fn parse_webp_dimensions(bytes: &[u8]) -> Result<(u32, u32), MediaCacheError> {
    let chunk = &bytes[12..16];
    if chunk == b"VP8X" && bytes.len() >= 30 {
        let w =
            1 + (u32::from(bytes[24]) | (u32::from(bytes[25]) << 8) | (u32::from(bytes[26]) << 16));
        let h =
            1 + (u32::from(bytes[27]) | (u32::from(bytes[28]) << 8) | (u32::from(bytes[29]) << 16));
        return Ok((w, h));
    }
    if chunk == b"VP8 " && bytes.len() >= 30 {
        let w = u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF);
        let h = u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF);
        return Ok((w, h));
    }
    if chunk == b"VP8L" && bytes.len() >= 25 && bytes[20] == 0x2F {
        let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
        let w = (bits & 0x3FFF) + 1;
        let h = ((bits >> 14) & 0x3FFF) + 1;
        return Ok((w, h));
    }
    Err(MediaCacheError::InvalidHeader(
        "unsupported or truncated WebP header".to_string(),
    ))
}

const SHA256_K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

fn compress_sha256_block(state_words: &mut [u32; 8], chunk: &[u8; 64]) {
    let mut sched = [0u32; 64];
    for (idx, word) in sched.iter_mut().take(16).enumerate() {
        let off = idx * 4;
        *word = u32::from_be_bytes([chunk[off], chunk[off + 1], chunk[off + 2], chunk[off + 3]]);
    }
    for idx in 16..64 {
        let s0 = sched[idx - 15].rotate_right(7)
            ^ sched[idx - 15].rotate_right(18)
            ^ (sched[idx - 15] >> 3);
        let s1 = sched[idx - 2].rotate_right(17)
            ^ sched[idx - 2].rotate_right(19)
            ^ (sched[idx - 2] >> 10);
        sched[idx] = sched[idx - 16]
            .wrapping_add(s0)
            .wrapping_add(sched[idx - 7])
            .wrapping_add(s1);
    }

    let [mut va, mut vb, mut vc, mut vd, mut ve, mut vf, mut vg, mut vh] = *state_words;
    for idx in 0..64 {
        let s1 = ve.rotate_right(6) ^ ve.rotate_right(11) ^ ve.rotate_right(25);
        let ch = (ve & vf) ^ ((!ve) & vg);
        let t1 = vh
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA256_K[idx])
            .wrapping_add(sched[idx]);
        let s0 = va.rotate_right(2) ^ va.rotate_right(13) ^ va.rotate_right(22);
        let maj = (va & vb) ^ (va & vc) ^ (vb & vc);
        let t2 = s0.wrapping_add(maj);

        vh = vg;
        vg = vf;
        vf = ve;
        ve = vd.wrapping_add(t1);
        vd = vc;
        vc = vb;
        vb = va;
        va = t1.wrapping_add(t2);
    }
    for (state, delta) in state_words.iter_mut().zip([va, vb, vc, vd, ve, vf, vg, vh]) {
        *state = state.wrapping_add(delta);
    }
}

/// Pure safe Rust SHA-256 hex digest for cache content integrity verification.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    let mut state_words: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let (blocks, _) = padded.as_chunks::<64>();
    for chunk in blocks {
        compress_sha256_block(&mut state_words, chunk);
    }

    let mut out = String::with_capacity(64);
    for word in state_words {
        use std::fmt::Write;
        let _ = write!(&mut out, "{word:08x}");
    }
    out
}
