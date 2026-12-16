use async_trait::async_trait;
use sfv_core::{
    AccountId, EntitlementId, Offer, OfferId, StoreId, UniversalEntitlement, UniversalOffer,
};

use crate::capabilities::{Capability, CapabilityStatus};
use crate::error::ProviderError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimMode {
    AutoClaim,
    AssistedClaim,
    DryRun,
}

#[derive(Debug, Clone)]
pub struct ClaimResult {
    pub offer_id: OfferId,
    pub entitlement_id: Option<EntitlementId>,
    pub success: bool,
    pub message: String,
    pub claimed_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct ProviderHealthReport {
    pub ok: bool,
    pub latency_ms: u64,
    pub message: String,
}

#[async_trait]
pub trait OfferProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn requires_api_key(&self) -> bool;
    fn is_configured(&self) -> bool;
    fn rate_limit_note(&self) -> &'static str;
    fn default_interval_minutes(&self) -> u32 {
        120
    }
    async fn fetch_offers(&self, region: &str) -> Result<Vec<Offer>, ProviderError>;
    async fn health_check(&self, region: &str) -> Result<ProviderHealthReport, ProviderError>;
}

#[async_trait]
pub trait StoreAdapter: Send + Sync {
    fn store_id(&self) -> StoreId;
    fn display_name(&self) -> &'static str;
    fn capability_status(&self, capability: Capability) -> CapabilityStatus;

    async fn discover_offers(&self, region: &str) -> Result<Vec<UniversalOffer>, ProviderError>;
    async fn import_library(
        &self,
        account_id: &AccountId,
    ) -> Result<Vec<UniversalEntitlement>, ProviderError>;
    async fn execute_claim(
        &self,
        offer_id: &OfferId,
        mode: ClaimMode,
    ) -> Result<ClaimResult, ProviderError>;
}
