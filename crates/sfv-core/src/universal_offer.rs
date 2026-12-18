use crate::offer_type::{OfferEvidence, OfferKind};
use crate::price::PriceStatus;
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
    #[serde(default)]
    pub offer_kind: OfferKind,
    #[serde(default)]
    pub price_status: PriceStatus,
    #[serde(default)]
    pub evidence: Option<OfferEvidence>,
    #[serde(default)]
    pub store_url: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub developer: Option<String>,
    #[serde(default)]
    pub publisher: Option<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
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
            currency: String::new(),
            region: "GLOBAL".to_string(),
            verified: false,
            start_time: None,
            end_time: None,
            discovery_source: None,
            redemption_platform: None,
            offer_kind: OfferKind::Unknown,
            price_status: PriceStatus::Unknown,
            evidence: None,
            store_url: None,
            image_url: None,
            description: None,
            developer: None,
            publisher: None,
            platforms: Vec::new(),
        }
    }
}

impl UniversalOffer {
    #[must_use]
    pub fn is_free_claimable(&self) -> bool {
        if !self.verified {
            return false;
        }
        let allowed_license = matches!(
            self.license_type,
            LicenseType::FreeToKeep
                | LicenseType::FreeToPlay
                | LicenseType::Dlc
                | LicenseType::Expansion
                | LicenseType::ExternalKey
                | LicenseType::DrmFreeDownload
        );
        if !allowed_license {
            return false;
        }

        match &self.price_status {
            PriceStatus::Known { .. } => self.price_status.is_verified_free(),
            PriceStatus::Invalid { .. } | PriceStatus::NotApplicable => false,
            PriceStatus::Unknown => {
                // Only legacy struct-literal callers that explicitly set verified=true,
                // current_price_cents=0, and non-empty currency pass without PriceStatus::Known.
                self.current_price_cents == 0 && !self.currency.trim().is_empty()
            }
        }
    }

    #[must_use]
    pub fn is_strictly_verified_free(&self) -> bool {
        self.verified && self.price_status.is_verified_free() && self.is_free_claimable()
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
