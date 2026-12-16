use std::fmt::Write as _;

use chrono::Utc;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/mertgoevse-wq/SteamFreeVault/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub checked_at: String,
}

#[derive(Debug, Deserialize)]
struct GithubReleaseDto {
    tag_name: String,
    html_url: String,
    draft: bool,
    prerelease: bool,
}

/// Verifies a downloaded update payload SHA-256 hex digest using exact case-insensitive match.
#[allow(dead_code)]
pub fn verify_update_sha256(payload: &[u8], expected_hex: &str) -> Result<(), String> {
    let trimmed = expected_hex.trim();
    if trimmed.len() != 64 || !trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected SHA-256 digest must be 64 hex characters".to_string());
    }
    let actual_bytes = Sha256::digest(payload);
    // Hex-encoding through `fmt::Write` is infallible: `String`'s writer never
    // returns an error, so discarding the result loses nothing.
    let mut actual_hex = String::with_capacity(actual_bytes.len() * 2);
    for byte in &actual_bytes {
        let _ = write!(actual_hex, "{byte:02x}");
    }
    if !actual_hex.eq_ignore_ascii_case(trimmed) {
        return Err(format!(
            "update integrity mismatch: expected {trimmed}, got {actual_hex}"
        ));
    }
    Ok(())
}

/// Checks if a remote version string is strictly newer than current `major.minor.patch`.
#[must_use]
pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    let parse = |s: &str| -> Option<(u64, u64, u64)> {
        let clean = s.trim().trim_start_matches('v').split('-').next()?;
        let mut parts = clean.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        Some((major, minor, patch))
    };
    match (parse(current), parse(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Detects Linux package-manager installs where the OS owns binary upgrades.
#[must_use]
pub fn is_linux_package_install() -> bool {
    #[cfg(target_os = "linux")]
    {
        if let Ok(exe) = std::env::current_exe() {
            let s = exe.to_string_lossy();
            return s.starts_with("/usr/bin/") || s.starts_with("/usr/local/bin/");
        }
        false
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

pub async fn check_github_release(
    client: &Client,
    api_url: Option<&str>,
    current_version: &str,
) -> Result<UpdateCheckResult, String> {
    let url = api_url.unwrap_or(GITHUB_LATEST_RELEASE_API);
    let resp = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "SteamFreeVault/1.0.0")
        .send()
        .await
        .map_err(|e| format!("failed to contact update endpoint: {e}"))?;

    if resp.status().as_u16() == 404 {
        return Ok(UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: current_version.to_string(),
            update_available: false,
            release_url: Some(
                "https://github.com/mertgoevse-wq/SteamFreeVault/releases".to_string(),
            ),
            checked_at: Utc::now().to_rfc3339(),
        });
    }

    if !resp.status().is_success() {
        return Err(format!(
            "update check returned HTTP {}",
            resp.status().as_u16()
        ));
    }

    let release: GithubReleaseDto = resp
        .json()
        .await
        .map_err(|e| format!("invalid update metadata: {e}"))?;

    if release.draft || release.prerelease {
        return Ok(UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: current_version.to_string(),
            update_available: false,
            release_url: Some(release.html_url),
            checked_at: Utc::now().to_rfc3339(),
        });
    }

    let latest = release.tag_name.trim_start_matches('v').to_string();
    let update_available = is_newer_semver(current_version, &latest);

    Ok(UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: latest,
        update_available,
        release_url: Some(release.html_url),
        checked_at: Utc::now().to_rfc3339(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_tampered_update_payload_digest() {
        let valid_bytes = b"SteamFreeVault-1.0.1-signed-bundle";
        let actual = Sha256::digest(valid_bytes);
        let mut expected = String::with_capacity(actual.len() * 2);
        for byte in &actual {
            let _ = write!(expected, "{byte:02x}");
        }
        assert!(verify_update_sha256(valid_bytes, &expected).is_ok());

        let tampered = b"SteamFreeVault-1.0.1-tampered-bundle";
        assert!(verify_update_sha256(tampered, &expected).is_err());
        assert!(verify_update_sha256(valid_bytes, "not-a-hex-digest").is_err());
    }

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_semver("1.0.0", "1.0.1"));
        assert!(is_newer_semver("1.0.0", "v1.1.0"));
        assert!(!is_newer_semver("1.0.0", "1.0.0"));
        assert!(!is_newer_semver("1.2.0", "1.1.9"));
    }
}
