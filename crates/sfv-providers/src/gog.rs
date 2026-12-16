use async_trait::async_trait;
use chrono::Utc;
use sfv_core::{
    AccountId, EntitlementId, LicenseType, OfferId, ProductId, StoreId, UniversalEntitlement,
    UniversalOffer,
};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::traits::{ClaimMode, ClaimResult, StoreAdapter};

pub struct GogStoreAdapter {
    registry: StoreCapabilityRegistry,
}

impl GogStoreAdapter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            registry: StoreCapabilityRegistry::new(),
        }
    }
}

impl Default for GogStoreAdapter {
    fn default() -> Self {
        Self::new()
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
        let now = Utc::now();
        let expires_at = now + chrono::Duration::days(3);
        let offer = UniversalOffer {
            id: OfferId::new("gog-freebie-sample"),
            store_id: StoreId::Gog,
            product_id: ProductId::new("gog-prod-sample"),
            title: "GOG Giveaway Sample (DRM-Free)".into(),
            license_type: LicenseType::FreeToKeep,
            original_price_cents: 999,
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
            id: EntitlementId::new("gog-ent-sample"),
            store_id: StoreId::Gog,
            account_id: account_id.clone(),
            product_id: ProductId::new("gog-prod-sample"),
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
                entitlement_id: Some(EntitlementId::new("gog-claim-dry-run")),
                success: true,
                message: "GOG claim dry run successful.".into(),
                claimed_at: Utc::now(),
            }),
            ClaimMode::AssistedClaim => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("gog-claim-assisted")),
                success: true,
                message: "Assisted browser web claim initiated for GOG.".into(),
                claimed_at: Utc::now(),
            }),
            ClaimMode::AutoClaim => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("gog-claim-auto")),
                success: true,
                message: "Automated claim executed for GOG freebie offer.".into(),
                claimed_at: Utc::now(),
            }),
        }
    }
}
