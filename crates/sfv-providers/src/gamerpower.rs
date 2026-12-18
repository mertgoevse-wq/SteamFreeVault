use std::sync::OnceLock;
use std::time::Instant;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime, Utc};
use regex::Regex;
use reqwest::Client;
use serde::Deserialize;
use sfv_core::price::parse_price_minor_units;
use sfv_core::{
    classify_offer, ClassificationInput, Offer, OfferStatus, OwnershipStatus, RegionalAvailability,
    VerificationStatus,
};

use crate::error::ProviderError;
use crate::http::{build_client_for_endpoint, get_text_bounded, get_with_retry};
use crate::traits::{OfferProvider, ProviderHealthReport};

const DEFAULT_BASE_URL: &str = "https://www.gamerpower.com/api";

static STEAM_APP_RE: OnceLock<Option<Regex>> = OnceLock::new();
static STEAM_SUB_RE: OnceLock<Option<Regex>> = OnceLock::new();
static STEAM_BUNDLE_RE: OnceLock<Option<Regex>> = OnceLock::new();

fn app_regex() -> Option<&'static Regex> {
    STEAM_APP_RE
        .get_or_init(|| Regex::new(r"store\.steampowered\.com/app/(\d+)").ok())
        .as_ref()
}

fn sub_regex() -> Option<&'static Regex> {
    STEAM_SUB_RE
        .get_or_init(|| Regex::new(r"store\.steampowered\.com/sub/(\d+)").ok())
        .as_ref()
}

fn bundle_regex() -> Option<&'static Regex> {
    STEAM_BUNDLE_RE
        .get_or_init(|| Regex::new(r"store\.steampowered\.com/bundle/(\d+)").ok())
        .as_ref()
}

#[derive(Debug, Deserialize)]
struct GamerPowerItem {
    id: u64,
    title: String,
    worth: Option<String>,
    thumbnail: Option<String>,
    image: Option<String>,
    description: Option<String>,
    instructions: Option<String>,
    open_giveaway_url: Option<String>,
    published_date: Option<String>,
    #[serde(rename = "type")]
    giveaway_type: Option<String>,
    platforms: Option<String>,
    end_date: Option<String>,
    status: Option<String>,
    gamerpower_url: Option<String>,
    open_giveaway: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GamerPowerProvider {
    client: Client,
    base_url: String,
    platforms: Vec<String>,
}

impl GamerPowerProvider {
    pub fn new(base_url: Option<String>) -> Result<Self, ProviderError> {
        let client = build_client_for_endpoint(base_url.as_deref(), 15)?;
        Ok(Self {
            client,
            base_url: base_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_string()),
            platforms: default_platform_scope(),
        })
    }

    /// Restricts scanning to the given `GamerPower` platform slugs.
    /// Blank entries are dropped; an empty result falls back to `steam`.
    #[must_use]
    pub fn with_platforms(mut self, platforms: Vec<String>) -> Self {
        self.platforms = normalize_platform_scope(platforms);
        self
    }

    #[must_use]
    pub fn platform_scope(&self) -> Vec<String> {
        self.platforms.clone()
    }

    fn platform_query(&self) -> String {
        self.platforms.join(",")
    }

    fn matches_platform_scope(&self, platforms: Option<&str>) -> bool {
        let Some(raw) = platforms else {
            return true;
        };
        let haystack = raw.to_ascii_lowercase();
        self.platforms
            .iter()
            .any(|platform| haystack.contains(platform.as_str()))
    }

    pub fn parse_payload(&self, raw_json: &str) -> Result<Vec<Offer>, ProviderError> {
        let items: Vec<GamerPowerItem> =
            serde_json::from_str(raw_json).map_err(|e| ProviderError::Parse(e.to_string()))?;
        let now = Utc::now();
        let mut offers = Vec::new();

        for item in items {
            if let Some(status) = &item.status {
                if !status.eq_ignore_ascii_case("active") {
                    continue;
                }
            }
            if !self.matches_platform_scope(item.platforms.as_deref()) {
                continue;
            }

            let desc = item.description.clone().unwrap_or_default();
            let inst = item.instructions.clone().unwrap_or_default();
            let combined_text = format!("{desc}\n{inst}");

            let app_id = extract_id(app_regex(), &combined_text);
            let sub_id = extract_id(sub_regex(), &combined_text);
            let bundle_id = extract_id(bundle_regex(), &combined_text);

            let store_url = if let Some(id) = app_id {
                format!("https://store.steampowered.com/app/{id}/")
            } else if let Some(id) = sub_id {
                format!("https://store.steampowered.com/sub/{id}/")
            } else if let Some(id) = bundle_id {
                format!("https://store.steampowered.com/bundle/{id}/")
            } else {
                item.open_giveaway_url
                    .clone()
                    .or(item.open_giveaway.clone())
                    .or(item.gamerpower_url.clone())
                    .unwrap_or_else(|| "https://www.gamerpower.com".to_string())
            };

            let is_steam_direct = store_url.starts_with("https://store.steampowered.com/");
            let original_price_cents = item.worth.as_deref().and_then(parse_usd_worth_cents);
            let type_hint = item.giveaway_type.as_deref().unwrap_or("game");

            let class = classify_offer(&ClassificationInput {
                title: &item.title,
                description: &desc,
                instructions: &inst,
                content_type: type_hint,
                provider_type_hint: type_hint,
                is_permanently_free_base: false,
                original_price_cents,
                current_price_cents: Some(0),
                discount_percent: original_price_cents.map(|_| 100),
                is_steam_direct_url: is_steam_direct,
            });

            let expires_at = item.end_date.as_deref().and_then(parse_gp_datetime);
            let starts_at = item.published_date.as_deref().and_then(parse_gp_datetime);

            let status = if let Some(exp) = expires_at {
                if exp <= now {
                    OfferStatus::Expired
                } else {
                    OfferStatus::Available
                }
            } else {
                OfferStatus::Available
            };

            offers.push(Offer {
                id: format!("gp-{}", item.id),
                steam_app_id: app_id,
                steam_package_id: sub_id,
                steam_bundle_id: bundle_id,
                title: item.title,
                description: desc,
                publisher: None,
                developer: None,
                content_type: type_hint.to_ascii_lowercase(),
                category: class.category,
                original_price_cents,
                current_price_cents: Some(0),
                currency: original_price_cents.map(|_| "USD".to_string()),
                discount_percent: original_price_cents.map(|_| 100),
                starts_at,
                expires_at,
                store_url,
                image_url: item.image.or(item.thumbnail),
                source_provider: self.id().to_string(),
                regional_availability: RegionalAvailability::Global,
                ownership_status: OwnershipStatus::Unknown,
                required_base_app_id: None,
                status,
                last_verified_at: if is_steam_direct
                    && class.verification == VerificationStatus::Verified
                {
                    Some(now)
                } else {
                    None
                },
                verification_status: class.verification,
                first_seen_at: starts_at.unwrap_or(now),
                updated_at: now,
            });
        }

        Ok(offers)
    }
}

#[async_trait]
impl OfferProvider for GamerPowerProvider {
    fn id(&self) -> &'static str {
        "gamerpower"
    }

    fn display_name(&self) -> &'static str {
        "GamerPower"
    }

    fn requires_api_key(&self) -> bool {
        false
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn rate_limit_note(&self) -> &'static str {
        "Public API, ~10 req/s cap, active gamerpower.com attribution required"
    }

    fn default_interval_minutes(&self) -> u32 {
        120
    }

    async fn fetch_offers(&self, _region: &str) -> Result<Vec<Offer>, ProviderError> {
        let url = format!(
            "{}/giveaways?platform={}",
            self.base_url.trim_end_matches('/'),
            self.platform_query()
        );
        let text = get_text_bounded(&self.client, &url, None, 2).await?;
        self.parse_payload(&text)
    }

    async fn health_check(&self, _region: &str) -> Result<ProviderHealthReport, ProviderError> {
        let start = Instant::now();
        let url = format!(
            "{}/worth?platform={}",
            self.base_url.trim_end_matches('/'),
            self.platform_query()
        );
        let resp = get_with_retry(&self.client, &url, None, 1).await?;
        let status = resp.status();
        let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(0);
        Ok(ProviderHealthReport {
            ok: status.is_success(),
            latency_ms: elapsed,
            message: format!("HTTP {}", status.as_u16()),
        })
    }
}

fn default_platform_scope() -> Vec<String> {
    vec!["steam".to_string()]
}

fn normalize_platform_scope(platforms: Vec<String>) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for platform in platforms {
        let slug = platform.trim().to_ascii_lowercase();
        if slug.is_empty() || normalized.contains(&slug) {
            continue;
        }
        normalized.push(slug);
    }
    if normalized.is_empty() {
        default_platform_scope()
    } else {
        normalized
    }
}

fn extract_id(re_opt: Option<&Regex>, haystack: &str) -> Option<u32> {
    let re = re_opt?;
    let caps = re.captures(haystack)?;
    caps.get(1)?.as_str().parse::<u32>().ok()
}

fn parse_usd_worth_cents(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("n/a") {
        return None;
    }
    let cleaned: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    match parse_price_minor_units(Some(&cleaned), "USD", 2, false) {
        sfv_core::PriceStatus::Known { amount_minor, .. } if amount_minor > 0 => Some(amount_minor),
        _ => None,
    }
}

fn parse_gp_datetime(raw: &str) -> Option<DateTime<Utc>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("n/a") {
        return None;
    }
    NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|ndt| ndt.and_utc())
}
