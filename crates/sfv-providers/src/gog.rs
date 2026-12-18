use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde::Deserialize;
use sfv_core::offer_type::{OfferEvidence, OfferKind, OfferTrustLevel};
use sfv_core::price::parse_price_minor_units;
use sfv_core::{
    url_guard::validate_external_url, AccountId, LicenseType, Offer, OfferCategory, OfferId,
    OfferStatus, OwnershipStatus, ProductId, RegionalAvailability, StoreId, UniversalEntitlement,
    UniversalOffer, VerificationStatus,
};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::http::{build_client_for_endpoint, get_text_bounded, get_with_retry};
use crate::traits::{ClaimMode, ClaimResult, OfferProvider, ProviderHealthReport, StoreAdapter};

const GOG_FREE_CATALOG_URL: &str =
    "https://catalog.gog.com/v1/catalog?limit=48&price=between:0,0&productType=in:game";

#[derive(Debug, Clone)]
pub struct GogStoreAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl GogStoreAdapter {
    /// Creates a new GOG adapter backed by the hardened store HTTP client.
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
        let resp: GogResponse = serde_json::from_str(json_str)
            .map_err(|e| ProviderError::Parse(format!("Failed to parse GOG JSON: {e}")))?;

        let products = resp.products.unwrap_or_default();
        let now = Utc::now();
        Ok(products
            .into_iter()
            .filter_map(|p| parse_gog_product(p, now))
            .collect())
    }

    fn endpoint_url(&self) -> String {
        match &self.base_url {
            Some(base) => format!(
                "{}/v1/catalog?limit=48&price=between:0,0&productType=in:game",
                base.trim_end_matches('/')
            ),
            None => GOG_FREE_CATALOG_URL.to_string(),
        }
    }
}

#[async_trait]
impl StoreAdapter for GogStoreAdapter {
    fn store_id(&self) -> StoreId {
        StoreId::Gog
    }

    fn display_name(&self) -> &'static str {
        "GOG (DRM-Free)"
    }

    fn capability_status(&self, capability: Capability) -> CapabilityStatus {
        self.registry.get_capability(StoreId::Gog, capability).0
    }

    async fn discover_offers(&self, _region: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let url = self.endpoint_url();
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
            store_id: StoreId::Gog,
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
            store_id: StoreId::Gog,
            capability,
        })
    }
}

#[async_trait]
impl OfferProvider for GogStoreAdapter {
    fn id(&self) -> &'static str {
        "gog"
    }

    fn display_name(&self) -> &'static str {
        "GOG (DRM-Free)"
    }

    fn requires_api_key(&self) -> bool {
        false
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn rate_limit_note(&self) -> &'static str {
        "Public catalog.gog.com JSON endpoint"
    }

    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError> {
        let universal = self.discover_offers(region).await?;
        let now = Utc::now();
        let mut offers = Vec::new();
        for item in universal {
            if !item.is_strictly_verified_free() {
                continue;
            }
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
                starts_at: None,
                expires_at: None,
                store_url: item
                    .store_url
                    .unwrap_or_else(|| "https://www.gog.com/".to_string()),
                image_url: item.image_url,
                source_provider: "gog".to_string(),
                regional_availability: RegionalAvailability::Global,
                ownership_status: OwnershipStatus::Unknown,
                required_base_app_id: None,
                status: OfferStatus::Available,
                last_verified_at: Some(now),
                verification_status: VerificationStatus::Verified,
                first_seen_at: now,
                updated_at: now,
            });
        }
        Ok(offers)
    }

    async fn health_check(&self, _region: &str) -> Result<ProviderHealthReport, ProviderError> {
        let start = Instant::now();
        let url = self.endpoint_url();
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

fn parse_gog_price(
    money: Option<&GogMoney>,
    legacy_str: Option<&str>,
    currency: &str,
) -> sfv_core::price::PriceStatus {
    if let Some(amount) = money.and_then(|m| m.amount.as_deref()) {
        return parse_price_minor_units(Some(amount), currency, 2, true);
    }
    if let Some(raw) = legacy_str {
        let decimals = if raw.contains('.') { 2 } else { 0 };
        return parse_price_minor_units(Some(raw), currency, decimals, true);
    }
    sfv_core::price::PriceStatus::Unknown
}

fn parse_gog_product(p: GogProduct, now: chrono::DateTime<Utc>) -> Option<UniversalOffer> {
    let title = p
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Untitled GOG Game")
        .to_string();
    let product_id_str =
        p.id.filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| sanitize_slug(&title));

    let price_info = p.price.as_ref();
    let currency_opt = price_info
        .and_then(|pr| {
            pr.final_money
                .as_ref()
                .and_then(|m| m.currency.as_deref())
                .or(pr.currency.as_deref())
        })
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(str::to_ascii_uppercase);
    let currency_for_parse = currency_opt.as_deref().unwrap_or("");

    let final_status = parse_gog_price(
        price_info.and_then(|pr| pr.final_money.as_ref()),
        price_info.and_then(|pr| pr.final_price.as_deref()),
        currency_for_parse,
    );
    let base_status = parse_gog_price(
        price_info.and_then(|pr| pr.base_money.as_ref()),
        price_info.and_then(|pr| pr.base_price.as_deref()),
        currency_for_parse,
    );

    if let Some(cents) = final_status.minor_units() {
        if cents > 0 {
            return None;
        }
    }

    let mut missing_fields = Vec::new();
    if !final_status.is_known() {
        missing_fields.push("current_price".to_string());
    }
    if !base_status.is_known() {
        missing_fields.push("original_price".to_string());
    }
    if currency_opt.is_none() {
        missing_fields.push("currency".to_string());
    }

    let verified = final_status.is_verified_free();
    let store_url = p
        .store_link
        .filter(|u| u.starts_with("https://"))
        .unwrap_or_else(|| format!("https://www.gog.com/en/game/{product_id_str}"));
    let evidence = OfferEvidence {
        source: "gog".to_string(),
        checked_at: now,
        starts_at: None,
        ends_at: None,
        trust_level: if verified {
            OfferTrustLevel::VerifiedStorefront
        } else {
            OfferTrustLevel::Unverified
        },
        membership_required: None,
        tax_included: None,
        missing_fields,
    };

    Some(UniversalOffer {
        id: OfferId::new(format!("gog-{product_id_str}")),
        store_id: StoreId::Gog,
        product_id: ProductId::new(format!("gog-{product_id_str}")),
        title,
        license_type: LicenseType::DrmFreeDownload,
        original_price_cents: base_status.minor_units().unwrap_or(0),
        current_price_cents: final_status.minor_units().unwrap_or(0),
        currency: currency_opt.unwrap_or_default(),
        region: "GLOBAL".to_string(),
        verified,
        start_time: None,
        end_time: None,
        discovery_source: Some(sfv_core::DiscoverySourceId::new("gog")),
        redemption_platform: Some(sfv_core::RedemptionPlatformId::new("gog")),
        offer_kind: if verified {
            OfferKind::DrmFreeDownload
        } else {
            OfferKind::Unknown
        },
        price_status: final_status,
        evidence: Some(evidence),
        store_url: Some(store_url),
        image_url: p.cover_horizontal.or(p.cover_vertical),
        description: None,
        developer: p.developers.and_then(|d| d.into_iter().next()),
        publisher: p.publishers.and_then(|pb| pb.into_iter().next()),
        platforms: p.operating_systems.unwrap_or_default(),
    })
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
struct GogResponse {
    products: Option<Vec<GogProduct>>,
}

#[derive(Debug, Deserialize)]
struct GogProduct {
    id: Option<String>,
    title: Option<String>,
    price: Option<GogPrice>,
    #[serde(rename = "coverHorizontal")]
    cover_horizontal: Option<String>,
    #[serde(rename = "coverVertical")]
    cover_vertical: Option<String>,
    #[serde(rename = "storeLink")]
    store_link: Option<String>,
    developers: Option<Vec<String>>,
    publishers: Option<Vec<String>>,
    #[serde(rename = "operatingSystems")]
    operating_systems: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct GogPrice {
    #[serde(rename = "final")]
    final_price: Option<String>,
    #[serde(rename = "base")]
    base_price: Option<String>,
    currency: Option<String>,
    #[serde(rename = "finalMoney")]
    final_money: Option<GogMoney>,
    #[serde(rename = "baseMoney")]
    base_money: Option<GogMoney>,
}

#[derive(Debug, Deserialize)]
struct GogMoney {
    amount: Option<String>,
    currency: Option<String>,
}
