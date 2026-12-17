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
pub struct EpicStoreAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl EpicStoreAdapter {
    /// Creates a new Epic Store adapter
    ///
    /// # Errors
    /// Returns error if HTTP client initialization fails (`GuardedResolver` setup)
    pub fn new() -> Result<Self, ProviderError> {
        let mut registry = StoreCapabilityRegistry::new();
        registry.set(
            StoreId::Epic,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Epic Games Store free games discovery".into(),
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
        let resp: EpicResponse = serde_json::from_str(json_str)
            .map_err(|e| ProviderError::Parse(format!("Failed to parse Epic JSON: {e}")))?;

        let elements = resp
            .data
            .and_then(|d| d.catalog)
            .and_then(|c| c.search_store)
            .and_then(|s| s.elements)
            .unwrap_or_default();

        let mut offers = Vec::new();
        for el in elements {
            let title = el.title.unwrap_or_else(|| "Untitled Epic Game".to_string());

            let price = el.price.and_then(|p| p.total_price);
            let current_price = price.as_ref().and_then(|tp| tp.discount_price).unwrap_or(0);
            let original_price = price.as_ref().and_then(|tp| tp.original_price).unwrap_or(0);

            // Check if free (discountPrice == 0)
            if current_price != 0 {
                continue;
            }

            let slug = el
                .catalog_ns
                .and_then(|ns| ns.mappings)
                .and_then(|mappings| mappings.into_iter().next())
                .and_then(|m| m.page_slug)
                .unwrap_or_else(|| title.to_lowercase().replace(' ', "-"));

            let offer_id = OfferId::new(format!("epic-{slug}"));
            let product_id = ProductId::new(format!("epic-{slug}"));
            let currency = price
                .and_then(|tp| tp.currency_code)
                .unwrap_or_else(|| "USD".to_string());

            let universal = UniversalOffer {
                id: offer_id,
                store_id: StoreId::Epic,
                product_id,
                title,
                license_type: LicenseType::FreeToKeep,
                original_price_cents: original_price as u64,
                current_price_cents: current_price as u64,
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
        let url = match &self.base_url {
            Some(base) => format!("{base}/freeGamesPromotions?locale=en-US&country={region}&allowCountries={region}"),
            None => format!(
                "https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions?locale=en-US&country={region}&allowCountries={region}"
            ),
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
            ClaimMode::AutoClaim | ClaimMode::DryRun => Capability::AutoClaim,
        };
        Err(ProviderError::Unsupported {
            store_id: StoreId::Epic,
            capability,
        })
    }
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
    price: Option<EpicPrice>,
    #[serde(rename = "catalogNs")]
    catalog_ns: Option<EpicCatalogNs>,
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
