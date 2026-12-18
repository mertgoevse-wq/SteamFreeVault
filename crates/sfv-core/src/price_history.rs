use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{OfferKind, PriceStatus, StoreId};

const MIN_FORECAST_OBSERVATIONS: usize = 5;
const MIN_FORECAST_SPAN_DAYS: i64 = 14;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceObservation {
    pub product_id: String,
    pub store_id: StoreId,
    pub observed_at: DateTime<Utc>,
    pub current_price: PriceStatus,
    pub base_price: PriceStatus,
    pub discount_pct: Option<u8>,
    pub offer_kind: OfferKind,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeuristicForecast {
    pub label: String,
    pub note: String,
    /// Always `true` so callers never present heuristic patterns as guaranteed future pricing.
    pub is_heuristic: bool,
    pub basis_observations: usize,
    pub observed_discount_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceHistorySummary {
    pub product_id: String,
    pub currency: Option<String>,
    pub observation_count: usize,
    pub observed_min_minor: Option<u64>,
    pub observed_max_minor: Option<u64>,
    pub last_observed_minor: Option<u64>,
    pub coverage_start: Option<DateTime<Utc>>,
    pub coverage_end: Option<DateTime<Utc>>,
    pub last_observed_at: Option<DateTime<Utc>>,
    pub unknown_price_observations: usize,
    pub mixed_currencies_detected: bool,
    pub heuristic_forecast: Option<HeuristicForecast>,
}

/// Summarizes observed historical prices without fabricating missing points or mixing currencies.
#[must_use]
pub fn summarize_price_history(
    product_id: &str,
    observations: &[PriceObservation],
    currency_filter: Option<&str>,
) -> PriceHistorySummary {
    let target_curr = currency_filter
        .map(|c| c.trim().to_ascii_uppercase())
        .filter(|c| !c.is_empty());

    let mut matching: Vec<&PriceObservation> = observations
        .iter()
        .filter(|obs| obs.product_id == product_id)
        .collect();
    matching.sort_by_key(|obs| obs.observed_at);

    let coverage_start = matching.first().map(|o| o.observed_at);
    let coverage_end = matching.last().map(|o| o.observed_at);
    let last_observed_at = coverage_end;

    let mut chosen_currency = target_curr;
    let mut mixed_currencies_detected = false;
    let mut unknown_price_observations = 0usize;
    let mut known_prices: Vec<(DateTime<Utc>, u64, Option<u8>)> = Vec::new();

    for obs in &matching {
        match &obs.current_price {
            PriceStatus::Known {
                amount_minor,
                currency,
                ..
            } => {
                if let Some(ref expected) = chosen_currency {
                    if !expected.eq_ignore_ascii_case(currency) {
                        mixed_currencies_detected = true;
                        continue;
                    }
                } else {
                    chosen_currency = Some(currency.clone());
                }
                known_prices.push((obs.observed_at, *amount_minor, obs.discount_pct));
            }
            PriceStatus::Unknown | PriceStatus::Invalid { .. } | PriceStatus::NotApplicable => {
                unknown_price_observations += 1;
            }
        }
    }

    let observed_min_minor = known_prices.iter().map(|(_, p, _)| *p).min();
    let observed_max_minor = known_prices.iter().map(|(_, p, _)| *p).max();
    let last_observed_minor = known_prices.last().map(|(_, p, _)| *p);

    let heuristic_forecast = build_heuristic_forecast(&known_prices);

    PriceHistorySummary {
        product_id: product_id.to_string(),
        currency: chosen_currency,
        observation_count: matching.len(),
        observed_min_minor,
        observed_max_minor,
        last_observed_minor,
        coverage_start,
        coverage_end,
        last_observed_at,
        unknown_price_observations,
        mixed_currencies_detected,
        heuristic_forecast,
    }
}

fn build_heuristic_forecast(
    known_prices: &[(DateTime<Utc>, u64, Option<u8>)],
) -> Option<HeuristicForecast> {
    if known_prices.len() < MIN_FORECAST_OBSERVATIONS {
        return None;
    }
    let first = known_prices.first()?.0;
    let last = known_prices.last()?.0;
    let span_days = (last - first).num_days();
    if span_days < MIN_FORECAST_SPAN_DAYS {
        return None;
    }

    let max_price = known_prices.iter().map(|(_, p, _)| *p).max().unwrap_or(0);
    let observed_discount_count = known_prices
        .iter()
        .filter(|(_, price, pct)| pct.is_some_and(|d| d > 0) || *price < max_price)
        .count();

    let label = if observed_discount_count >= 2 {
        "Recurring discounts observed (heuristic)".to_string()
    } else if observed_discount_count == 1 {
        "Single discount observed (heuristic)".to_string()
    } else {
        "Stable observed pricing (heuristic)".to_string()
    };

    Some(HeuristicForecast {
        label,
        note: format!(
            "Heuristic estimate derived from {} local observations across {span_days} days; future store pricing is never guaranteed.",
            known_prices.len()
        ),
        is_heuristic: true,
        basis_observations: known_prices.len(),
        observed_discount_count,
    })
}
