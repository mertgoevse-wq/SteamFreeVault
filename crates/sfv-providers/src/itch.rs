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
pub struct ItchIoAdapter {
    client: Client,
    registry: StoreCapabilityRegistry,
    base_url: Option<String>,
}

impl ItchIoAdapter {
    /// Creates a new Itch.io adapter
    ///
    /// # Errors
    /// Returns error if HTTP client initialization fails (`GuardedResolver` setup)
    pub fn new() -> Result<Self, ProviderError> {
        let mut registry = StoreCapabilityRegistry::new();
        registry.set(
            StoreId::ItchIo,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "itch.io free games discovery".into(),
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
        let resp: ItchResponse = serde_json::from_str(json_str)
            .map_err(|e| ProviderError::Parse(format!("Failed to parse itch.io JSON: {e}")))?;

        let games = resp.games.unwrap_or_default();
        let mut offers = Vec::new();

        for g in games {
            let title = g.title.unwrap_or_else(|| "Untitled Itch Game".to_string());
            let id_str =
                g.id.map_or_else(|| title.to_lowercase().replace(' ', "-"), |i| i.to_string());

            let offer_id = OfferId::new(format!("itch-{id_str}"));
            let product_id = ProductId::new(format!("itch-{id_str}"));

            let universal = UniversalOffer {
                id: offer_id,
                store_id: StoreId::ItchIo,
                product_id,
                title,
                license_type: LicenseType::DrmFreeDownload,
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
impl StoreAdapter for ItchIoAdapter {
    fn store_id(&self) -> StoreId {
        StoreId::ItchIo
    }

    fn display_name(&self) -> &'static str {
        "itch.io"
    }

    fn capability_status(&self, capability: Capability) -> CapabilityStatus {
        self.registry.get_capability(StoreId::ItchIo, capability).0
    }

    async fn discover_offers(&self, _region: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let url = match &self.base_url {
            Some(base) => format!("{base}/games/free.json"),
            None => "https://itch.io/games/free.json".to_string(),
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
            store_id: StoreId::ItchIo,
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
            store_id: StoreId::ItchIo,
            capability,
        })
    }
}

#[derive(Debug, Deserialize)]
struct ItchResponse {
    games: Option<Vec<ItchGame>>,
}

#[derive(Debug, Deserialize)]
struct ItchGame {
    id: Option<u64>,
    title: Option<String>,
}
