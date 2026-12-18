use serde::{Deserialize, Serialize};

use crate::{OfferKind, PriceStatus, StoreId};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealAgentPreferences {
    pub favorite_genres: Vec<String>,
    pub preferred_stores: Vec<StoreId>,
    pub hidden_publishers: Vec<String>,
    pub boosted_genres: Vec<String>,
    pub less_like_tags: Vec<String>,
    pub more_like_tags: Vec<String>,
    pub max_budget_minor: Option<u64>,
    pub budget_currency: Option<String>,
    pub permanent_free_only: bool,
}

impl DealAgentPreferences {
    pub fn less_like_this(&mut self, tag: impl Into<String>) {
        push_unique_lower(&mut self.less_like_tags, &tag.into());
    }

    pub fn more_like_this(&mut self, tag: impl Into<String>) {
        push_unique_lower(&mut self.more_like_tags, &tag.into());
    }

    pub fn hide_publisher(&mut self, publisher: impl Into<String>) {
        push_unique_lower(&mut self.hidden_publishers, &publisher.into());
    }

    pub fn boost_genre(&mut self, genre: impl Into<String>) {
        push_unique_lower(&mut self.boosted_genres, &genre.into());
    }

    pub fn set_budget_cap(&mut self, max_budget_minor: Option<u64>, currency: Option<String>) {
        self.max_budget_minor = max_budget_minor;
        self.budget_currency = currency.map(|c| c.trim().to_ascii_uppercase());
    }

    pub fn set_preferred_stores(&mut self, stores: Vec<StoreId>) {
        self.preferred_stores = stores;
    }

    pub fn set_permanent_free_only(&mut self, enabled: bool) {
        self.permanent_free_only = enabled;
    }
}

fn push_unique_lower(list: &mut Vec<String>, value: &str) {
    let norm = value.trim().to_ascii_lowercase();
    if !norm.is_empty() && !list.iter().any(|existing| existing == &norm) {
        list.push(norm);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealCandidate {
    pub offer_id: String,
    pub title: String,
    pub store_id: StoreId,
    pub publisher: Option<String>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub offer_kind: OfferKind,
    pub price_status: PriceStatus,
    pub original_price_status: PriceStatus,
    pub already_owned: bool,
    pub wishlisted: bool,
    pub hardware_compatible: Option<bool>,
    pub dlc_base_owned: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFitFactor {
    pub signal: String,
    pub impact: i16,
    pub known: bool,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFitScore {
    pub offer_id: String,
    pub score: u8,
    pub hidden_by_preference: bool,
    pub factors: Vec<GameFitFactor>,
    pub missing_signals: Vec<String>,
    pub summary: String,
}

fn add_factor(
    factors: &mut Vec<GameFitFactor>,
    raw_score: &mut i32,
    signal: &str,
    impact: i16,
    known: bool,
    explanation: impl Into<String>,
) {
    *raw_score += i32::from(impact);
    factors.push(GameFitFactor {
        signal: signal.to_string(),
        impact,
        known,
        explanation: explanation.into(),
    });
}

fn evaluate_preference_gates(
    candidate: &DealCandidate,
    prefs: &DealAgentPreferences,
    factors: &mut Vec<GameFitFactor>,
    raw_score: &mut i32,
) -> bool {
    let mut hidden = false;

    if let Some(pub_name) = candidate.publisher.as_deref() {
        let norm_pub = pub_name.trim().to_ascii_lowercase();
        if prefs.hidden_publishers.iter().any(|p| p == &norm_pub) {
            hidden = true;
            add_factor(
                factors,
                raw_score,
                "publisher_filter",
                -50,
                true,
                format!("Publisher '{pub_name}' is hidden by user preference"),
            );
        }
    }

    if prefs.permanent_free_only
        && !(candidate.offer_kind.grants_permanent_license()
            && candidate.price_status.is_verified_free())
    {
        hidden = true;
        add_factor(
            factors,
            raw_score,
            "permanent_free_only",
            -40,
            true,
            "Hidden because permanent-free-only filter is enabled",
        );
    }

    if let Some(cap) = prefs.max_budget_minor {
        if let PriceStatus::Known {
            amount_minor,
            currency,
            ..
        } = &candidate.price_status
        {
            let same_curr = prefs
                .budget_currency
                .as_deref()
                .is_none_or(|c| c.eq_ignore_ascii_case(currency));
            if same_curr && *amount_minor > cap {
                hidden = true;
                add_factor(
                    factors,
                    raw_score,
                    "budget_cap",
                    -30,
                    true,
                    format!("Price ({amount_minor} {currency}) exceeds budget cap ({cap})"),
                );
            }
        }
    }

    hidden
}

fn evaluate_taste_signals(
    candidate: &DealCandidate,
    prefs: &DealAgentPreferences,
    factors: &mut Vec<GameFitFactor>,
    missing_signals: &mut Vec<String>,
    raw_score: &mut i32,
) {
    if candidate.genres.is_empty() {
        missing_signals.push("genres".to_string());
    } else {
        let lower_genres: Vec<String> = candidate
            .genres
            .iter()
            .map(|g| g.trim().to_ascii_lowercase())
            .collect();
        let fav_hit = lower_genres.iter().any(|g| {
            prefs
                .favorite_genres
                .iter()
                .any(|f| f.eq_ignore_ascii_case(g))
                || prefs
                    .boosted_genres
                    .iter()
                    .any(|b| b.eq_ignore_ascii_case(g))
        });
        if fav_hit {
            add_factor(
                factors,
                raw_score,
                "genre_match",
                15,
                true,
                "Matches favorite or boosted genre preference",
            );
        }
    }

    let lower_tags: Vec<String> = candidate
        .tags
        .iter()
        .map(|t| t.trim().to_ascii_lowercase())
        .collect();
    if lower_tags
        .iter()
        .any(|t| prefs.more_like_tags.iter().any(|m| m == t))
    {
        add_factor(
            factors,
            raw_score,
            "more_like_this",
            10,
            true,
            "Matches positive 'more like this' feedback tag",
        );
    }
    if lower_tags
        .iter()
        .any(|t| prefs.less_like_tags.iter().any(|l| l == t))
    {
        add_factor(
            factors,
            raw_score,
            "less_like_this",
            -15,
            true,
            "Penalized by 'less like this' feedback tag",
        );
    }

    if !prefs.preferred_stores.is_empty() && prefs.preferred_stores.contains(&candidate.store_id) {
        add_factor(
            factors,
            raw_score,
            "preferred_store",
            10,
            true,
            format!("Available on preferred store {}", candidate.store_id),
        );
    }
}

fn evaluate_core_signals(
    candidate: &DealCandidate,
    factors: &mut Vec<GameFitFactor>,
    missing_signals: &mut Vec<String>,
    raw_score: &mut i32,
) {
    if candidate.already_owned {
        add_factor(
            factors,
            raw_score,
            "ownership",
            -45,
            true,
            "Already owned in synced library",
        );
    }
    if candidate.wishlisted {
        add_factor(
            factors,
            raw_score,
            "wishlist",
            20,
            true,
            "Present on your wishlist",
        );
    }
    if candidate.price_status.is_verified_free() && candidate.offer_kind.grants_permanent_license()
    {
        add_factor(
            factors,
            raw_score,
            "verified_permanent_free",
            20,
            true,
            "Verified 0-price permanent license offer",
        );
    } else if !candidate.price_status.is_known() {
        missing_signals.push("price_status".to_string());
        add_factor(
            factors,
            raw_score,
            "price_status",
            0,
            false,
            "Current price is unknown; no price bonus applied",
        );
    }
    match candidate.hardware_compatible {
        Some(true) => add_factor(
            factors,
            raw_score,
            "hardware_compatibility",
            10,
            true,
            "Meets local hardware profile requirements",
        ),
        Some(false) => add_factor(
            factors,
            raw_score,
            "hardware_compatibility",
            -20,
            true,
            "Likely insufficient on active hardware profile",
        ),
        None => {
            missing_signals.push("hardware_compatibility".to_string());
            add_factor(
                factors,
                raw_score,
                "hardware_compatibility",
                0,
                false,
                "Hardware compatibility unknown",
            );
        }
    }
    if let Some(base_owned) = candidate.dlc_base_owned {
        let (impact, msg) = if base_owned {
            (5, "Required base game is owned")
        } else {
            (-35, "Required base game is not owned")
        };
        add_factor(factors, raw_score, "dlc_base_game", impact, true, msg);
    }
}

/// Evaluates an explainable `0..=100` `GameFitScore` strictly from known signals and user preferences.
#[must_use]
pub fn evaluate_game_fit(candidate: &DealCandidate, prefs: &DealAgentPreferences) -> GameFitScore {
    let mut raw_score: i32 = 50;
    let mut factors = Vec::new();
    let mut missing_signals = Vec::new();

    let hidden_by_preference =
        evaluate_preference_gates(candidate, prefs, &mut factors, &mut raw_score);
    evaluate_core_signals(
        candidate,
        &mut factors,
        &mut missing_signals,
        &mut raw_score,
    );
    evaluate_taste_signals(
        candidate,
        prefs,
        &mut factors,
        &mut missing_signals,
        &mut raw_score,
    );

    let clamped = u8::try_from(raw_score.clamp(0, 100)).unwrap_or(0);
    let summary = if hidden_by_preference {
        format!("Hidden by user preferences (score {clamped}/100).")
    } else if missing_signals.is_empty() {
        format!("Fit score {clamped}/100 derived from all available signals.")
    } else {
        format!(
            "Fit score {clamped}/100; missing signals: {}.",
            missing_signals.join(", ")
        )
    };

    GameFitScore {
        offer_id: candidate.offer_id.clone(),
        score: clamped,
        hidden_by_preference,
        factors,
        missing_signals,
        summary,
    }
}

/// Ranks deal candidates deterministically: visible items first, then highest score, then offer ID.
#[must_use]
pub fn rank_deals(candidates: &[DealCandidate], prefs: &DealAgentPreferences) -> Vec<GameFitScore> {
    let mut scored: Vec<GameFitScore> = candidates
        .iter()
        .map(|c| evaluate_game_fit(c, prefs))
        .collect();
    scored.sort_by(|a, b| {
        a.hidden_by_preference
            .cmp(&b.hidden_by_preference)
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| a.offer_id.cmp(&b.offer_id))
    });
    scored
}
