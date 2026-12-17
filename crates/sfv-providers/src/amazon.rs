use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use sfv_core::{
    url_guard::validate_external_url, AccountId, LicenseType, OfferId, ProductId, StoreId,
    UniversalEntitlement, UniversalOffer,
};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::http::{build_http_client, get_with_retry};
use crate::traits::{ClaimMode, ClaimResult, StoreAdapter};

#[derive(Debug, Clone)]
pub struct AmazonGamingAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl AmazonGamingAdapter {
    /// Creates a new Amazon Prime Gaming adapter
    ///
    /// # Errors
    /// Returns error if HTTP client initialization fails (`GuardedResolver` setup)
    pub fn new() -> Result<Self, ProviderError> {
        let mut registry = StoreCapabilityRegistry::new();
        registry.set(
            StoreId::AmazonGaming,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Amazon Prime Gaming free games discovery".into(),
        );
        let client = build_http_client(15)?;
        Ok(Self {
            client,
            registry,
            base_url: None,
        })
    }

    #[must_use]
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    pub fn parse_payload(&self, json_str: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let resp: AmazonResponse = serde_json::from_str(json_str).map_err(|e| {
            ProviderError::Parse(format!("Failed to parse Amazon Gaming JSON: {e}"))
        })?;

        let items = resp.items.unwrap_or_default();
        let mut offers = Vec::new();

        for item in items {
            let title = item
                .title
                .unwrap_or_else(|| "Untitled Prime Game".to_string());
            let id_str = item
                .id
                .unwrap_or_else(|| title.to_lowercase().replace(' ', "-"));

            let offer_id = OfferId::new(format!("amazon-{id_str}"));
            let product_id = ProductId::new(format!("amazon-{id_str}"));

            let universal = UniversalOffer {
                id: offer_id,
                store_id: StoreId::AmazonGaming,
                product_id,
                title,
                license_type: LicenseType::FreeToKeep,
                original_price_cents: 0,
                current_price_cents: 0,
                currency: "USD".to_string(),
                region: "GLOBAL".to_string(),
                verified: true,
                start_time: None,
                end_time: None,
                discovery_source: None,
                redemption_platform: None,
            };

            offers.push(universal);
        }

        Ok(offers)
    }
}

#[async_trait]
impl StoreAdapter for AmazonGamingAdapter {
    fn store_id(&self) -> StoreId {
        StoreId::AmazonGaming
    }

    fn display_name(&self) -> &'static str {
        "Amazon Prime Gaming"
    }

    fn capability_status(&self, capability: Capability) -> CapabilityStatus {
        self.registry
            .get_capability(StoreId::AmazonGaming, capability)
            .0
    }

    async fn discover_offers(&self, _region: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let url = match &self.base_url {
            Some(base) => format!("{base}/loot"),
            None => "https://gaming.amazon.com/loot".to_string(),
        };
        validate_external_url(&url)?;

        let resp = get_with_retry(&self.client, &url, None, 3).await?;
        let body = resp.text().await?;
        self.parse_payload(&body)
    }

    async fn import_library(
        &self,
        _account_id: &AccountId,
    ) -> Result<Vec<UniversalEntitlement>, ProviderError> {
        Err(ProviderError::Unsupported {
            store_id: StoreId::AmazonGaming,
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
            ClaimMode::AutoClaim | ClaimMode::DryRun => Capability::AutoClaim,
        };
        Err(ProviderError::Unsupported {
            store_id: StoreId::AmazonGaming,
            capability,
        })
    }
}

#[derive(Debug, Deserialize)]
struct AmazonResponse {
    items: Option<Vec<AmazonItem>>,
}

#[derive(Debug, Deserialize)]
struct AmazonItem {
    id: Option<String>,
    title: Option<String>,
}
