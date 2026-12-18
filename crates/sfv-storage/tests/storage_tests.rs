use chrono::{Duration, Utc};
use sfv_core::{
    AppSettings, ClaimMode, NotificationCategory, Offer, OfferCategory, OfferStatus,
    OwnershipStatus, RegionalAvailability, VerificationStatus,
};
use sfv_storage::{OfferFilter, VaultStore};

fn sample_offer(id: &str, app_id: Option<u32>, cat: OfferCategory, provider: &str) -> Offer {
    let now = Utc::now();
    Offer {
        id: id.to_string(),
        steam_app_id: app_id,
        steam_package_id: None,
        steam_bundle_id: None,
        title: format!("Sample Title {id}"),
        description: "Free promotion on Steam.".to_string(),
        publisher: Some("Publisher".to_string()),
        developer: Some("Developer".to_string()),
        content_type: "game".to_string(),
        category: cat,
        original_price_cents: Some(1499),
        current_price_cents: Some(0),
        currency: Some("EUR".to_string()),
        discount_percent: Some(100),
        starts_at: Some(now - Duration::hours(1)),
        expires_at: Some(now + Duration::hours(24)),
        store_url: format!(
            "https://store.steampowered.com/app/{}/",
            app_id.unwrap_or(100)
        ),
        image_url: None,
        source_provider: provider.to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::NotOwned,
        required_base_app_id: None,
        status: OfferStatus::Available,
        last_verified_at: Some(now),
        verification_status: VerificationStatus::Verified,
        first_seen_at: now,
        updated_at: now,
    }
}

#[test]
fn migrations_dedup_and_preserve_claimed_status() {
    let store = VaultStore::open_in_memory().unwrap();
    assert_eq!(store.schema_version().unwrap(), 20_261_218_000_001);
    assert_eq!(store.check_integrity().unwrap().to_lowercase(), "ok");

    let first = sample_offer("gp-1", Some(12345), OfferCategory::FreeToKeep, "gamerpower");
    let (ins, upd) = store.upsert_offers(std::slice::from_ref(&first)).unwrap();
    assert_eq!((ins, upd), (1, 0));

    store
        .update_offer_status("gp-1", OfferStatus::Claimed)
        .unwrap();
    store
        .record_claim_history(&first, OfferStatus::Claimed, None, false)
        .unwrap();

    // Same Steam AppID from another provider merges without resetting CLAIMED status.
    let second = sample_offer(
        "steam-12345",
        Some(12345),
        OfferCategory::FreeToKeep,
        "steam_store",
    );
    let (ins2, upd2) = store.upsert_offers(&[second]).unwrap();
    assert_eq!((ins2, upd2), (0, 1));

    let loaded = store.get_offer("gp-1").unwrap();
    assert_eq!(loaded.status, OfferStatus::Claimed);
}

#[test]
fn simulated_claims_never_appear_in_real_library_or_savings() {
    let store = VaultStore::open_in_memory().unwrap();
    let real = sample_offer(
        "real-1",
        Some(5001),
        OfferCategory::FreeToKeep,
        "steam_store",
    );
    let sim = sample_offer("sim-1", Some(5002), OfferCategory::FreeToKeep, "dry_run");
    store.upsert_offers(&[real.clone(), sim.clone()]).unwrap();

    store
        .update_offer_status("real-1", OfferStatus::Claimed)
        .unwrap();
    store
        .record_claim_history(&real, OfferStatus::Claimed, None, false)
        .unwrap();

    // Even if someone incorrectly marked offer status Claimed for a simulated queue entry,
    // library and stats exclude simulated claims strictly.
    store
        .enqueue_claim("sim-1", OfferStatus::Claimed, true)
        .unwrap();
    store
        .update_offer_status("sim-1", OfferStatus::Claimed)
        .unwrap();
    store
        .record_claim_history(&sim, OfferStatus::Claimed, Some("dry run"), true)
        .unwrap();

    let lib = store.list_claimed_library().unwrap();
    assert_eq!(lib.len(), 1);
    assert_eq!(lib[0].offer_id, "real-1");

    let stats = store.compute_statistics().unwrap();
    assert_eq!(stats.claimed_games, 1);
    assert_eq!(stats.verified_savings_cents, 1499);
}

#[test]
fn backup_restore_export_and_corrupt_rejection() {
    let tmp = tempfile::tempdir().unwrap();
    let live_path = tmp.path().join("live.db");
    let backup_path = tmp.path().join("backup.db");
    let json_path = tmp.path().join("offers.json");
    let csv_path = tmp.path().join("history.csv");

    let store = VaultStore::open(&live_path).unwrap();
    let offer = sample_offer("exp-1", Some(9900), OfferCategory::FreeDlc, "gamerpower");
    store.upsert_offers(std::slice::from_ref(&offer)).unwrap();
    store
        .record_claim_history(&offer, OfferStatus::Available, None, false)
        .unwrap();

    assert_eq!(store.export_offers_json(&json_path).unwrap(), 1);
    assert_eq!(store.export_history_csv(&csv_path).unwrap(), 1);
    assert!(json_path.exists());
    assert!(csv_path.exists());

    store.create_backup(&backup_path).unwrap();
    drop(store);

    let restored_path = tmp.path().join("restored.db");
    VaultStore::restore_backup_into(&backup_path, &restored_path).unwrap();
    let reopened = VaultStore::open(&restored_path).unwrap();
    assert_eq!(
        reopened.list_offers(&OfferFilter::default()).unwrap().len(),
        1
    );

    let corrupt_path = tmp.path().join("corrupt.db");
    std::fs::write(&corrupt_path, b"not a sqlite database").unwrap();
    assert!(VaultStore::restore_backup_into(&corrupt_path, &restored_path).is_err());
}

#[test]
fn settings_block_auto_claim_and_notification_dedup_works() {
    let store = VaultStore::open_in_memory().unwrap();
    let settings = AppSettings {
        operating_mode: ClaimMode::AutoClaim,
        ..Default::default()
    };
    store.save_settings(&settings).unwrap();

    let loaded = store.load_settings().unwrap();
    assert_eq!(loaded.operating_mode, ClaimMode::AssistedClaim);

    assert!(!store.has_notification_been_sent("offer:123:ftk").unwrap());
    store
        .record_notification_sent("offer:123:ftk", NotificationCategory::NewFreeToKeep)
        .unwrap();
    assert!(store.has_notification_been_sent("offer:123:ftk").unwrap());
}

#[test]
fn updating_existing_offer_preserves_verification_status_and_timestamp() {
    let store = VaultStore::open_in_memory().unwrap();
    let mut offer = sample_offer(
        "verif-1",
        Some(7777),
        OfferCategory::FreeToKeep,
        "steam_store",
    );
    offer.verification_status = VerificationStatus::Unverified;
    offer.last_verified_at = None;
    store.upsert_offers(std::slice::from_ref(&offer)).unwrap();

    let verified_at = Utc::now();
    offer.verification_status = VerificationStatus::Verified;
    offer.last_verified_at = Some(verified_at);
    store.upsert_offers(std::slice::from_ref(&offer)).unwrap();

    let loaded = store.get_offer("verif-1").unwrap();
    assert_eq!(loaded.verification_status, VerificationStatus::Verified);
    assert!(loaded.last_verified_at.is_some());
}
