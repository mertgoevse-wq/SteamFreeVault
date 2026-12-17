/// Type-safe price representation that explicitly models "unknown" and "not applicable" states.
///
/// This prevents the common bug of defaulting to 0 on parse failures, which could
/// misclassify paid games as free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriceStatus {
    /// Price is known with certainty
    Known {
        /// Price in cents (USD equivalent)
        amount_cents: u32,
        /// ISO 4217 currency code (e.g., "USD", "EUR")
        currency: String,
        /// Whether this price was verified against the store's authoritative source
        verified: bool,
    },
    /// Price information is not available (API didn't return it, parse failed, etc.)
    Unknown,
    /// Price is not applicable (e.g., free-to-play games, included with subscription)
    NotApplicable,
}

impl PriceStatus {
    /// Creates a verified known price in USD cents
    #[must_use]
    pub fn known_usd_cents(amount_cents: u32) -> Self {
        Self::Known {
            amount_cents,
            currency: "USD".to_string(),
            verified: true,
        }
    }

    /// Creates an unverified known price (e.g., from cached data or estimates)
    pub fn known_unverified(amount_cents: u32, currency: impl Into<String>) -> Self {
        Self::Known {
            amount_cents,
            currency: currency.into(),
            verified: false,
        }
    }

    /// Returns true if this represents a verified zero price (truly free)
    #[must_use]
    pub fn is_verified_free(&self) -> bool {
        matches!(
            self,
            Self::Known {
                amount_cents: 0,
                verified: true,
                ..
            }
        )
    }

    /// Returns true if price is known (whether zero or non-zero)
    #[must_use]
    pub fn is_known(&self) -> bool {
        matches!(self, Self::Known { .. })
    }

    /// Returns the amount in cents if known, None otherwise
    #[must_use]
    pub fn amount_cents(&self) -> Option<u32> {
        match self {
            Self::Known { amount_cents, .. } => Some(*amount_cents),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verified_free() {
        let free = PriceStatus::known_usd_cents(0);
        assert!(free.is_verified_free());
        assert!(free.is_known());
        assert_eq!(free.amount_cents(), Some(0));
    }

    #[test]
    fn test_paid_game() {
        let paid = PriceStatus::known_usd_cents(1999);
        assert!(!paid.is_verified_free());
        assert!(paid.is_known());
        assert_eq!(paid.amount_cents(), Some(1999));
    }

    #[test]
    fn test_unknown_price() {
        let unknown = PriceStatus::Unknown;
        assert!(!unknown.is_verified_free());
        assert!(!unknown.is_known());
        assert_eq!(unknown.amount_cents(), None);
    }

    #[test]
    fn test_not_applicable() {
        let na = PriceStatus::NotApplicable;
        assert!(!na.is_verified_free());
        assert!(!na.is_known());
        assert_eq!(na.amount_cents(), None);
    }

    #[test]
    fn test_unverified_price() {
        let unverified = PriceStatus::known_unverified(999, "EUR");
        assert!(!unverified.is_verified_free()); // Not verified
        assert!(unverified.is_known());
        assert_eq!(unverified.amount_cents(), Some(999));
    }
}
