use crate::universal_ids::{
    AccountId, DiscoverySourceId, EntitlementId, OfferId, ProductId, RedemptionPlatformId, StoreId,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseType {
    Permanent,
    Temporary,
    FreeToPlay,
    FreeToKeep,
    Dlc,
    Expansion,
    Soundtrack,
    Bundle,
    ExternalKey,
    Subscription,
    CloudGaming,
    DrmFreeDownload,
    InGameItem,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UniversalOffer {
    pub id: OfferId,
    pub store_id: StoreId,
    pub product_id: ProductId,
    pub title: String,
    pub license_type: LicenseType,
    pub original_price_cents: u64,
    pub current_price_cents: u64,
    pub currency: String,
    pub region: String,
    pub verified: bool,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub discovery_source: Option<DiscoverySourceId>,
    pub redemption_platform: Option<RedemptionPlatformId>,
}

impl Default for UniversalOffer {
    fn default() -> Self {
        Self {
            id: OfferId::new("default"),
            store_id: StoreId::Steam,
            product_id: ProductId::new("default-prod"),
            title: "Default Offer".to_string(),
            license_type: LicenseType::FreeToKeep,
            original_price_cents: 0,
            current_price_cents: 0,
            currency: "USD".to_string(),
            region: "GLOBAL".to_string(),
            verified: false,
            start_time: None,
            end_time: None,
            discovery_source: None,
            redemption_platform: None,
        }
    }
}

impl UniversalOffer {
    #[must_use]
    pub fn is_free_claimable(&self) -> bool {
        self.verified
            && self.current_price_cents == 0
            && matches!(
                self.license_type,
                LicenseType::FreeToKeep
                    | LicenseType::FreeToPlay
                    | LicenseType::Dlc
                    | LicenseType::Expansion
                    | LicenseType::ExternalKey
            )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UniversalEntitlement {
    pub id: EntitlementId,
    pub store_id: StoreId,
    pub account_id: AccountId,
    pub product_id: ProductId,
    pub license_type: LicenseType,
    pub acquired_at: String,
    pub expires_at: Option<String>,
    pub verified: bool,
}
