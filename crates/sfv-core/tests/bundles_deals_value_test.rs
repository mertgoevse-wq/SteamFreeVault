use chrono::{Duration, Utc};
use sfv_core::bundles::{analyze_bundle, compare_bundles, BundleInput, BundleItemInput};
use sfv_core::deal_agent::{evaluate_game_fit, rank_deals, DealAgentPreferences, DealCandidate};
use sfv_core::price_history::{summarize_price_history, PriceObservation};
use sfv_core::value_tracker::{compute_value_summary, ValueEntry};
use sfv_core::{BundleId, CanonicalGameId, OfferKind, PriceStatus, StoreId};

#[test]
fn bundle_analyzer_computes_exact_ratios_effective_price_and_verifiable_savings() {
    let bundle = BundleInput {
        bundle_id: BundleId::new("hb-indie-1"),
        title: "Indie Gems Bundle".to_string(),
        store_id: StoreId::HumbleBundle,
        bundle_price: PriceStatus::known_minor(1200, "EUR", true),
        items: vec![
            BundleItemInput {
                canonical_game_id: Some(CanonicalGameId::new("g1")),
                title: "Owned Game".to_string(),
                item_kind: "game".to_string(),
                owned: true,
                wishlisted: false,
                individual_price: PriceStatus::known_minor(1999, "EUR", true),
            },
            BundleItemInput {
                canonical_game_id: Some(CanonicalGameId::new("g2")),
                title: "Wanted Game A".to_string(),
                item_kind: "game".to_string(),
                owned: false,
                wishlisted: true,
                individual_price: PriceStatus::known_minor(1500, "EUR", true),
            },
            BundleItemInput {
                canonical_game_id: Some(CanonicalGameId::new("g3")),
                title: "Wanted Game B".to_string(),
                item_kind: "game".to_string(),
                owned: false,
                wishlisted: false,
                individual_price: PriceStatus::known_minor(1000, "EUR", true),
            },
        ],
    };

    let analysis = analyze_bundle(&bundle);
    assert_eq!(analysis.total_known_items, 3);
    assert_eq!(analysis.owned_count, 1);
    assert_eq!(analysis.missing_count, 2);
    assert_eq!(analysis.owned_ratio_bps, 3333);
    assert_eq!(analysis.wishlist_match_count, 1);
    assert_eq!(analysis.effective_price_per_missing_minor, Some(600));
    assert_eq!(analysis.verifiable_savings_minor, Some(1300));
    assert!(analysis.all_individual_prices_known);

    // If any missing item has unknown price, verifiable_savings_minor MUST be None
    let mut partial_bundle = bundle.clone();
    partial_bundle.items[2].individual_price = PriceStatus::Unknown;
    let partial = analyze_bundle(&partial_bundle);
    assert_eq!(partial.verifiable_savings_minor, None);
    assert!(!partial.all_individual_prices_known);
    assert_eq!(partial.unpriced_item_count, 1);

    // Compare two bundles
    let cmp = compare_bundles(&[bundle, partial_bundle]);
    assert_eq!(cmp.entries.len(), 2);
}

#[test]
fn deal_agent_scores_explainably_and_honors_user_controls() {
    let mut prefs = DealAgentPreferences::default();
    prefs.boost_genre("roguelike");
    prefs.hide_publisher("Blocked Corp");
    prefs.more_like_this("co-op");
    prefs.less_like_this("gacha");
    prefs.set_preferred_stores(vec![StoreId::Steam, StoreId::Gog]);
    prefs.set_budget_cap(Some(1500), Some("EUR".to_string()));

    let good = DealCandidate {
        offer_id: "deal-1".to_string(),
        title: "Great Roguelike".to_string(),
        store_id: StoreId::Gog,
        publisher: Some("Indie Studio".to_string()),
        genres: vec!["roguelike".to_string()],
        tags: vec!["co-op".to_string()],
        offer_kind: OfferKind::FreeToKeep,
        price_status: PriceStatus::known_minor(0, "EUR", true),
        original_price_status: PriceStatus::known_minor(1999, "EUR", true),
        already_owned: false,
        wishlisted: true,
        hardware_compatible: Some(true),
        dlc_base_owned: None,
    };

    let blocked = DealCandidate {
        offer_id: "deal-2".to_string(),
        title: "Blocked Game".to_string(),
        store_id: StoreId::Steam,
        publisher: Some("Blocked Corp".to_string()),
        genres: vec!["rpg".to_string()],
        tags: vec!["gacha".to_string()],
        offer_kind: OfferKind::Discount,
        price_status: PriceStatus::Unknown,
        original_price_status: PriceStatus::Unknown,
        already_owned: false,
        wishlisted: false,
        hardware_compatible: None,
        dlc_base_owned: None,
    };

    let good_score = evaluate_game_fit(&good, &prefs);
    assert!(good_score.score <= 100);
    assert!(good_score.score >= 70);
    assert!(!good_score.hidden_by_preference);
    assert!(good_score.factors.len() >= 3);

    let blocked_score = evaluate_game_fit(&blocked, &prefs);
    assert!(blocked_score.hidden_by_preference);
    assert!(blocked_score.missing_signals.len() >= 2);

    // Permanent-free-only preference hides discounts
    prefs.set_permanent_free_only(true);
    let mut discount = good.clone();
    discount.offer_id = "deal-3".to_string();
    discount.offer_kind = OfferKind::Discount;
    discount.price_status = PriceStatus::known_minor(999, "EUR", true);
    let disc_score = evaluate_game_fit(&discount, &prefs);
    assert!(disc_score.hidden_by_preference);

    let ranked = rank_deals(&[blocked, good], &prefs);
    assert_eq!(ranked[0].offer_id, "deal-1");
}

#[test]
fn price_history_summarizes_observed_bounds_and_gates_heuristic_forecast() {
    let now = Utc::now();
    let short_obs = vec![
        PriceObservation {
            product_id: "prod-1".to_string(),
            store_id: StoreId::Steam,
            observed_at: now - Duration::days(3),
            current_price: PriceStatus::known_minor(1999, "EUR", true),
            base_price: PriceStatus::known_minor(1999, "EUR", true),
            discount_pct: Some(0),
            offer_kind: OfferKind::Discount,
            source: "steam".to_string(),
        },
        PriceObservation {
            product_id: "prod-1".to_string(),
            store_id: StoreId::Steam,
            observed_at: now - Duration::days(1),
            current_price: PriceStatus::known_minor(999, "EUR", true),
            base_price: PriceStatus::known_minor(1999, "EUR", true),
            discount_pct: Some(50),
            offer_kind: OfferKind::Discount,
            source: "steam".to_string(),
        },
    ];
    let short_summary = summarize_price_history("prod-1", &short_obs, Some("EUR"));
    assert_eq!(short_summary.observation_count, 2);
    assert_eq!(short_summary.observed_min_minor, Some(999));
    assert_eq!(short_summary.observed_max_minor, Some(1999));
    assert!(short_summary.heuristic_forecast.is_none());

    // Add enough observations across > 14 days to allow clearly-flagged heuristic forecast
    let mut rich_obs = short_obs;
    for day in [20, 35, 50] {
        rich_obs.push(PriceObservation {
            product_id: "prod-1".to_string(),
            store_id: StoreId::Steam,
            observed_at: now - Duration::days(day),
            current_price: PriceStatus::known_minor(1499, "EUR", true),
            base_price: PriceStatus::known_minor(1999, "EUR", true),
            discount_pct: Some(25),
            offer_kind: OfferKind::Discount,
            source: "steam".to_string(),
        });
    }
    let rich_summary = summarize_price_history("prod-1", &rich_obs, Some("EUR"));
    let forecast = rich_summary
        .heuristic_forecast
        .expect("forecast should appear with >=5 observations spanning >=14 days");
    assert!(forecast.is_heuristic);
    assert_eq!(forecast.basis_observations, 5);
}

#[test]
fn value_tracker_separates_paid_verified_estimated_unknown_and_includes_non_resale_notice() {
    let entries = vec![
        ValueEntry {
            product_id: "p1".to_string(),
            title: "Free To Keep Gem".to_string(),
            actual_paid: PriceStatus::known_minor(0, "EUR", true),
            verified_reference: PriceStatus::known_minor(2499, "EUR", true),
            estimated_comparison: PriceStatus::Unknown,
        },
        ValueEntry {
            product_id: "p2".to_string(),
            title: "Estimated Comparison Only".to_string(),
            actual_paid: PriceStatus::known_minor(500, "EUR", true),
            verified_reference: PriceStatus::Unknown,
            estimated_comparison: PriceStatus::known_minor(1999, "EUR", false),
        },
        ValueEntry {
            product_id: "p3".to_string(),
            title: "Unknown Value".to_string(),
            actual_paid: PriceStatus::Unknown,
            verified_reference: PriceStatus::Unknown,
            estimated_comparison: PriceStatus::Unknown,
        },
    ];

    let summary = compute_value_summary(&entries, "EUR");
    assert_eq!(summary.actual_paid_minor, 500);
    assert_eq!(summary.verified_reference_minor, 2499);
    assert_eq!(summary.estimated_comparison_minor, 1999);
    assert_eq!(summary.verifiable_savings_minor, 2499);
    assert_eq!(summary.unknown_value_count, 1);
    assert!(summary
        .non_resale_disclaimer
        .to_ascii_lowercase()
        .contains("resale"));
}
