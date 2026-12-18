use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;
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

#[derive(Debug, Clone)]
pub struct IndieGalaAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl IndieGalaAdapter {
    /// Creates an `IndieGala` adapter.
    ///
    /// Unconfigured by default until an explicit authorized endpoint is supplied.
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
        let resp: IndieGalaResponse = serde_json::from_str(json_str)
            .map_err(|e| ProviderError::Parse(format!("Failed to parse IndieGala JSON: {e}")))?;

        let freebies = resp.freebies.unwrap_or_default();
        let now = Utc::now();
        let mut offers = Vec::new();

        for f in freebies {
            let title = f
                .title
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .unwrap_or("Untitled IndieGala Freebie")
                .to_string();
            let id_str =
                f.id.filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| sanitize_slug(&title));

            let currency_opt = f
                .currency
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .map(str::to_ascii_uppercase);
            let (price_status, offer_kind) = match (f.price_cents, &currency_opt) {
                (Some(0), Some(curr)) => (
                    PriceStatus::known_minor(0, curr.as_str(), false),
                    OfferKind::Giveaway,
                ),
                (Some(p), _) if p > 0 => continue,
                _ => (PriceStatus::Unknown, OfferKind::Unknown),
            };

            let mut missing_fields = vec!["original_price".to_string()];
            if !price_status.is_known() {
                missing_fields.push("current_price".to_string());
            }
            if currency_opt.is_none() {
                missing_fields.push("currency".to_string());
            }

            let evidence = OfferEvidence {
                source: "indiegala".to_string(),
                checked_at: now,
                starts_at: None,
                ends_at: None,
                trust_level: OfferTrustLevel::Unverified,
                membership_required: None,
                tax_included: None,
                missing_fields,
            };

            offers.push(UniversalOffer {
                id: OfferId::new(format!("indiegala-{id_str}")),
                store_id: StoreId::IndieGala,
                product_id: ProductId::new(format!("indiegala-{id_str}")),
                title,
                license_type: LicenseType::ExternalKey,
                original_price_cents: 0,
                current_price_cents: 0,
                currency: currency_opt.unwrap_or_default(),
                region: "GLOBAL".to_string(),
                verified: false,
                start_time: None,
                end_time: None,
                discovery_source: Some(sfv_core::DiscoverySourceId::new("indiegala")),
                redemption_platform: Some(sfv_core::RedemptionPlatformId::new("indiegala")),
                offer_kind,
                price_status,
                evidence: Some(evidence),
                store_url: Some("https://www.indiegala.com/".to_string()),
                image_url: None,
                description: None,
                developer: None,
                publisher: None,
                platforms: Vec::new(),
            });
        }

        Ok(offers)
    }
}

#[async_trait]
impl StoreAdapter for IndieGalaAdapter {
    fn store_id(&self) -> StoreId {
        StoreId::IndieGala
    }

    fn display_name(&self) -> &'static str {
        "IndieGala Freebies"
    }

    fn capability_status(&self, capability: Capability) -> CapabilityStatus {
        self.registry
            .get_capability(StoreId::IndieGala, capability)
            .0
    }

    async fn discover_offers(&self, _region: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let Some(base) = &self.base_url else {
            return Err(ProviderError::NotConfigured);
        };
        let url = format!("{}/freebies", base.trim_end_matches('/'));
        if !url.starts_with("http://127.0.0.1") && !url.starts_with("http://localhost") {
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
            store_id: StoreId::IndieGala,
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
            store_id: StoreId::IndieGala,
            capability,
        })
    }
}

#[async_trait]
impl OfferProvider for IndieGalaAdapter {
    fn id(&self) -> &'static str {
        "indiegala"
    }

    fn display_name(&self) -> &'static str {
        "IndieGala Freebies"
    }

    fn requires_api_key(&self) -> bool {
        false
    }

    fn is_configured(&self) -> bool {
        self.base_url.is_some()
    }

    fn rate_limit_note(&self) -> &'static str {
        "Configured endpoint or GamerPower PC platform scope"
    }

    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError> {
        if !self.is_configured() {
            return Err(ProviderError::NotConfigured);
        }
        let universal = self.discover_offers(region).await?;
        let now = Utc::now();
        let mut offers = Vec::new();
        for item in universal {
            offers.push(Offer {
                id: item.id.to_string(),
                steam_app_id: None,
                steam_package_id: None,
                steam_bundle_id: None,
                title: item.title,
                description: item.description.unwrap_or_default(),
                publisher: None,
                developer: None,
                content_type: "game".to_string(),
                category: OfferCategory::ExternalKeyGiveaway,
                original_price_cents: None,
                current_price_cents: item.price_status.minor_units(),
                currency: item.price_status.currency_code().map(str::to_string),
                discount_percent: None,
                starts_at: None,
                expires_at: None,
                store_url: item
                    .store_url
                    .unwrap_or_else(|| "https://www.indiegala.com/".to_string()),
                image_url: None,
                source_provider: "indiegala".to_string(),
                regional_availability: RegionalAvailability::Global,
                ownership_status: OwnershipStatus::Unknown,
                required_base_app_id: None,
                status: OfferStatus::Unverified,
                last_verified_at: None,
                verification_status: VerificationStatus::Unverified,
                first_seen_at: now,
                updated_at: now,
            });
        }
        Ok(offers)
    }

    async fn health_check(&self, _region: &str) -> Result<ProviderHealthReport, ProviderError> {
        let Some(base) = &self.base_url else {
            return Err(ProviderError::NotConfigured);
        };
        let start = Instant::now();
        let url = format!("{}/freebies", base.trim_end_matches('/'));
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

fn sanitize_slug(title: &str) -> String {
    let slug: String = title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    slug.trim_matches('-').to_string()
}

#[derive(Debug, Deserialize)]
struct IndieGalaResponse {
    freebies: Option<Vec<IndieGalaItem>>,
}

#[derive(Debug, Deserialize)]
struct IndieGalaItem {
    id: Option<String>,
    title: Option<String>,
    price_cents: Option<u64>,
    currency: Option<String>,
}
