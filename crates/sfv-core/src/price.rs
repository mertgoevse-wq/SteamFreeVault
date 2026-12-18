use serde::{Deserialize, Serialize};

/// Type-safe price representation that explicitly distinguishes known, unknown,
/// invalid, and not-applicable prices.
///
/// All monetary quantities are stored in exact integer minor units (for example,
/// cents for USD/EUR) to avoid floating-point rounding defects.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PriceStatus {
    Known {
        amount_minor: u64,
        currency: String,
        verified: bool,
    },
    #[default]
    Unknown,
    Invalid {
        raw: String,
    },
    NotApplicable,
}

impl PriceStatus {
    /// Creates a verified known price in exact integer minor units.
    #[must_use]
    pub fn known_minor(amount_minor: u64, currency: impl Into<String>, verified: bool) -> Self {
        let code = currency.into().trim().to_ascii_uppercase();
        if code.is_empty() {
            return Self::Unknown;
        }
        Self::Known {
            amount_minor,
            currency: code,
            verified,
        }
    }

    /// Creates a verified known price in USD cents.
    #[must_use]
    pub fn known_usd_cents(amount_cents: u32) -> Self {
        Self::Known {
            amount_minor: u64::from(amount_cents),
            currency: "USD".to_string(),
            verified: true,
        }
    }

    /// Creates an unverified known price (for example, from an unconfirmed source).
    #[must_use]
    pub fn known_unverified(amount_cents: u32, currency: impl Into<String>) -> Self {
        Self::known_minor(u64::from(amount_cents), currency, false)
    }

    /// Returns `true` only when price is known as zero, currency is explicit, and verified.
    #[must_use]
    pub fn is_verified_free(&self) -> bool {
        matches!(
            self,
            Self::Known {
                amount_minor: 0,
                currency,
                verified: true,
            } if !currency.is_empty()
        )
    }

    /// Returns `true` if the price is known (zero or non-zero).
    #[must_use]
    pub fn is_known(&self) -> bool {
        matches!(self, Self::Known { .. })
    }

    /// Returns the amount in minor units if known.
    #[must_use]
    pub const fn minor_units(&self) -> Option<u64> {
        match self {
            Self::Known { amount_minor, .. } => Some(*amount_minor),
            Self::Unknown | Self::Invalid { .. } | Self::NotApplicable => None,
        }
    }

    /// Backwards-compatible helper returning `u32` cents when representable.
    #[must_use]
    pub fn amount_cents(&self) -> Option<u32> {
        self.minor_units().and_then(|v| u32::try_from(v).ok())
    }

    /// Returns the ISO currency code when price is `Known`.
    #[must_use]
    pub fn currency_code(&self) -> Option<&str> {
        match self {
            Self::Known { currency, .. } => Some(currency.as_str()),
            Self::Unknown | Self::Invalid { .. } | Self::NotApplicable => None,
        }
    }
}

/// Parses a decimal price string (for example `"19.99"`, `"0"`, `"1500"`) into exact
/// integer minor units without floating-point arithmetic.
///
/// Missing input or missing currency yields [`PriceStatus::Unknown`]. Negative,
/// non-numeric, or over-precision strings yield [`PriceStatus::Invalid`].
#[must_use]
pub fn parse_price_minor_units(
    raw: Option<&str>,
    currency: &str,
    decimal_digits: u8,
    verified: bool,
) -> PriceStatus {
    let Some(raw_text) = raw else {
        return PriceStatus::Unknown;
    };
    let trimmed = raw_text.trim();
    if trimmed.is_empty() {
        return PriceStatus::Unknown;
    }
    let currency_clean = currency.trim().to_ascii_uppercase();
    if currency_clean.is_empty() {
        return PriceStatus::Unknown;
    }
    if trimmed.starts_with('-') || trimmed.starts_with('+') {
        return PriceStatus::Invalid {
            raw: trimmed.to_string(),
        };
    }

    let mut parts = trimmed.split('.');
    let whole_str = parts.next().unwrap_or("");
    let frac_opt = parts.next();
    if parts.next().is_some()
        || whole_str.is_empty()
        || !whole_str.bytes().all(|b| b.is_ascii_digit())
    {
        return PriceStatus::Invalid {
            raw: trimmed.to_string(),
        };
    }

    let Ok(whole) = whole_str.parse::<u64>() else {
        return PriceStatus::Invalid {
            raw: trimmed.to_string(),
        };
    };

    let scale = 10u64.saturating_pow(u32::from(decimal_digits));
    let frac_minor = match frac_opt {
        None => 0u64,
        Some(frac) => {
            if decimal_digits == 0
                || frac.is_empty()
                || frac.len() > usize::from(decimal_digits)
                || !frac.bytes().all(|b| b.is_ascii_digit())
            {
                return PriceStatus::Invalid {
                    raw: trimmed.to_string(),
                };
            }
            let Ok(mut val) = frac.parse::<u64>() else {
                return PriceStatus::Invalid {
                    raw: trimmed.to_string(),
                };
            };
            let pad = usize::from(decimal_digits) - frac.len();
            for _ in 0..pad {
                val = val.saturating_mul(10);
            }
            val
        }
    };

    let Some(scaled_whole) = whole.checked_mul(scale) else {
        return PriceStatus::Invalid {
            raw: trimmed.to_string(),
        };
    };
    let Some(amount_minor) = scaled_whole.checked_add(frac_minor) else {
        return PriceStatus::Invalid {
            raw: trimmed.to_string(),
        };
    };

    PriceStatus::Known {
        amount_minor,
        currency: currency_clean,
        verified,
    }
}

/// Computes verifiable savings in minor units strictly when both original and current
/// prices are `Known`, share the exact same currency, `current` is verified, and
/// `original > current`.
#[must_use]
pub fn verifiable_savings_minor(original: &PriceStatus, current: &PriceStatus) -> Option<u64> {
    match (original, current) {
        (
            PriceStatus::Known {
                amount_minor: orig,
                currency: orig_curr,
                ..
            },
            PriceStatus::Known {
                amount_minor: cur,
                currency: cur_curr,
                verified: true,
            },
        ) if orig_curr == cur_curr && orig > cur => Some(orig - cur),
        _ => None,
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
        assert!(!unverified.is_verified_free());
        assert!(unverified.is_known());
        assert_eq!(unverified.amount_cents(), Some(999));
    }
}
