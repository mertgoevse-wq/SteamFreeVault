use std::collections::HashSet;

use sfv_core::dlc::{
    compare_editions, detect_orphan_dlcs, evaluate_dlc_guardian, prioritize_base_and_dlc_claims,
    ClaimPriorityItem, DlcCheckStatus, DlcCompatibilityState, DlcOfferContext, EditionInfo,
    EditionTier, OwnedBaseGame, OwnedDlcEntry,
};
use sfv_core::duplicates::{
    detect_duplicates, CandidateOfferCheck, DuplicateWarningState, OwnedGameRecord,
};
use sfv_core::{AccountId, CanonicalGameId, LicenseType, ProductId, StoreId};

fn owned_record(
    store_id: StoreId,
    account_id: &str,
    product_id: &str,
    title: &str,
    edition_tier: EditionTier,
    license_type: LicenseType,
) -> OwnedGameRecord {
    OwnedGameRecord {
        account_id: AccountId::new(account_id),
        store_id,
        product_id: ProductId::new(product_id),
        canonical_game_id: Some(CanonicalGameId::new("canon-hades")),
        title: title.to_string(),
        edition_tier,
        edition_name: None,
        license_type,
        is_dlc: false,
        included_dlc_ids: Vec::new(),
        ownership_verified: true,
        developer: Some("Supergiant Games".to_string()),
        publisher: Some("Supergiant Games".to_string()),
        release_year: Some(2020),
        expires_at: None,
    }
}

#[test]
fn duplicate_intelligence_covers_all_seven_warning_states() {
    let base_candidate = CandidateOfferCheck {
        store_id: StoreId::Steam,
        account_id: Some(AccountId::new("acc-main")),
        product_id: ProductId::new("steam-1145360"),
        canonical_game_id: Some(CanonicalGameId::new("canon-hades")),
        title: "Hades".to_string(),
        edition_tier: EditionTier::Standard,
        edition_name: Some("Standard Edition".to_string()),
        is_dlc: false,
        bundle_item_titles: Vec::new(),
        developer: Some("Supergiant Games".to_string()),
        publisher: Some("Supergiant Games".to_string()),
        release_year: Some(2020),
        library_ownership_known: true,
    };

    // 1. AlreadyOwned (same store + same account + same product)
    let owned_exact = vec![owned_record(
        StoreId::Steam,
        "acc-main",
        "steam-1145360",
        "Hades",
        EditionTier::Standard,
        LicenseType::Permanent,
    )];
    let rep_exact = detect_duplicates(&base_candidate, &owned_exact);
    assert_eq!(rep_exact.state, DuplicateWarningState::AlreadyOwned);
    assert_ne!(rep_exact.recommendation, "");

    // 2. EquivalentEditionOwned (owned permanently on Epic, standard edition)
    let owned_cross = vec![owned_record(
        StoreId::Epic,
        "acc-epic",
        "epic-hades",
        "Hades",
        EditionTier::Standard,
        LicenseType::Permanent,
    )];
    let rep_equiv = detect_duplicates(&base_candidate, &owned_cross);
    assert_eq!(
        rep_equiv.state,
        DuplicateWarningState::EquivalentEditionOwned
    );

    // 3. BetterEditionOwned (owned Complete edition)
    let owned_better = vec![owned_record(
        StoreId::Gog,
        "acc-gog",
        "gog-hades-complete",
        "Hades Complete Edition",
        EditionTier::Complete,
        LicenseType::Permanent,
    )];
    let rep_better = detect_duplicates(&base_candidate, &owned_better);
    assert_eq!(rep_better.state, DuplicateWarningState::BetterEditionOwned);

    // 4. TemporaryAccessOnly (only subscription/temporary license owned)
    let owned_temp = vec![owned_record(
        StoreId::Xbox,
        "acc-xbox",
        "xbox-hades",
        "Hades",
        EditionTier::Standard,
        LicenseType::Subscription,
    )];
    let rep_temp = detect_duplicates(&base_candidate, &owned_temp);
    assert_eq!(rep_temp.state, DuplicateWarningState::TemporaryAccessOnly);

    // 5. PossibleDuplicate (title matches without canonical ID and without corroborating metadata)
    let mut ambig_candidate = base_candidate.clone();
    ambig_candidate.canonical_game_id = None;
    ambig_candidate.product_id = ProductId::new("itch-999");
    ambig_candidate.developer = None;
    ambig_candidate.publisher = None;
    ambig_candidate.release_year = None;
    let mut owned_ambig = owned_record(
        StoreId::ItchIo,
        "acc-itch",
        "itch-123",
        "Hades",
        EditionTier::Standard,
        LicenseType::Permanent,
    );
    owned_ambig.canonical_game_id = None;
    let rep_possible = detect_duplicates(&ambig_candidate, &[owned_ambig]);
    assert_eq!(rep_possible.state, DuplicateWarningState::PossibleDuplicate);

    // 6. NoKnownDuplicate (library ownership known, no matching item)
    let rep_none = detect_duplicates(&base_candidate, &[]);
    assert_eq!(rep_none.state, DuplicateWarningState::NoKnownDuplicate);

    // 7. OwnershipUnknown (library ownership unknown, no matching item)
    let mut unknown_cand = base_candidate;
    unknown_cand.library_ownership_known = false;
    let rep_unknown = detect_duplicates(&unknown_cand, &[]);
    assert_eq!(rep_unknown.state, DuplicateWarningState::OwnershipUnknown);
}

#[test]
fn duplicate_intelligence_detects_bundle_overlap_and_dlc_included_in_better_edition() {
    let mut complete = owned_record(
        StoreId::Steam,
        "acc-main",
        "steam-complete",
        "Control Ultimate Edition",
        EditionTier::Ultimate,
        LicenseType::Permanent,
    );
    complete.canonical_game_id = Some(CanonicalGameId::new("canon-control"));
    complete.included_dlc_ids = vec!["dlc-foundation".to_string()];

    let dlc_cand = CandidateOfferCheck {
        store_id: StoreId::Steam,
        account_id: Some(AccountId::new("acc-main")),
        product_id: ProductId::new("dlc-foundation"),
        canonical_game_id: Some(CanonicalGameId::new("canon-control")),
        title: "Control - The Foundation".to_string(),
        edition_tier: EditionTier::Standard,
        edition_name: None,
        is_dlc: true,
        bundle_item_titles: vec![
            "Control Ultimate Edition".to_string(),
            "Alan Wake".to_string(),
        ],
        developer: None,
        publisher: None,
        release_year: None,
        library_ownership_known: true,
    };

    let rep = detect_duplicates(&dlc_cand, &[complete]);
    assert_eq!(rep.state, DuplicateWarningState::BetterEditionOwned);
    assert_eq!(rep.owned_bundle_overlap_count, 1);
}

#[test]
fn dlc_guardian_2_verifies_store_account_edition_platform_region_and_confirmation() {
    let owned_base = OwnedBaseGame {
        store_id: StoreId::Steam,
        account_id: AccountId::new("steam-main"),
        product_id: ProductId::new("app-100"),
        edition_tier: EditionTier::Standard,
        edition_name: Some("Standard".to_string()),
        platforms: vec!["windows".to_string(), "linux".to_string()],
        region: "DE".to_string(),
        included_dlc_ids: Vec::new(),
    };

    let valid_dlc = DlcOfferContext {
        offer_id: "offer-dlc-1".to_string(),
        store_id: StoreId::Steam,
        target_account_id: AccountId::new("steam-main"),
        product_id: ProductId::new("dlc-101"),
        title: "Expansion Pack".to_string(),
        required_base_product_id: Some("app-100".to_string()),
        required_base_editions: vec![EditionTier::Standard, EditionTier::Deluxe],
        platforms: vec!["windows".to_string()],
        region: "DE".to_string(),
        compatibility_confirmed: true,
        is_free_verified: true,
    };

    let owned_dlcs = HashSet::new();
    let ok_verdict =
        evaluate_dlc_guardian(&valid_dlc, std::slice::from_ref(&owned_base), &owned_dlcs);
    assert_eq!(ok_verdict.status, DlcCheckStatus::Compatible);
    assert_eq!(
        ok_verdict.legacy_state,
        DlcCompatibilityState::FreeDlcAvailable
    );

    // Unconfirmed compatibility must never pass as Compatible
    let mut unconfirmed = valid_dlc.clone();
    unconfirmed.compatibility_confirmed = false;
    let unconf_verdict =
        evaluate_dlc_guardian(&unconfirmed, std::slice::from_ref(&owned_base), &owned_dlcs);
    assert_eq!(
        unconf_verdict.status,
        DlcCheckStatus::UnconfirmedCompatibility
    );
    assert_eq!(
        unconf_verdict.legacy_state,
        DlcCompatibilityState::VerificationRequired
    );

    // Store mismatch: Epic DLC cannot attach to Steam base game
    let mut wrong_store = valid_dlc.clone();
    wrong_store.store_id = StoreId::Epic;
    let store_verdict =
        evaluate_dlc_guardian(&wrong_store, std::slice::from_ref(&owned_base), &owned_dlcs);
    assert_eq!(store_verdict.status, DlcCheckStatus::StoreMismatch);

    // Account mismatch: different account on same store
    let mut wrong_acc = valid_dlc.clone();
    wrong_acc.target_account_id = AccountId::new("steam-alt");
    let acc_verdict =
        evaluate_dlc_guardian(&wrong_acc, std::slice::from_ref(&owned_base), &owned_dlcs);
    assert_eq!(acc_verdict.status, DlcCheckStatus::AccountMismatch);

    // Region mismatch
    let mut wrong_region = valid_dlc.clone();
    wrong_region.region = "JP".to_string();
    let region_verdict = evaluate_dlc_guardian(
        &wrong_region,
        std::slice::from_ref(&owned_base),
        &owned_dlcs,
    );
    assert_eq!(region_verdict.status, DlcCheckStatus::RegionMismatch);

    // Platform mismatch
    let mut wrong_plat = valid_dlc.clone();
    wrong_plat.platforms = vec!["macos".to_string()];
    let plat_verdict =
        evaluate_dlc_guardian(&wrong_plat, std::slice::from_ref(&owned_base), &owned_dlcs);
    assert_eq!(plat_verdict.status, DlcCheckStatus::PlatformMismatch);

    // Edition incompatible
    let mut wrong_ed = valid_dlc.clone();
    wrong_ed.required_base_editions = vec![EditionTier::Ultimate];
    let ed_verdict =
        evaluate_dlc_guardian(&wrong_ed, std::slice::from_ref(&owned_base), &owned_dlcs);
    assert_eq!(ed_verdict.status, DlcCheckStatus::EditionIncompatible);

    // Orphan DLC detection
    let owned_dlc_entries = vec![OwnedDlcEntry {
        store_id: StoreId::Steam,
        account_id: AccountId::new("steam-main"),
        product_id: ProductId::new("dlc-orphan"),
        title: "Lost DLC".to_string(),
        required_base_product_id: Some("app-missing".to_string()),
    }];
    let orphans = detect_orphan_dlcs(&owned_dlc_entries, &[owned_base]);
    assert_eq!(orphans.len(), 1);
    assert_eq!(orphans[0].dlc_product_id.as_str(), "dlc-orphan");
}

#[test]
fn dlc_guardian_prioritizes_base_game_before_dlc_and_compares_editions_factually() {
    let items = vec![
        ClaimPriorityItem {
            offer_id: "o-dlc".to_string(),
            product_id: "dlc-1".to_string(),
            store_id: StoreId::Steam,
            is_dlc: true,
            required_base_product_id: Some("base-1".to_string()),
            is_free_verified: true,
        },
        ClaimPriorityItem {
            offer_id: "o-base".to_string(),
            product_id: "base-1".to_string(),
            store_id: StoreId::Steam,
            is_dlc: false,
            required_base_product_id: None,
            is_free_verified: true,
        },
    ];
    let ordered = prioritize_base_and_dlc_claims(&items);
    assert_eq!(ordered[0].offer_id, "o-base");
    assert_eq!(ordered[1].offer_id, "o-dlc");

    let comparison = compare_editions(&[
        EditionInfo {
            edition_name: "Standard Edition".to_string(),
            tier: EditionTier::Standard,
            verified_included_items: vec!["Base Game".to_string()],
            verified: true,
        },
        EditionInfo {
            edition_name: "Ultimate Edition".to_string(),
            tier: EditionTier::Ultimate,
            verified_included_items: vec![
                "Base Game".to_string(),
                "Season Pass".to_string(),
                "Artbook".to_string(),
            ],
            verified: true,
        },
    ]);
    assert_eq!(comparison.editions.len(), 2);
    assert_eq!(
        comparison.shared_verified_items,
        vec!["Base Game".to_string()]
    );
    assert!(comparison
        .verifiable_deltas
        .iter()
        .any(|d| d.edition_name == "Ultimate Edition"
            && d.additional_verified_items
                .contains(&"Season Pass".to_string())));
}
