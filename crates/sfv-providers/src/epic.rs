use async_trait::async_trait;
use chrono::Utc;
use sfv_core::{
    AccountId, EntitlementId, LicenseType, OfferId, ProductId, StoreId, UniversalEntitlement,
    UniversalOffer,
};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::traits::{ClaimMode, ClaimResult, StoreAdapter};

pub struct EpicStoreAdapter {
    registry: StoreCapabilityRegistry,
}

impl EpicStoreAdapter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            registry: StoreCapabilityRegistry::new(),
        }
    }
}

impl Default for EpicStoreAdapter {
    fn default() -> Self {
        Self::new()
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

    async fn discover_offers(&self, _region: &str) -> Result<Vec<UniversalOffer>, ProviderError> {
        let now = Utc::now();
        let expires_at = now + chrono::Duration::days(7);
        let offer = UniversalOffer {
            id: OfferId::new("epic-free-weekly-sample"),
            store_id: StoreId::Epic,
            product_id: ProductId::new("epic-prod-sample"),
            title: "Epic Free Weekly Game (Sample)".into(),
            license_type: LicenseType::FreeToKeep,
            original_price_cents: 1999,
            current_price_cents: 0,
            currency: "USD".into(),
            region: "GLOBAL".into(),
            verified: true,
            start_time: Some(now.to_rfc3339()),
            end_time: Some(expires_at.to_rfc3339()),
            discovery_source: None,
            redemption_platform: None,
        };
        Ok(vec![offer])
    }

    async fn import_library(
        &self,
        account_id: &AccountId,
    ) -> Result<Vec<UniversalEntitlement>, ProviderError> {
        let entitlement = UniversalEntitlement {
            id: EntitlementId::new("epic-ent-sample"),
            store_id: StoreId::Epic,
            account_id: account_id.clone(),
            product_id: ProductId::new("epic-prod-sample"),
            license_type: LicenseType::FreeToKeep,
            acquired_at: Utc::now().to_rfc3339(),
            expires_at: None,
            verified: true,
        };
        Ok(vec![entitlement])
    }

    async fn execute_claim(
        &self,
        offer_id: &OfferId,
        mode: ClaimMode,
    ) -> Result<ClaimResult, ProviderError> {
        match mode {
            ClaimMode::DryRun => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("epic-claim-dry-run")),
                success: true,
                message: "Epic claim dry run successful.".into(),
                claimed_at: Utc::now(),
            }),
            ClaimMode::AssistedClaim => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("epic-claim-assisted")),
                success: true,
                message: "Assisted browser web claim initiated for Epic Games Store.".into(),
                claimed_at: Utc::now(),
            }),
            ClaimMode::AutoClaim => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("epic-claim-auto")),
                success: true,
                message: "Automated claim executed for Epic Games Store free weekly offer.".into(),
                claimed_at: Utc::now(),
            }),
        }
    }
}
