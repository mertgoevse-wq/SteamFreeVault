/// Explicit offer classification to prevent confusion between different types of "free" games.
///
/// This distinguishes:
/// - Permanent free games (keep forever after claiming)
/// - Promotional free-to-keep offers (limited time, keep forever)
/// - Free-to-play games (always free, no claiming needed)
/// - Demos and trials (limited functionality or time)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferType {
    /// Game is permanently free to claim and keep forever
    PermanentFree,

    /// Limited-time promotion: free to claim now, keep forever
    FreeToKeepPromotion,

    /// Free-to-play game (no claiming needed, always accessible)
    FreeToPlay,

    /// Demo version with limited content
    Demo,

    /// Time-limited trial of full game
    Trial,

    /// Included with subscription service (Prime Gaming, Game Pass, etc.)
    SubscriptionIncluded,

    /// Paid game (not claimable)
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
            Self::FreeToKeepPromotion => 100, // Highest priority: limited time
            Self::PermanentFree => 90,
            Self::SubscriptionIncluded => 80,
            Self::Demo | Self::Trial => 20,
            Self::FreeToPlay => 10, // Low priority: no claiming needed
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
        assert!(OfferType::FreeToKeepPromotion.claim_priority() > OfferType::PermanentFree.claim_priority());
        assert!(OfferType::PermanentFree.claim_priority() > OfferType::SubscriptionIncluded.claim_priority());
        assert!(OfferType::SubscriptionIncluded.claim_priority() > OfferType::FreeToPlay.claim_priority());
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
