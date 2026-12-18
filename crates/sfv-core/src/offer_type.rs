use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Canonical typed offer kind covering all 12 Project Aurora offer categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferKind {
    FreeToKeep,
    FreeToPlay,
    FreeWeekend,
    Trial,
    Giveaway,
    ExternalKey,
    DrmFreeDownload,
    SubscriptionAccess,
    DlcGiveaway,
    Bundle,
    Discount,
    #[default]
    Unknown,
}

impl OfferKind {
    /// Returns `true` only when claiming yields a permanent license or direct DRM-free keep.
    #[must_use]
    pub const fn grants_permanent_license(self) -> bool {
        matches!(
            self,
            Self::FreeToKeep | Self::DrmFreeDownload | Self::DlcGiveaway
        )
    }

    /// Returns `true` when temporary or conditional access should never masquerade as permanent free.
    #[must_use]
    pub const fn is_temporary_or_conditional(self) -> bool {
        matches!(
            self,
            Self::FreeWeekend | Self::Trial | Self::SubscriptionAccess
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferTrustLevel {
    VerifiedStorefront,
    AuthorizedAggregator,
    CommunityFeed,
    #[default]
    Unverified,
}

/// Aurora Offer Evidence records provenance, validation timing, trust level, and
/// missing fields for every discovered offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferEvidence {
    pub source: String,
    pub checked_at: DateTime<Utc>,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub trust_level: OfferTrustLevel,
    pub membership_required: Option<String>,
    pub tax_included: Option<bool>,
    pub missing_fields: Vec<String>,
}

impl OfferEvidence {
    #[must_use]
    pub fn is_confirmed_free_opportunity(&self) -> bool {
        self.trust_level != OfferTrustLevel::Unverified
            && self.membership_required.is_none()
            && self.missing_fields.is_empty()
    }
}

/// Explicit offer classification to prevent confusion between different types of "free" games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferType {
    PermanentFree,
    FreeToKeepPromotion,
    FreeToPlay,
    Demo,
    Trial,
    SubscriptionIncluded,
    Paid,
}

impl OfferType {
    /// Returns true if this offer type is worth claiming (user gets permanent access)
    #[must_use]
    pub fn is_claimable(&self) -> bool {
        matches!(
            self,
            Self::PermanentFree | Self::FreeToKeepPromotion | Self::SubscriptionIncluded
        )
    }

    /// Returns true if this is any kind of "free" offer
    #[must_use]
    pub fn is_free(&self) -> bool {
        !matches!(self, Self::Paid)
    }

    /// Returns true if claiming this offer grants permanent ownership
    #[must_use]
    pub fn grants_permanent_ownership(&self) -> bool {
        matches!(self, Self::PermanentFree | Self::FreeToKeepPromotion)
    }

    /// Returns priority for sorting offers (higher = more valuable to claim)
    #[must_use]
    pub fn claim_priority(&self) -> u8 {
        match self {
            Self::FreeToKeepPromotion => 100,
            Self::PermanentFree => 90,
            Self::SubscriptionIncluded => 80,
            Self::Demo | Self::Trial => 20,
            Self::FreeToPlay => 10,
            Self::Paid => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_claimable_types() {
        assert!(OfferType::PermanentFree.is_claimable());
        assert!(OfferType::FreeToKeepPromotion.is_claimable());
        assert!(OfferType::SubscriptionIncluded.is_claimable());

        assert!(!OfferType::FreeToPlay.is_claimable());
        assert!(!OfferType::Demo.is_claimable());
        assert!(!OfferType::Trial.is_claimable());
        assert!(!OfferType::Paid.is_claimable());
    }

    #[test]
    fn test_permanent_ownership() {
        assert!(OfferType::PermanentFree.grants_permanent_ownership());
        assert!(OfferType::FreeToKeepPromotion.grants_permanent_ownership());

        assert!(!OfferType::SubscriptionIncluded.grants_permanent_ownership());
        assert!(!OfferType::FreeToPlay.grants_permanent_ownership());
    }

    #[test]
    fn test_priority_ordering() {
        assert!(
            OfferType::FreeToKeepPromotion.claim_priority()
                > OfferType::PermanentFree.claim_priority()
        );
        assert!(
            OfferType::PermanentFree.claim_priority()
                > OfferType::SubscriptionIncluded.claim_priority()
        );
        assert!(
            OfferType::SubscriptionIncluded.claim_priority()
                > OfferType::FreeToPlay.claim_priority()
        );
        assert!(OfferType::FreeToPlay.claim_priority() > OfferType::Paid.claim_priority());
    }

    #[test]
    fn test_free_classification() {
        assert!(OfferType::PermanentFree.is_free());
        assert!(OfferType::FreeToKeepPromotion.is_free());
        assert!(OfferType::FreeToPlay.is_free());
        assert!(OfferType::Demo.is_free());
        assert!(OfferType::Trial.is_free());
        assert!(OfferType::SubscriptionIncluded.is_free());

        assert!(!OfferType::Paid.is_free());
    }
}
