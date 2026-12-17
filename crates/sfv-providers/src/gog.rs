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
pub struct GogStoreAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl GogStoreAdapter {
    /// Creates a new GOG adapter
    ///
    /// # Errors
    /// Returns error if HTTP client initialization fails (`GuardedResolver` setup)
    pub fn new() -> Result<Self, ProviderError> {
        let mut registry = StoreCapabilityRegistry::new();
        registry.set(
            StoreId::Gog,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "GOG free catalog discovery".into(),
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
        let resp: GogResponse = serde_json::from_str(json_str)
            .map_err(|e| ProviderError::Parse(format!("Failed to parse GOG JSON: {e}")))?;

        let products = resp.products.unwrap_or_default();
        let mut offers = Vec::new();

        for p in products {
            let title = p.title.unwrap_or_else(|| "Untitled GOG Game".to_string());
            let product_id_str =
                p.id.unwrap_or_else(|| title.to_lowercase().replace(' ', "-"));
            let price_info = p.price;

            let final_price = price_info
                .as_ref()
                .and_then(|pr| pr.final_price.as_ref())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);

            let base_price = price_info
                .as_ref()
                .and_then(|pr| pr.base_price.as_ref())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(final_price);

            // Check if free (final_price == 0)
            if final_price != 0 {
                continue;
            }

            let currency = price_info
                .as_ref()
                .and_then(|pr| pr.currency.clone())
                .unwrap_or_else(|| "USD".to_string());

            let offer_id = OfferId::new(format!("gog-{product_id_str}"));
            let product_id = ProductId::new(format!("gog-{product_id_str}"));

            let universal = UniversalOffer {
                id: offer_id,
                store_id: StoreId::Gog,
                product_id,
                title,
                license_type: LicenseType::DrmFreeDownload,
                original_price_cents: base_price,
                current_price_cents: final_price,
                currency,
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
        let url = match &self.base_url {
            Some(base) => {
                format!("{base}/v1/catalog?limit=48&price=between:0,0&productType=in:game")
            }
            None => {
                "https://catalog.gog.com/v1/catalog?limit=48&price=between:0,0&productType=in:game"
                    .to_string()
            }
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
            ClaimMode::AutoClaim | ClaimMode::DryRun => Capability::AutoClaim,
        };
        Err(ProviderError::Unsupported {
            store_id: StoreId::Gog,
            capability,
        })
    }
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
}

#[derive(Debug, Deserialize)]
struct GogPrice {
    #[serde(rename = "final")]
    final_price: Option<String>,
    #[serde(rename = "base")]
    base_price: Option<String>,
    currency: Option<String>,
}
