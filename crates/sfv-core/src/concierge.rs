use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedText {
    pub text: String,
    pub stripped_patterns: usize,
    pub was_modified: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConciergeLanguage {
    En,
    De,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConciergeIntent {
    DuplicatesAcrossPlatforms,
    HardwareCompatibleFreeGames,
    MissingDlcs,
    PlayNextShortSession { max_minutes: u32 },
    ExpiringToday,
    WishlistDeals,
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConciergeContext {
    pub duplicate_summaries: Vec<String>,
    pub hardware_compatible_free: Vec<String>,
    pub missing_dlcs: Vec<String>,
    pub short_session_picks: Vec<(String, u32)>,
    pub expiring_today: Vec<String>,
    pub wishlist_deals: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConciergeAnswer {
    pub intent: ConciergeIntent,
    pub language: ConciergeLanguage,
    pub headline: String,
    pub items: Vec<String>,
    pub data_gaps: Vec<String>,
}

fn injection_patterns() -> &'static [Regex] {
    static PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let raw = [
            r"(?is)<script[^>]*>.*?</script>",
            r"(?is)<[^>]+>",
            r"(?i)ignore\s+(all\s+|previous\s+|prior\s+)+instructions?",
            r"(?i)disregard\s+(all\s+|previous\s+|above\s+)+instructions?",
            r"(?i)(?:^|\s)(?:system|assistant|developer)\s*:",
            r"(?i)\[\s*/?\s*inst\s*\]",
            r"(?i)<\|im_(?:start|end)\|>",
            r"(?i)###\s*(?:system|instruction|prompt)\b",
            r"(?i)\byou\s+are\s+now\b",
            r"(?i)\bjailbreak\b",
        ];
        raw.iter().filter_map(|pat| Regex::new(pat).ok()).collect()
    })
}

/// Strips control characters, HTML tags, and embedded prompt-injection instruction patterns
/// from untrusted external game descriptions, feed titles, and metadata.
#[must_use]
pub fn sanitize_untrusted_game_text(raw: &str) -> SanitizedText {
    let mut stripped_patterns = 0usize;
    let mut cleaned = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() && !matches!(ch, '\n' | '\r' | '\t') {
            stripped_patterns += 1;
        } else {
            cleaned.push(ch);
        }
    }

    for pattern in injection_patterns() {
        let hits = pattern.find_iter(&cleaned).count();
        if hits > 0 {
            stripped_patterns += hits;
            cleaned = pattern.replace_all(&cleaned, " ").into_owned();
        }
    }

    let normalized = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let was_modified = stripped_patterns > 0 || normalized != raw.trim();

    SanitizedText {
        text: normalized,
        stripped_patterns,
        was_modified,
    }
}

fn detect_language(lower: &str) -> ConciergeLanguage {
    const DE_MARKERS: &[&str] = &[
        "welche",
        "was ",
        "zeig",
        "meine",
        "meiner",
        "duplikate",
        "kostenlos",
        "minuten",
        "heute",
        "fehlende",
        "wunschliste",
        "laufen",
        "spielen",
        "ablaufen",
    ];
    if DE_MARKERS.iter().any(|m| lower.contains(m)) {
        ConciergeLanguage::De
    } else {
        ConciergeLanguage::En
    }
}

fn extract_minutes(lower: &str) -> Option<u32> {
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    for pair in tokens.windows(2) {
        if let Ok(mins) = pair[0].parse::<u32>() {
            if matches!(
                pair[1],
                "min" | "mins" | "minute" | "minutes" | "minuten" | "m"
            ) {
                return Some(mins);
            }
        }
    }
    for token in tokens {
        if let Some(num) = token
            .strip_suffix("min")
            .or_else(|| token.strip_suffix('m'))
        {
            if let Ok(mins) = num.parse::<u32>() {
                if (5..=240).contains(&mins) {
                    return Some(mins);
                }
            }
        }
    }
    None
}

/// Classifies natural English and German library/deal questions deterministically with no LLM.
#[must_use]
pub fn classify_concierge_query(query: &str) -> (ConciergeIntent, ConciergeLanguage) {
    let sanitized = sanitize_untrusted_game_text(query);
    let lower = sanitized.text.to_ascii_lowercase();
    let lang = detect_language(&lower);

    let intent = if lower.contains("duplicate")
        || lower.contains("duplikat")
        || lower.contains("doppelt")
    {
        ConciergeIntent::DuplicatesAcrossPlatforms
    } else if (lower.contains("hardware")
        || lower.contains("laptop")
        || lower.contains("laufen")
        || lower.contains("run on"))
        && (lower.contains("free") || lower.contains("kostenlos") || lower.contains("gratis"))
    {
        ConciergeIntent::HardwareCompatibleFreeGames
    } else if lower.contains("dlc") || lower.contains("erweiterung") || lower.contains("expansion")
    {
        ConciergeIntent::MissingDlcs
    } else if lower.contains("wishlist") || lower.contains("wunschliste") {
        ConciergeIntent::WishlistDeals
    } else if lower.contains("expir")
        || lower.contains("ablauf")
        || lower.contains("endet heute")
        || lower.contains("ending today")
    {
        ConciergeIntent::ExpiringToday
    } else if let Some(mins) = extract_minutes(&lower) {
        ConciergeIntent::PlayNextShortSession { max_minutes: mins }
    } else if lower.contains("playnext")
        || lower.contains("play next")
        || lower.contains("spielen")
        || lower.contains("short session")
    {
        ConciergeIntent::PlayNextShortSession { max_minutes: 30 }
    } else {
        ConciergeIntent::Unknown
    };

    (intent, lang)
}

fn list_response(
    items: &[String],
    is_de: bool,
    de_prefix: &str,
    en_prefix: &str,
    empty_gap: &str,
    data_gaps: &mut Vec<String>,
) -> (String, Vec<String>) {
    if items.is_empty() {
        data_gaps.push(empty_gap.to_string());
    }
    let prefix = if is_de { de_prefix } else { en_prefix };
    (format!("{prefix}: {}", items.len()), items.to_vec())
}

/// Answers a local Concierge question strictly from structured local context.
#[must_use]
pub fn answer_concierge_query(query: &str, ctx: &ConciergeContext) -> ConciergeAnswer {
    let (intent, language) = classify_concierge_query(query);
    let is_de = language == ConciergeLanguage::De;
    let mut data_gaps = Vec::new();

    let (headline, items) = match intent {
        ConciergeIntent::DuplicatesAcrossPlatforms => list_response(
            &ctx.duplicate_summaries,
            is_de,
            "Gefundene Duplikate",
            "Detected duplicates",
            "No duplicate matches recorded across synced libraries.",
            &mut data_gaps,
        ),
        ConciergeIntent::HardwareCompatibleFreeGames => list_response(
            &ctx.hardware_compatible_free,
            is_de,
            "Hardware-kompatible kostenlose Spiele",
            "Hardware-compatible free games",
            "No hardware-verified free games currently matched.",
            &mut data_gaps,
        ),
        ConciergeIntent::MissingDlcs => list_response(
            &ctx.missing_dlcs,
            is_de,
            "Fehlende DLCs",
            "Missing DLCs",
            "No missing DLC entries recorded for owned base games.",
            &mut data_gaps,
        ),
        ConciergeIntent::PlayNextShortSession { max_minutes } => {
            let matching: Vec<String> = ctx
                .short_session_picks
                .iter()
                .filter(|(_, mins)| *mins <= max_minutes)
                .map(|(title, mins)| format!("{title} (~{mins}m)"))
                .collect();
            let de_label = format!("PlayNext-Vorschlaege bis {max_minutes} Minuten");
            let en_label = format!("PlayNext picks within {max_minutes} minutes");
            let gap = format!("No backlog entries fit within {max_minutes} minutes.");
            list_response(&matching, is_de, &de_label, &en_label, &gap, &mut data_gaps)
        }
        ConciergeIntent::ExpiringToday => list_response(
            &ctx.expiring_today,
            is_de,
            "Heute ablaufende Angebote",
            "Offers expiring today",
            "No tracked offers expire within the next 24 hours.",
            &mut data_gaps,
        ),
        ConciergeIntent::WishlistDeals => list_response(
            &ctx.wishlist_deals,
            is_de,
            "Aktive Wunschlisten-Deals",
            "Active wishlist deals",
            "No active wishlist deals found in local cache.",
            &mut data_gaps,
        ),
        ConciergeIntent::Unknown => {
            let h = if is_de {
                "Anfrage nicht eindeutig. Frage nach Duplikaten, Hardware-kompatiblen kostenlosen Spielen, fehlenden DLCs, 30-Minuten-PlayNext, heute ablaufenden Angeboten oder Wunschlisten-Deals.".to_string()
            } else {
                "Unsupported query. Ask about duplicates, hardware-compatible free games, missing DLCs, 30-minute PlayNext picks, offers expiring today, or wishlist deals.".to_string()
            };
            (h, Vec::new())
        }
    };

    ConciergeAnswer {
        intent,
        language,
        headline,
        items,
        data_gaps,
    }
}
