use std::sync::OnceLock;
use std::time::Instant;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use regex::Regex;
use reqwest::Client;
use serde::Deserialize;
use sfv_core::{
    classify_offer, ClassificationInput, Offer, OfferStatus, OwnershipStatus, RegionalAvailability,
    VerificationStatus,
};

use crate::error::ProviderError;
use crate::http::{build_client_for_endpoint, get_text_bounded, get_with_retry};
use crate::traits::{OfferProvider, ProviderHealthReport};

const DEFAULT_ITAD_URL: &str = "https://api.isthereanydeal.com";

static APP_ID_RE: OnceLock<Option<Regex>> = OnceLock::new();

fn app_id_re() -> Option<&'static Regex> {
    APP_ID_RE
        .get_or_init(|| Regex::new(r"store\.steampowered\.com/app/(\d+)").ok())
        .as_ref()
}

#[derive(Debug, Deserialize)]
struct ItadGiveaway {
    title: String,
    url: String,
    expiry: Option<String>,
    shop: Option<ItadShop>,
    #[serde(rename = "type")]
    offer_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ItadShop {
    name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ItadProvider {
    client: Client,
    base_url: String,
    api_key: Option<String>,
}

impl ItadProvider {
    pub fn new(api_key: Option<String>, base_url: Option<String>) -> Result<Self, ProviderError> {
        let trimmed_key = api_key.and_then(|k| {
            let t = k.trim().to_string();
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        });
        let client = build_client_for_endpoint(base_url.as_deref(), 15)?;
        Ok(Self {
            client,
            base_url: base_url.unwrap_or_else(|| DEFAULT_ITAD_URL.to_string()),
            api_key: trimmed_key,
        })
    }

    pub fn parse_giveaways(&self, raw_json: &str) -> Result<Vec<Offer>, ProviderError> {
        let items: Vec<ItadGiveaway> =
            serde_json::from_str(raw_json).map_err(|e| ProviderError::Parse(e.to_string()))?;
        let now = Utc::now();
        let mut offers = Vec::new();

        for (idx, item) in items.into_iter().enumerate() {
            let shop_name = item
                .shop
                .as_ref()
                .and_then(|s| s.name.as_deref())
                .unwrap_or("");
            if !shop_name.eq_ignore_ascii_case("steam")
                && !item.url.contains("store.steampowered.com")
            {
                continue;
            }

            let app_id = app_id_re()
                .and_then(|re| re.captures(&item.url))
                .and_then(|c| c.get(1))
                .and_then(|m| m.as_str().parse::<u32>().ok());
            let is_steam_direct = item.url.starts_with("https://store.steampowered.com/");
            let type_hint = item.offer_type.as_deref().unwrap_or("game");

            let class = classify_offer(&ClassificationInput {
                title: &item.title,
                description: "",
                instructions: "",
                content_type: type_hint,
                provider_type_hint: type_hint,
                is_permanently_free_base: false,
                original_price_cents: None,
                current_price_cents: Some(0),
                discount_percent: Some(100),
                is_steam_direct_url: is_steam_direct,
            });

            let expires_at = item
                .expiry
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));

            let status = if let Some(exp) = expires_at {
                if exp <= now {
                    OfferStatus::Expired
                } else {
                    OfferStatus::Available
                }
            } else {
                OfferStatus::Available
            };

            let id = match app_id {
                Some(aid) => format!("itad-app-{aid}"),
                None => format!("itad-idx-{idx}"),
            };

            offers.push(Offer {
                id,
                steam_app_id: app_id,
                steam_package_id: None,
                steam_bundle_id: None,
                title: item.title,
                description: String::new(),
                publisher: None,
                developer: None,
                content_type: type_hint.to_ascii_lowercase(),
                category: class.category,
                original_price_cents: None,
                current_price_cents: Some(0),
                currency: None,
                discount_percent: Some(100),
                starts_at: None,
                expires_at,
                store_url: item.url,
                image_url: None,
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
                first_seen_at: now,
                updated_at: now,
            });
        }

        Ok(offers)
    }
}

#[async_trait]
impl OfferProvider for ItadProvider {
    fn id(&self) -> &'static str {
        "isthereanydeal"
    }

    fn display_name(&self) -> &'static str {
        "IsThereAnyDeal API v2"
    }

    fn requires_api_key(&self) -> bool {
        true
    }

    fn is_configured(&self) -> bool {
        self.api_key.is_some()
    }

    fn rate_limit_note(&self) -> &'static str {
        "Requires user ITAD API key (ITAD-API-Key header)"
    }

    fn default_interval_minutes(&self) -> u32 {
        120
    }

    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError> {
        let Some(key) = &self.api_key else {
            return Err(ProviderError::NotConfigured);
        };
        let country = if region.trim().is_empty() {
            "US"
        } else {
            region.trim()
        };
        let url = format!(
            "{}/giveaways/list/v2?country={country}",
            self.base_url.trim_end_matches('/')
        );
        let text = get_text_bounded(&self.client, &url, Some(("ITAD-API-Key", key)), 2).await?;
        self.parse_giveaways(&text)
    }

    async fn health_check(&self, region: &str) -> Result<ProviderHealthReport, ProviderError> {
        let Some(key) = &self.api_key else {
            return Err(ProviderError::NotConfigured);
        };
        let start = Instant::now();
        let country = if region.trim().is_empty() {
            "US"
        } else {
            region.trim()
        };
        let url = format!(
            "{}/giveaways/list/v2?country={country}",
            self.base_url.trim_end_matches('/')
        );
        let resp = get_with_retry(&self.client, &url, Some(("ITAD-API-Key", key)), 1).await?;
        let status = resp.status();
        let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(0);
        Ok(ProviderHealthReport {
            ok: status.is_success(),
            latency_ms: elapsed,
            message: format!("HTTP {}", status.as_u16()),
        })
    }
}
