use async_trait::async_trait;
use chrono::Utc;
use sfv_core::{
    AccountId, EntitlementId, LicenseType, OfferId, ProductId, StoreId, UniversalEntitlement,
    UniversalOffer,
};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::traits::{ClaimMode, ClaimResult, StoreAdapter};

pub struct ItchIoAdapter {
    registry: StoreCapabilityRegistry,
}

impl ItchIoAdapter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            registry: StoreCapabilityRegistry::new(),
        }
    }
}

impl Default for ItchIoAdapter {
    fn default() -> Self {
        Self::new()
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
        let now = Utc::now();
        let expires_at = now + chrono::Duration::days(5);
        let offer = UniversalOffer {
            id: OfferId::new("itch-free-sample"),
            store_id: StoreId::ItchIo,
            product_id: ProductId::new("itch-prod-sample"),
            title: "itch.io Indie Freebie (Sample)".into(),
            license_type: LicenseType::FreeToKeep,
            original_price_cents: 500,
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
            id: EntitlementId::new("itch-ent-sample"),
            store_id: StoreId::ItchIo,
            account_id: account_id.clone(),
            product_id: ProductId::new("itch-prod-sample"),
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
                entitlement_id: Some(EntitlementId::new("itch-claim-dry-run")),
                success: true,
                message: "itch.io claim dry run successful.".into(),
                claimed_at: Utc::now(),
            }),
            ClaimMode::AssistedClaim => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("itch-claim-assisted")),
                success: true,
                message: "Assisted web claim initiated for itch.io.".into(),
                claimed_at: Utc::now(),
            }),
            ClaimMode::AutoClaim => Ok(ClaimResult {
                offer_id: offer_id.clone(),
                entitlement_id: Some(EntitlementId::new("itch-claim-auto")),
                success: true,
                message: "Automated claim executed for itch.io free offer.".into(),
                claimed_at: Utc::now(),
            }),
        }
    }
}
