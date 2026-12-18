use std::time::Instant;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;
use sfv_core::offer_type::{OfferEvidence, OfferKind, OfferTrustLevel};
use sfv_core::price::PriceStatus;
use sfv_core::{
    url_guard::validate_external_url, AccountId, LicenseType, Offer, OfferCategory, OfferId,
    OfferStatus, OwnershipStatus, ProductId, RegionalAvailability, StoreId, UniversalEntitlement,
    UniversalOffer, VerificationStatus,
};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::http::{build_client_for_endpoint, get_text_bounded, get_with_retry};
use crate::traits::{ClaimMode, ClaimResult, OfferProvider, ProviderHealthReport, StoreAdapter};

const EPIC_FREE_PROMOS_URL: &str =
    "https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions";

#[derive(Debug, Clone)]
pub struct EpicStoreAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl EpicStoreAdapter {
    /// Creates a new Epic Store adapter backed by the hardened store HTTP client.
    pub fn new() -> Result<Self, ProviderError> {
        let registry = StoreCapabilityRegistry::new();
        let client = build_client_for_endpoint(None, 15)?;
        Ok(Self {
            client,
            registry,
            base_url: None,
        })
    }

    #[must_use]
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        let url_str = url.into();
        if let Ok(client) = build_client_for_endpoint(Some(&url_str), 15) {
            self.client = client;
        }
        self.base_url = Some(url_str);
        self
    }

    pub fn parse_payload(&self, json_str: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let resp: EpicResponse = serde_json::from_str(json_str)
            .map_err(|e| ProviderError::Parse(format!("Failed to parse Epic JSON: {e}")))?;

        let elements = resp
            .data
            .and_then(|d| d.catalog)
            .and_then(|c| c.search_store)
            .and_then(|s| s.elements)
            .unwrap_or_default();

        let now = Utc::now();
        Ok(elements
            .into_iter()
            .filter_map(|el| parse_epic_element(el, now))
            .collect())
    }

    fn endpoint_url(&self, region: &str) -> String {
        let cc = if region.trim().is_empty() {
            "US"
        } else {
            region.trim()
        };
        match &self.base_url {
            Some(base) => format!(
                "{}/freeGamesPromotions?locale=en-US&country={cc}&allowCountries={cc}",
                base.trim_end_matches('/')
            ),
            None => format!("{EPIC_FREE_PROMOS_URL}?locale=en-US&country={cc}&allowCountries={cc}"),
        }
    }
}

#[async_trait]
impl StoreAdapter for EpicStoreAdapter {
    fn store_id(&self) -> StoreId {
        StoreId::Epic
    }

    fn display_name(&self) -> &'static str {
        "Epic Games Store"
    }

    fn capability_status(&self, capability: Capability) -> CapabilityStatus {
        self.registry.get_capability(StoreId::Epic, capability).0
    }

    async fn discover_offers(&self, region: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let url = self.endpoint_url(region);
        if self.base_url.is_none() {
            validate_external_url(&url)?;
        }
        let body = get_text_bounded(&self.client, &url, None, 2).await?;
        self.parse_payload(&body)
    }

    async fn import_library(
        &self,
        _account_id: &AccountId,
    ) -> Result<Vec<UniversalEntitlement>, ProviderError> {
        Err(ProviderError::Unsupported {
            store_id: StoreId::Epic,
            capability: Capability::LibraryImport,
        })
    }

    async fn execute_claim(
        &self,
        _offer_id: &OfferId,
        mode: ClaimMode,
    ) -> Result<ClaimResult, ProviderError> {
        let capability = match mode {
            ClaimMode::AssistedClaim => Capability::AssistedClaim,
            ClaimMode::AutoClaim | ClaimMode::DryRun => Capability::AuthorizedAutoClaim,
        };
        Err(ProviderError::Unsupported {
            store_id: StoreId::Epic,
            capability,
        })
    }
}

#[async_trait]
impl OfferProvider for EpicStoreAdapter {
    fn id(&self) -> &'static str {
        "epic"
    }

    fn display_name(&self) -> &'static str {
        "Epic Games Store"
    }

    fn requires_api_key(&self) -> bool {
        false
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn rate_limit_note(&self) -> &'static str {
        "Official static freeGamesPromotions JSON feed"
    }

    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError> {
        let universal = self.discover_offers(region).await?;
        let now = Utc::now();
        let cc = if region.trim().is_empty() {
            "GLOBAL".to_string()
        } else {
            region.trim().to_ascii_uppercase()
        };

        let mut offers = Vec::new();
        for item in universal {
            if !item.is_strictly_verified_free() {
                continue;
            }
            let starts_at = item
                .start_time
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let expires_at = item
                .end_time
                .as_deref()
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));

            offers.push(Offer {
                id: item.id.to_string(),
                steam_app_id: None,
                steam_package_id: None,
                steam_bundle_id: None,
                title: item.title,
                description: item.description.unwrap_or_default(),
                publisher: item.publisher,
                developer: item.developer,
                content_type: "game".to_string(),
                category: OfferCategory::FreeToKeep,
                original_price_cents: (item.original_price_cents > 0)
                    .then_some(item.original_price_cents),
                current_price_cents: item.price_status.minor_units(),
                currency: item.price_status.currency_code().map(str::to_string),
                discount_percent: Some(100),
                starts_at,
                expires_at,
                store_url: item
                    .store_url
                    .unwrap_or_else(|| "https://store.epicgames.com/".to_string()),
                image_url: item.image_url,
                source_provider: "epic".to_string(),
                regional_availability: RegionalAvailability::Restricted(vec![cc.clone()]),
                ownership_status: OwnershipStatus::Unknown,
                required_base_app_id: None,
                status: OfferStatus::Available,
                last_verified_at: Some(now),
                verification_status: VerificationStatus::Verified,
                first_seen_at: starts_at.unwrap_or(now),
                updated_at: now,
            });
        }
        Ok(offers)
    }

    async fn health_check(&self, region: &str) -> Result<ProviderHealthReport, ProviderError> {
        let start = Instant::now();
        let url = self.endpoint_url(region);
        if self.base_url.is_none() {
            validate_external_url(&url)?;
        }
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

struct ActivePromoWindow {
    start_date: Option<String>,
    end_date: Option<String>,
    discount_pct: Option<u64>,
}

struct EpicPricingEval {
    price_status: PriceStatus,
    verified: bool,
    currency: String,
    offer_kind: OfferKind,
    original_minor: u64,
    promo_window: Option<ActivePromoWindow>,
    evidence: OfferEvidence,
}

fn evaluate_epic_pricing(
    total: Option<&EpicTotalPrice>,
    promos: Option<&EpicPromotions>,
    now: DateTime<Utc>,
) -> Option<EpicPricingEval> {
    let discount_opt = total.and_then(|tp| tp.discount_price);
    if let Some(cents) = discount_opt {
        if cents != 0 {
            return None;
        }
    }

    let original_opt = total.and_then(|tp| tp.original_price);
    let currency_opt = total
        .and_then(|tp| tp.currency_code.as_deref())
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(str::to_ascii_uppercase);
    let promo_window = extract_active_promo_window(promos, now);

    let mut missing_fields = Vec::new();
    if discount_opt.is_none() {
        missing_fields.push("current_price".to_string());
    }
    if original_opt.is_none() {
        missing_fields.push("original_price".to_string());
    }
    if currency_opt.is_none() {
        missing_fields.push("currency".to_string());
    }
    if promo_window
        .as_ref()
        .and_then(|w| w.end_date.as_ref())
        .is_none()
    {
        missing_fields.push("ends_at".to_string());
    }

    let (price_status, verified, currency, offer_kind) = match (discount_opt, &currency_opt) {
        (Some(0), Some(curr)) => {
            let confirmed_promo = promo_window
                .as_ref()
                .is_some_and(|w| w.discount_pct == Some(0))
                || original_opt.is_some_and(|orig| orig > 0);
            (
                PriceStatus::known_minor(0, curr.as_str(), confirmed_promo),
                confirmed_promo,
                curr.clone(),
                if confirmed_promo {
                    OfferKind::FreeToKeep
                } else {
                    OfferKind::Unknown
                },
            )
        }
        _ => (
            PriceStatus::Unknown,
            false,
            currency_opt.unwrap_or_default(),
            OfferKind::Unknown,
        ),
    };

    let parse_dt = |s: Option<&str>| {
        s.and_then(|raw| DateTime::parse_from_rfc3339(raw).ok())
            .map(|dt| dt.with_timezone(&Utc))
    };
    let evidence = OfferEvidence {
        source: "epic".to_string(),
        checked_at: now,
        starts_at: parse_dt(promo_window.as_ref().and_then(|w| w.start_date.as_deref())),
        ends_at: parse_dt(promo_window.as_ref().and_then(|w| w.end_date.as_deref())),
        trust_level: if verified {
            OfferTrustLevel::VerifiedStorefront
        } else {
            OfferTrustLevel::Unverified
        },
        membership_required: None,
        tax_included: None,
        missing_fields,
    };

    Some(EpicPricingEval {
        price_status,
        verified,
        currency,
        offer_kind,
        original_minor: original_opt
            .and_then(|v| u64::try_from(v).ok())
            .unwrap_or(0),
        promo_window,
        evidence,
    })
}

fn parse_epic_element(el: EpicElement, now: DateTime<Utc>) -> Option<UniversalOffer> {
    let title = el
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Untitled Epic Item")
        .to_string();

    let total = el.price.and_then(|p| p.total_price);
    let eval = evaluate_epic_pricing(total.as_ref(), el.promotions.as_ref(), now)?;

    let slug = el
        .catalog_ns
        .and_then(|ns| ns.mappings)
        .and_then(|mappings| mappings.into_iter().next())
        .and_then(|m| m.page_slug)
        .or(el.product_slug)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| sanitize_slug(&title));

    Some(UniversalOffer {
        id: OfferId::new(format!("epic-{slug}")),
        store_id: StoreId::Epic,
        product_id: ProductId::new(format!("epic-{slug}")),
        title,
        license_type: LicenseType::FreeToKeep,
        original_price_cents: eval.original_minor,
        current_price_cents: 0,
        currency: eval.currency,
        region: "GLOBAL".to_string(),
        verified: eval.verified,
        start_time: eval
            .promo_window
            .as_ref()
            .and_then(|w| w.start_date.clone()),
        end_time: eval.promo_window.and_then(|w| w.end_date),
        discovery_source: Some(sfv_core::DiscoverySourceId::new("epic")),
        redemption_platform: Some(sfv_core::RedemptionPlatformId::new("epic")),
        offer_kind: eval.offer_kind,
        price_status: eval.price_status,
        evidence: Some(eval.evidence),
        store_url: Some(format!("https://store.epicgames.com/en-US/p/{slug}")),
        image_url: select_epic_image(el.key_images.as_deref()),
        description: el.description,
        developer: el.seller.and_then(|s| s.name),
        publisher: None,
        platforms: vec!["Windows".to_string()],
    })
}

fn extract_active_promo_window(
    promos: Option<&EpicPromotions>,
    now: DateTime<Utc>,
) -> Option<ActivePromoWindow> {
    let groups = promos?.promotional_offers.as_ref()?;
    for group in groups {
        let Some(entries) = &group.promotional_offers else {
            continue;
        };
        for entry in entries {
            let active_now = match (
                entry
                    .start_date
                    .as_deref()
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok()),
                entry
                    .end_date
                    .as_deref()
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok()),
            ) {
                (Some(s), Some(e)) => s.with_timezone(&Utc) <= now && e.with_timezone(&Utc) > now,
                _ => true,
            };
            if active_now {
                return Some(ActivePromoWindow {
                    start_date: entry.start_date.clone(),
                    end_date: entry.end_date.clone(),
                    discount_pct: entry
                        .discount_setting
                        .as_ref()
                        .and_then(|ds| ds.discount_percentage),
                });
            }
        }
    }
    None
}

fn select_epic_image(images: Option<&[EpicKeyImage]>) -> Option<String> {
    let list = images?;
    let preferred = ["OfferImageWide", "DieselStoreFrontWide", "Thumbnail"];
    for kind in preferred {
        if let Some(found) = list
            .iter()
            .find(|img| img.image_type.as_deref() == Some(kind))
            .and_then(|img| img.url.as_ref())
        {
            return Some(found.clone());
        }
    }
    list.iter().find_map(|img| img.url.clone())
}

fn sanitize_slug(title: &str) -> String {
    let slug: String = title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    slug.trim_matches('-').to_string()
}

#[derive(Debug, Deserialize)]
struct EpicResponse {
    data: Option<EpicData>,
}

#[derive(Debug, Deserialize)]
struct EpicData {
    #[serde(rename = "Catalog")]
    catalog: Option<EpicCatalog>,
}

#[derive(Debug, Deserialize)]
struct EpicCatalog {
    #[serde(rename = "searchStore")]
    search_store: Option<EpicSearchStore>,
}

#[derive(Debug, Deserialize)]
struct EpicSearchStore {
    elements: Option<Vec<EpicElement>>,
}

#[derive(Debug, Deserialize)]
struct EpicElement {
    title: Option<String>,
    description: Option<String>,
    #[serde(rename = "productSlug")]
    product_slug: Option<String>,
    seller: Option<EpicSeller>,
    #[serde(rename = "keyImages")]
    key_images: Option<Vec<EpicKeyImage>>,
    price: Option<EpicPrice>,
    promotions: Option<EpicPromotions>,
    #[serde(rename = "catalogNs")]
    catalog_ns: Option<EpicCatalogNs>,
}

#[derive(Debug, Deserialize)]
struct EpicSeller {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EpicKeyImage {
    #[serde(rename = "type")]
    image_type: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EpicPromotions {
    #[serde(rename = "promotionalOffers")]
    promotional_offers: Option<Vec<EpicPromoGroup>>,
}

#[derive(Debug, Deserialize)]
struct EpicPromoGroup {
    #[serde(rename = "promotionalOffers")]
    promotional_offers: Option<Vec<EpicPromoEntry>>,
}

#[derive(Debug, Deserialize)]
struct EpicPromoEntry {
    #[serde(rename = "startDate")]
    start_date: Option<String>,
    #[serde(rename = "endDate")]
    end_date: Option<String>,
    #[serde(rename = "discountSetting")]
    discount_setting: Option<EpicDiscountSetting>,
}

#[derive(Debug, Deserialize)]
struct EpicDiscountSetting {
    #[serde(rename = "discountPercentage")]
    discount_percentage: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct EpicPrice {
    #[serde(rename = "totalPrice")]
    total_price: Option<EpicTotalPrice>,
}

#[derive(Debug, Deserialize)]
struct EpicTotalPrice {
    #[serde(rename = "discountPrice")]
    discount_price: Option<i64>,
    #[serde(rename = "originalPrice")]
    original_price: Option<i64>,
    #[serde(rename = "currencyCode")]
    currency_code: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EpicCatalogNs {
    mappings: Option<Vec<EpicMapping>>,
}

#[derive(Debug, Deserialize)]
struct EpicMapping {
    #[serde(rename = "pageSlug")]
    page_slug: Option<String>,
}
