use serde::{Deserialize, Serialize};

use crate::{BundleId, CanonicalGameId, PriceStatus, StoreId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleItemInput {
    pub canonical_game_id: Option<CanonicalGameId>,
    pub title: String,
    pub item_kind: String,
    pub owned: bool,
    pub wishlisted: bool,
    pub individual_price: PriceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleInput {
    pub bundle_id: BundleId,
    pub title: String,
    pub store_id: StoreId,
    pub bundle_price: PriceStatus,
    pub items: Vec<BundleItemInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleAnalysis {
    pub bundle_id: BundleId,
    pub title: String,
    pub store_id: StoreId,
    pub total_known_items: usize,
    pub owned_count: usize,
    pub missing_count: usize,
    /// Owned ratio in integer basis points (`0..=10_000`, e.g. `3333` = 33.33%).
    pub owned_ratio_bps: u32,
    pub wishlist_match_count: usize,
    /// Wishlist match ratio among known items in basis points (`0..=10_000`).
    pub wishlist_match_ratio_bps: u32,
    pub bundle_price: PriceStatus,
    pub currency: Option<String>,
    pub effective_price_per_missing_minor: Option<u64>,
    pub verifiable_savings_minor: Option<u64>,
    pub all_individual_prices_known: bool,
    pub unpriced_item_count: usize,
    pub recommendation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleComparison {
    pub entries: Vec<BundleAnalysis>,
    pub best_value_bundle_id: Option<BundleId>,
    pub comparable_currency: Option<String>,
    pub comparison_note: String,
}

fn ratio_bps(part: usize, total: usize) -> u32 {
    if total == 0 {
        return 0;
    }
    let scaled = (part as u64).saturating_mul(10_000) / (total as u64);
    u32::try_from(scaled).unwrap_or(10_000)
}

/// Analyzes a game bundle using exact integer minor-unit math.
///
/// Effective price per missing game is computed only when `missing_count > 0` and the
/// bundle price is known. Verifiable savings are computed only when the bundle price is
/// verified and every missing item has a known individual price in the same currency.
#[must_use]
pub fn analyze_bundle(input: &BundleInput) -> BundleAnalysis {
    let total_known_items = input.items.len();
    let owned_count = input.items.iter().filter(|i| i.owned).count();
    let missing_items: Vec<&BundleItemInput> = input.items.iter().filter(|i| !i.owned).collect();
    let missing_count = missing_items.len();
    let wishlist_match_count = input
        .items
        .iter()
        .filter(|i| i.wishlisted && !i.owned)
        .count();

    let owned_ratio_bps = ratio_bps(owned_count, total_known_items);
    let wishlist_match_ratio_bps = ratio_bps(wishlist_match_count, total_known_items);
    let currency = input.bundle_price.currency_code().map(str::to_string);

    let effective_price_per_missing_minor = match (&input.bundle_price, missing_count) {
        (PriceStatus::Known { amount_minor, .. }, n) if n > 0 => Some(*amount_minor / (n as u64)),
        _ => None,
    };

    let mut unpriced_item_count = 0usize;
    let mut missing_sum_minor: u64 = 0;
    let mut currency_mismatch = false;

    for item in &missing_items {
        match &item.individual_price {
            PriceStatus::Known {
                amount_minor,
                currency: item_curr,
                ..
            } => {
                if let Some(bundle_curr) = currency.as_deref() {
                    if item_curr != bundle_curr {
                        currency_mismatch = true;
                    }
                }
                missing_sum_minor = missing_sum_minor.saturating_add(*amount_minor);
            }
            PriceStatus::Unknown | PriceStatus::Invalid { .. } | PriceStatus::NotApplicable => {
                unpriced_item_count += 1;
            }
        }
    }

    let all_individual_prices_known = unpriced_item_count == 0 && !currency_mismatch;
    let verifiable_savings_minor = match &input.bundle_price {
        PriceStatus::Known {
            amount_minor,
            verified: true,
            ..
        } if all_individual_prices_known
            && missing_count > 0
            && missing_sum_minor > *amount_minor =>
        {
            Some(missing_sum_minor - *amount_minor)
        }
        _ => None,
    };

    let recommendation = build_bundle_recommendation(
        total_known_items,
        owned_count,
        missing_count,
        wishlist_match_count,
        verifiable_savings_minor,
    );

    BundleAnalysis {
        bundle_id: input.bundle_id.clone(),
        title: input.title.clone(),
        store_id: input.store_id.clone(),
        total_known_items,
        owned_count,
        missing_count,
        owned_ratio_bps,
        wishlist_match_count,
        wishlist_match_ratio_bps,
        bundle_price: input.bundle_price.clone(),
        currency,
        effective_price_per_missing_minor,
        verifiable_savings_minor,
        all_individual_prices_known,
        unpriced_item_count,
        recommendation,
    }
}

fn build_bundle_recommendation(
    total: usize,
    owned: usize,
    missing: usize,
    wishlist: usize,
    savings: Option<u64>,
) -> String {
    if total == 0 {
        return "Bundle item list is empty or unavailable; cannot assess overlap.".to_string();
    }
    if missing == 0 {
        return "All known items in this bundle are already owned.".to_string();
    }
    if wishlist > 0 && savings.is_some() {
        return format!(
            "Contains {wishlist} unowned wishlisted item(s) with verifiable savings ({owned}/{total} already owned)."
        );
    }
    if owned > missing {
        return format!(
            "High overlap ({owned}/{total} already owned); check effective price per missing item."
        );
    }
    format!(
        "{missing} of {total} known items are missing from your library ({wishlist} wishlisted)."
    )
}

/// Compares multiple bundles without mixing currencies or fabricating missing prices.
#[must_use]
pub fn compare_bundles(bundles: &[BundleInput]) -> BundleComparison {
    let entries: Vec<BundleAnalysis> = bundles.iter().map(analyze_bundle).collect();
    if entries.is_empty() {
        return BundleComparison {
            entries,
            best_value_bundle_id: None,
            comparable_currency: None,
            comparison_note: "No bundles provided for comparison.".to_string(),
        };
    }

    let currencies: Vec<&str> = entries
        .iter()
        .filter_map(|e| e.currency.as_deref())
        .collect();
    let first_currency = currencies.first().copied();
    let single_currency = first_currency
        .filter(|first| currencies.iter().all(|c| c == first))
        .map(str::to_string);

    let best_value_bundle_id = if single_currency.is_some() {
        entries
            .iter()
            .filter_map(|e| {
                e.effective_price_per_missing_minor
                    .map(|unit_price| (unit_price, e.wishlist_match_count, &e.bundle_id))
            })
            .min_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)))
            .map(|(_, _, id)| id.clone())
    } else {
        None
    };

    let comparison_note = if single_currency.is_none() {
        "Bundles use mixed or unknown currencies; price-per-missing comparison is disabled."
            .to_string()
    } else if best_value_bundle_id.is_some() {
        "Ranked by lowest verified effective price per missing game, breaking ties by wishlist matches."
            .to_string()
    } else {
        "No bundle has both unowned items and a known price.".to_string()
    };

    BundleComparison {
        entries,
        best_value_bundle_id,
        comparable_currency: single_currency,
        comparison_note,
    }
}
