use chrono::{Duration, Utc};
use sfv_claims::{
    ClaimCheckId, ClaimCheckOutcome, ClaimEvidenceRecord, ClaimSentinel, ClaimSentinelInput,
    OwnershipCheckState,
};
use sfv_core::{ClaimMode, PriceStatus, StoreId};
use sfv_storage::VaultStore;

fn valid_sentinel_input() -> ClaimSentinelInput {
    let now = Utc::now();
    ClaimSentinelInput {
        offer_id: "offer-steam-free-1".to_string(),
        store_id: StoreId::Steam,
        expected_store_id: StoreId::Steam,
        account_id: Some("steam-main".to_string()),
        expected_account_id: Some("steam-main".to_string()),
        product_id: "730".to_string(),
        expected_product_id: "730".to_string(),
        edition: Some("Standard".to_string()),
        expected_edition: Some("Standard".to_string()),
        claim_mode: ClaimMode::AssistedClaim,
        price_status: PriceStatus::known_minor(0, "EUR", true),
        offer_region: "DE".to_string(),
        user_region: "DE".to_string(),
        starts_at: Some(now - Duration::hours(2)),
        expires_at: Some(now + Duration::hours(24)),
        now,
        ownership_state: OwnershipCheckState::NotOwned,
        is_dlc: false,
        dlc_compatible: None,
        required_base_game_owned: None,
        has_hidden_costs: Some(false),
        required_membership: None,
        held_memberships: Vec::new(),
        store_url: "https://store.steampowered.com/app/730/".to_string(),
        source_provider: "steam_store".to_string(),
        user_decision: "approved_open".to_string(),
        next_check_at: Some(now + Duration::hours(1)),
    }
}

#[test]
fn claim_sentinel_evaluates_all_13_checks_and_persists_evidence() {
    let store = VaultStore::open_in_memory().unwrap();
    let input = valid_sentinel_input();
    let report = ClaimSentinel::evaluate_and_persist(&store, &input).unwrap();

    assert!(report.passed);
    assert_eq!(report.checks.len(), 13);
    assert_eq!(report.blocking_reasons.len(), 0);
    assert_eq!(
        report.validated_url.as_deref(),
        Some("https://store.steampowered.com/app/730/")
    );
    assert!(!report.evidence.ownership_confirmed);

    let opened_ev: ClaimEvidenceRecord =
        ClaimSentinel::record_store_page_opened(&store, &report).unwrap();
    assert!(!opened_ev.ownership_confirmed);
    assert_eq!(opened_ev.action_result, "store_page_opened");

    let persisted = store
        .list_claim_evidence(Some("offer-steam-free-1"), 10)
        .unwrap();
    assert_eq!(persisted.len(), 2);
    assert!(persisted.iter().all(|row| !row.ownership_confirmed));
}

#[test]
fn claim_sentinel_blocks_each_safety_violation_and_disables_auto_claim() {
    // 1. AutoClaim permanently disabled
    let mut auto_in = valid_sentinel_input();
    auto_in.claim_mode = ClaimMode::AutoClaim;
    let auto_rep = ClaimSentinel::evaluate(&auto_in);
    assert!(!auto_rep.passed);
    assert!(auto_rep
        .blocking_reasons
        .iter()
        .any(|r| r.contains("AUTO_CLAIM_UNSUPPORTED")));

    // 2. Wrong store
    let mut store_in = valid_sentinel_input();
    store_in.store_id = StoreId::Epic;
    let store_rep = ClaimSentinel::evaluate(&store_in);
    assert!(!store_rep.passed);
    assert!(store_rep.checks.iter().any(|c| {
        c.id == ClaimCheckId::CorrectStore && c.outcome == ClaimCheckOutcome::Blocked
    }));

    // 3. Wrong account profile
    let mut acc_in = valid_sentinel_input();
    acc_in.account_id = Some("steam-alt".to_string());
    let acc_rep = ClaimSentinel::evaluate(&acc_in);
    assert!(!acc_rep.passed);
    assert!(acc_rep.checks.iter().any(|c| {
        c.id == ClaimCheckId::CorrectAccountProfile && c.outcome == ClaimCheckOutcome::Blocked
    }));

    // 4. Wrong product identity
    let mut prod_in = valid_sentinel_input();
    prod_in.product_id = "999".to_string();
    let prod_rep = ClaimSentinel::evaluate(&prod_in);
    assert!(!prod_rep.passed);

    // 5. Wrong edition
    let mut ed_in = valid_sentinel_input();
    ed_in.edition = Some("Deluxe".to_string());
    let ed_rep = ClaimSentinel::evaluate(&ed_in);
    assert!(!ed_rep.passed);

    // 6. Unknown or non-zero price
    let mut price_in = valid_sentinel_input();
    price_in.price_status = PriceStatus::Unknown;
    assert!(!ClaimSentinel::evaluate(&price_in).passed);
    price_in.price_status = PriceStatus::known_minor(1, "EUR", true);
    assert!(!ClaimSentinel::evaluate(&price_in).passed);

    // 7. Region mismatch
    let mut reg_in = valid_sentinel_input();
    reg_in.offer_region = "US".to_string();
    assert!(!ClaimSentinel::evaluate(&reg_in).passed);

    // 8. Expired offer
    let mut exp_in = valid_sentinel_input();
    exp_in.expires_at = Some(exp_in.now - Duration::minutes(1));
    assert!(!ClaimSentinel::evaluate(&exp_in).passed);

    // 9. Already owned
    let mut owned_in = valid_sentinel_input();
    owned_in.ownership_state = OwnershipCheckState::AlreadyOwned;
    assert!(!ClaimSentinel::evaluate(&owned_in).passed);

    // 10 & 11. DLC compatibility & required base game
    let mut dlc_in = valid_sentinel_input();
    dlc_in.is_dlc = true;
    dlc_in.dlc_compatible = Some(false);
    dlc_in.required_base_game_owned = Some(false);
    let dlc_rep = ClaimSentinel::evaluate(&dlc_in);
    assert!(!dlc_rep.passed);
    assert!(dlc_rep.checks.iter().any(|c| {
        c.id == ClaimCheckId::DlcCompatibility && c.outcome == ClaimCheckOutcome::Blocked
    }));
    assert!(dlc_rep.checks.iter().any(|c| {
        c.id == ClaimCheckId::RequiredBaseGameOwned && c.outcome == ClaimCheckOutcome::Blocked
    }));

    // 12. Hidden costs
    let mut cost_in = valid_sentinel_input();
    cost_in.has_hidden_costs = Some(true);
    assert!(!ClaimSentinel::evaluate(&cost_in).passed);

    // 13. Unheld paid membership
    let mut mem_in = valid_sentinel_input();
    mem_in.required_membership = Some("Amazon Prime".to_string());
    assert!(!ClaimSentinel::evaluate(&mem_in).passed);

    // 14. Auto-install trigger URL blocked via url_guard
    let mut url_in = valid_sentinel_input();
    url_in.store_url = "steam://install/730".to_string();
    let url_rep = ClaimSentinel::evaluate(&url_in);
    assert!(!url_rep.passed);
    assert!(url_rep.checks.iter().any(|c| {
        c.id == ClaimCheckId::NoAutoInstallTrigger && c.outcome == ClaimCheckOutcome::Blocked
    }));
}
