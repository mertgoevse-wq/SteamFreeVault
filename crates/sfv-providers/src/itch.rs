use async_trait::async_trait;
use sfv_core::{AccountId, OfferId, StoreId, UniversalEntitlement, UniversalOffer};

use crate::capabilities::{Capability, CapabilityStatus, StoreCapabilityRegistry};
use crate::error::ProviderError;
use crate::traits::{ClaimMode, ClaimResult, StoreAdapter};

#[derive(Debug)]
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
        Err(ProviderError::Unsupported {
            store_id: StoreId::ItchIo,
            capability: Capability::Discovery,
        })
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
