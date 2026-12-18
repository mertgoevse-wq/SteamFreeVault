use std::collections::HashMap;
use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde::Deserialize;
use sfv_core::{
    classify_offer, ClassificationInput, Offer, OfferStatus, OwnershipStatus, RegionalAvailability,
    VerificationStatus,
};

use crate::error::ProviderError;
use crate::http::{build_client_for_endpoint, get_text_bounded, get_with_retry};
use crate::traits::{OfferProvider, ProviderHealthReport};

const DEFAULT_STORE_URL: &str = "https://store.steampowered.com";

#[derive(Debug, Deserialize)]
struct FeaturedCategoriesResponse {
    specials: Option<CategoryBlock>,
}

#[derive(Debug, Deserialize)]
struct CategoryBlock {
    items: Vec<FeaturedItem>,
}

#[derive(Debug, Deserialize)]
struct FeaturedItem {
    id: u32,
    name: String,
    discount_percent: Option<u8>,
    original_price: Option<u64>,
    final_price: Option<u64>,
    currency: Option<String>,
    header_image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AppDetailsWrapper {
    success: bool,
    data: Option<AppDetailsData>,
}

#[derive(Debug, Deserialize)]
struct AppDetailsData {
    #[serde(rename = "type")]
    app_type: Option<String>,
    name: Option<String>,
    steam_appid: Option<u32>,
    is_free: Option<bool>,
    short_description: Option<String>,
    developers: Option<Vec<String>>,
    publishers: Option<Vec<String>>,
    header_image: Option<String>,
    fullgame: Option<FullGameRef>,
    price_overview: Option<PriceOverview>,
}

#[derive(Debug, Deserialize)]
struct FullGameRef {
    appid: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PriceOverview {
    currency: Option<String>,
    initial: Option<u64>,
    final_price_alias: Option<u64>,
    #[serde(rename = "final")]
    final_cents: Option<u64>,
    discount_percent: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct SteamStoreDetails {
    pub app_id: u32,
    pub title: String,
    pub content_type: String,
    pub is_free_base: bool,
    pub original_price_cents: Option<u64>,
    pub current_price_cents: Option<u64>,
    pub currency: Option<String>,
    pub discount_percent: Option<u8>,
    pub required_base_app_id: Option<u32>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub short_description: String,
    pub header_image: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SteamStoreProvider {
    client: Client,
    base_url: String,
}

impl SteamStoreProvider {
    pub fn new(base_url: Option<String>) -> Result<Self, ProviderError> {
        let client = build_client_for_endpoint(base_url.as_deref(), 15)?;
        Ok(Self {
            client,
            base_url: base_url.unwrap_or_else(|| DEFAULT_STORE_URL.to_string()),
        })
    }

    pub fn parse_featured_payload(&self, raw_json: &str) -> Result<Vec<Offer>, ProviderError> {
        let parsed: FeaturedCategoriesResponse =
            serde_json::from_str(raw_json).map_err(|e| ProviderError::Parse(e.to_string()))?;
        let now = Utc::now();
        let mut offers = Vec::new();

        if let Some(specials) = parsed.specials {
            for item in specials.items {
                let final_price = item.final_price;
                let discount = item.discount_percent;
                // Only surface genuinely 0-price promotions in discovery.
                if final_price != Some(0) || discount.unwrap_or(0) < 100 {
                    continue;
                }

                let class = classify_offer(&ClassificationInput {
                    title: &item.name,
                    description: "",
                    instructions: "",
                    content_type: "game",
                    provider_type_hint: "game",
                    is_permanently_free_base: false,
                    original_price_cents: item.original_price,
                    current_price_cents: final_price,
                    discount_percent: discount,
                    is_steam_direct_url: true,
                });

                offers.push(Offer {
                    id: format!("steam-app-{}", item.id),
                    steam_app_id: Some(item.id),
                    steam_package_id: None,
                    steam_bundle_id: None,
                    title: item.name,
                    description: String::new(),
                    publisher: None,
                    developer: None,
                    content_type: "game".to_string(),
                    category: class.category,
                    original_price_cents: item.original_price,
                    current_price_cents: final_price,
                    currency: item.currency,
                    discount_percent: discount,
                    starts_at: Some(now),
                    expires_at: None,
                    store_url: format!("https://store.steampowered.com/app/{}/", item.id),
                    image_url: item.header_image,
                    source_provider: self.id().to_string(),
                    regional_availability: RegionalAvailability::Global,
                    ownership_status: OwnershipStatus::Unknown,
                    required_base_app_id: None,
                    status: OfferStatus::Available,
                    last_verified_at: Some(now),
                    verification_status: class.verification,
                    first_seen_at: now,
                    updated_at: now,
                });
            }
        }

        Ok(offers)
    }

    pub fn parse_app_details(
        &self,
        app_id: u32,
        raw_json: &str,
    ) -> Result<Option<SteamStoreDetails>, ProviderError> {
        let map: HashMap<String, AppDetailsWrapper> =
            serde_json::from_str(raw_json).map_err(|e| ProviderError::Parse(e.to_string()))?;
        let Some(wrapper) = map.get(&app_id.to_string()) else {
            return Ok(None);
        };
        if !wrapper.success {
            return Ok(None);
        }
        let Some(data) = &wrapper.data else {
            return Ok(None);
        };

        let price = data.price_overview.as_ref();
        let current_price_cents = price
            .and_then(|p| p.final_cents.or(p.final_price_alias))
            .or_else(|| {
                if data.is_free == Some(true) {
                    Some(0)
                } else {
                    None
                }
            });
        let original_price_cents = price.and_then(|p| p.initial);
        let discount_percent = price.and_then(|p| p.discount_percent);
        let required_base_app_id = data
            .fullgame
            .as_ref()
            .and_then(|fg| fg.appid.as_deref())
            .and_then(|s| s.parse::<u32>().ok());

        Ok(Some(SteamStoreDetails {
            app_id: data.steam_appid.unwrap_or(app_id),
            title: data.name.clone().unwrap_or_default(),
            content_type: data.app_type.clone().unwrap_or_else(|| "game".to_string()),
            is_free_base: data.is_free.unwrap_or(false) && original_price_cents.is_none(),
            original_price_cents,
            current_price_cents,
            currency: price.and_then(|p| p.currency.clone()),
            discount_percent,
            required_base_app_id,
            developer: data.developers.as_ref().and_then(|d| d.first()).cloned(),
            publisher: data.publishers.as_ref().and_then(|p| p.first()).cloned(),
            short_description: data.short_description.clone().unwrap_or_default(),
            header_image: data.header_image.clone(),
        }))
    }

    pub async fn verify_app_details(
        &self,
        app_id: u32,
        region: &str,
    ) -> Result<Option<SteamStoreDetails>, ProviderError> {
        let cc = if region.trim().is_empty() {
            "US"
        } else {
            region.trim()
        };
        let url = format!(
            "{}/api/appdetails?appids={app_id}&cc={cc}&l=english",
            self.base_url.trim_end_matches('/')
        );
        let text = get_text_bounded(&self.client, &url, None, 1).await?;
        self.parse_app_details(app_id, &text)
    }

    /// Enriches a discovered offer against Steam storefront `appdetails` to confirm price == 0 and DLC base game.
    pub async fn enrich_offer(&self, offer: &mut Offer, region: &str) -> Result<(), ProviderError> {
        let Some(app_id) = offer.steam_app_id else {
            return Ok(());
        };
        if let Some(details) = self.verify_app_details(app_id, region).await? {
            if offer.description.is_empty() && !details.short_description.is_empty() {
                offer.description = details.short_description;
            }
            if offer.developer.is_none() {
                offer.developer = details.developer;
            }
            if offer.publisher.is_none() {
                offer.publisher = details.publisher;
            }
            if offer.image_url.is_none() {
                offer.image_url = details.header_image;
            }
            if offer.required_base_app_id.is_none() {
                offer.required_base_app_id = details.required_base_app_id;
            }
            if details.current_price_cents.is_some() {
                offer.current_price_cents = details.current_price_cents;
            }
            if details.original_price_cents.is_some() {
                offer.original_price_cents = details.original_price_cents;
            }
            if details.currency.is_some() {
                offer.currency = details.currency;
            }
            if details.discount_percent.is_some() {
                offer.discount_percent = details.discount_percent;
            }
            offer.content_type.clone_from(&details.content_type);

            let outcome = classify_offer(&ClassificationInput {
                title: &offer.title,
                description: &offer.description,
                instructions: "",
                content_type: &details.content_type,
                provider_type_hint: &offer.content_type,
                is_permanently_free_base: details.is_free_base,
                original_price_cents: offer.original_price_cents,
                current_price_cents: offer.current_price_cents,
                discount_percent: offer.discount_percent,
                is_steam_direct_url: offer
                    .store_url
                    .starts_with("https://store.steampowered.com/"),
            });
            offer.category = outcome.category;
            offer.verification_status = outcome.verification;
            offer.last_verified_at = Some(Utc::now());
            if outcome.verification == VerificationStatus::PriceMismatch {
                offer.status = OfferStatus::Skipped;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl OfferProvider for SteamStoreProvider {
    fn id(&self) -> &'static str {
        "steam_store"
    }

    fn display_name(&self) -> &'static str {
        "Steam Storefront"
    }

    fn requires_api_key(&self) -> bool {
        false
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn rate_limit_note(&self) -> &'static str {
        "Read-only storefront JSON (~200 req / 5 min soft storefront window)"
    }

    fn default_interval_minutes(&self) -> u32 {
        120
    }

    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError> {
        let cc = if region.trim().is_empty() {
            "US"
        } else {
            region.trim()
        };
        let url = format!(
            "{}/api/featuredcategories?cc={cc}&l=english",
            self.base_url.trim_end_matches('/')
        );
        let text = get_text_bounded(&self.client, &url, None, 2).await?;
        self.parse_featured_payload(&text)
    }

    async fn health_check(&self, region: &str) -> Result<ProviderHealthReport, ProviderError> {
        let start = Instant::now();
        let cc = if region.trim().is_empty() {
            "US"
        } else {
            region.trim()
        };
        let url = format!(
            "{}/api/featuredcategories?cc={cc}&l=english",
            self.base_url.trim_end_matches('/')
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
