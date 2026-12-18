use serde::{Deserialize, Serialize};

use crate::{verifiable_savings_minor, PriceStatus};

pub const NON_RESALE_DISCLAIMER: &str = "Digital game licenses are non-transferable and have no resale market value. Figures strictly distinguish actual paid amounts, verified storefront reference prices, estimated comparisons, and unknown values.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueEntry {
    pub product_id: String,
    pub title: String,
    pub actual_paid: PriceStatus,
    pub verified_reference: PriceStatus,
    pub estimated_comparison: PriceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueTrackerSummary {
    pub currency: String,
    pub total_entries: usize,
    pub actual_paid_minor: u64,
    pub verified_reference_minor: u64,
    pub estimated_comparison_minor: u64,
    pub verifiable_savings_minor: u64,
    pub unknown_value_count: usize,
    pub currency_mismatch_count: usize,
    pub non_resale_disclaimer: String,
}

fn add_known_in_currency(
    status: &PriceStatus,
    target_currency: &str,
    acc: &mut u64,
    mismatches: &mut usize,
) -> bool {
    match status {
        PriceStatus::Known {
            amount_minor,
            currency,
            ..
        } => {
            if currency.eq_ignore_ascii_case(target_currency) {
                *acc = acc.saturating_add(*amount_minor);
                true
            } else {
                *mismatches += 1;
                false
            }
        }
        PriceStatus::Unknown | PriceStatus::Invalid { .. } | PriceStatus::NotApplicable => false,
    }
}

/// Computes an exact integer minor-unit summary separating actual paid, verified reference,
/// estimated comparison, verifiable savings, and unknown entries.
#[must_use]
pub fn compute_value_summary(entries: &[ValueEntry], target_currency: &str) -> ValueTrackerSummary {
    let currency = target_currency.trim().to_ascii_uppercase();
    let mut actual_paid_minor: u64 = 0;
    let mut verified_reference_minor: u64 = 0;
    let mut estimated_comparison_minor: u64 = 0;
    let mut verifiable_savings_total: u64 = 0;
    let mut unknown_value_count: usize = 0;
    let mut currency_mismatch_count: usize = 0;

    for entry in entries {
        let paid_ok = add_known_in_currency(
            &entry.actual_paid,
            &currency,
            &mut actual_paid_minor,
            &mut currency_mismatch_count,
        );
        let ref_ok = add_known_in_currency(
            &entry.verified_reference,
            &currency,
            &mut verified_reference_minor,
            &mut currency_mismatch_count,
        );
        let est_ok = add_known_in_currency(
            &entry.estimated_comparison,
            &currency,
            &mut estimated_comparison_minor,
            &mut currency_mismatch_count,
        );

        if paid_ok && ref_ok {
            if let Some(saved) =
                verifiable_savings_minor(&entry.verified_reference, &entry.actual_paid)
            {
                verifiable_savings_total = verifiable_savings_total.saturating_add(saved);
            }
        }

        if !entry.actual_paid.is_known()
            && !entry.verified_reference.is_known()
            && !entry.estimated_comparison.is_known()
        {
            unknown_value_count += 1;
        } else if !paid_ok && !ref_ok && !est_ok {
            // All present prices were in another currency; already counted in currency_mismatch_count.
        }
    }

    ValueTrackerSummary {
        currency,
        total_entries: entries.len(),
        actual_paid_minor,
        verified_reference_minor,
        estimated_comparison_minor,
        verifiable_savings_minor: verifiable_savings_total,
        unknown_value_count,
        currency_mismatch_count,
        non_resale_disclaimer: NON_RESALE_DISCLAIMER.to_string(),
    }
}
