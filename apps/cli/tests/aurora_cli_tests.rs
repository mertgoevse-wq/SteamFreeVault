use std::path::Path;
use std::process::Command;

use chrono::{Duration, Utc};
use serde_json::Value;
use sfv_core::{
    Offer, OfferCategory, OfferStatus, OwnershipStatus, RegionalAvailability, VerificationStatus,
};
use sfv_storage::{
    BacklogEntryRecord, BundleItemRecord, BundleRecord, CanonicalGameRecord, NewStoreAccount,
    VaultStore,
};

fn aurora_bin() -> &'static str {
    env!("CARGO_BIN_EXE_aurora")
}

fn seed_aurora_vault(data_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = data_dir.join("steamfreevault.db");
    let store = VaultStore::open(&db_path)?;
    let now = Utc::now();
    let profile = store.ensure_default_profile()?;

    store.upsert_store_account(&NewStoreAccount {
        profile_id: &profile.id,
        store_id: "steam",
        account_name: "AuroraMain",
        account_group: Some("Primary"),
        avatar_path: None,
        is_authenticated: true,
        is_primary: true,
    })?;

    store.upsert_canonical_game(&CanonicalGameRecord {
        id: "canon-hades".to_string(),
        canonical_title: "Hades".to_string(),
        normalized_title: "hades".to_string(),
        release_date: Some("2020-09-17".to_string()),
        developer_id: Some("Supergiant".to_string()),
        publisher_id: Some("Supergiant".to_string()),
        franchise_id: None,
        genres: vec!["roguelike".to_string()],
        platforms: vec!["windows".to_string()],
        min_reqs_json: None,
        rec_reqs_json: None,
        linux_compat: "compatibility_layer".to_string(),
        cover_url: None,
        hero_url: None,
        description: "Dungeon crawler".to_string(),
        metadata_source: "local".to_string(),
        updated_at: now,
    })?;

    store.upsert_backlog_entry(&BacklogEntryRecord {
        canonical_game_id: "canon-hades".to_string(),
        profile_id: profile.id.clone(),
        play_status: "wishlist".to_string(),
        priority: 10,
        personal_rating: None,
        estimated_remaining_mins: Some(240),
        preferred_session_mins: Some(30),
        progress_pct: 0,
        tags: vec!["relaxing".to_string()],
        notes: "Watch for discount".to_string(),
        updated_at: now,
    })?;

    store.upsert_bundle(&BundleRecord {
        id: "hb-1".to_string(),
        title: "Indie Spotlight".to_string(),
        store_id: "humble_bundle".to_string(),
        bundle_price_minor: Some(1000),
        currency: Some("EUR".to_string()),
        source: "humble".to_string(),
        url: None,
        expires_at: None,
        updated_at: now,
    })?;
    store.replace_bundle_items(
        "hb-1",
        &[BundleItemRecord {
            id: 0,
            bundle_id: "hb-1".to_string(),
            canonical_game_id: Some("canon-hades".to_string()),
            title: "Hades".to_string(),
            item_kind: "game".to_string(),
            individual_price_minor: Some(2499),
            currency: Some("EUR".to_string()),
        }],
    )?;

    let offer = Offer {
        id: "aurora-offer-1".to_string(),
        steam_app_id: Some(1_145_360),
        steam_package_id: None,
        steam_bundle_id: None,
        title: "Hades".to_string(),
        description: "Verified free offer".to_string(),
        publisher: Some("Supergiant".to_string()),
        developer: Some("Supergiant".to_string()),
        content_type: "game".to_string(),
        category: OfferCategory::FreeToKeep,
        original_price_cents: Some(2499),
        current_price_cents: Some(0),
        currency: Some("EUR".to_string()),
        discount_percent: Some(100),
        starts_at: Some(now - Duration::hours(1)),
        expires_at: Some(now + Duration::hours(12)),
        store_url: "https://store.steampowered.com/app/1145360/".to_string(),
        image_url: None,
        source_provider: "gamerpower".to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::NotOwned,
        required_base_app_id: None,
        status: OfferStatus::Available,
        last_verified_at: Some(now),
        verification_status: VerificationStatus::Verified,
        first_seen_at: now,
        updated_at: now,
    };
    store.upsert_offers(&[offer])?;
    Ok(())
}

#[test]
fn aurora_binary_executes_all_new_intelligence_subcommands_with_json_and_table_output() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("aurora-data");
    std::fs::create_dir_all(&data_dir).unwrap();
    seed_aurora_vault(&data_dir).unwrap();

    for args in [
        vec!["discover", "--dry-run", "--json"],
        vec!["library", "--json"],
        vec!["accounts", "--json"],
        vec!["wishlist", "--json"],
        vec!["duplicates", "--json"],
        vec!["dlc", "--json"],
        vec!["bundles", "--json"],
        vec!["hardware", "--preset", "dell-latitude-5530", "--json"],
        vec![
            "backlog",
            "--playnext",
            "--include-unowned",
            "--session",
            "30m",
            "--json",
        ],
        vec!["health", "--json"],
        vec!["doctor", "--json"],
        vec![
            "claim",
            "--dry-run",
            "--offer-id",
            "aurora-offer-1",
            "--json",
        ],
    ] {
        let out = Command::new(aurora_bin())
            .env("SFV_DATA_DIR", &data_dir)
            .args(&args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "aurora {:?} failed: stderr={}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        let parsed: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(parsed.is_object() || parsed.is_array());
    }

    // Verify health reports all 11 Vault Doctor checks
    let health_out = Command::new(aurora_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["health", "--json"])
        .output()
        .unwrap();
    let health_json: Value = serde_json::from_slice(&health_out.stdout).unwrap();
    assert_eq!(health_json["checks"].as_array().unwrap().len(), 11);

    // Verify hardware preset output
    let hw_out = Command::new(aurora_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["hardware", "--preset", "dell-latitude-5530", "--json"])
        .output()
        .unwrap();
    let hw_json: Value = serde_json::from_slice(&hw_out.stdout).unwrap();
    assert_eq!(hw_json["active"]["dedicated_vram_mb"], 0);
    assert_eq!(hw_json["active"]["ram_mb"], 16_384);

    // Verify non-interactive safety blocks non-dry-run claim
    let blocked = Command::new(aurora_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["claim", "--offer-id", "aurora-offer-1", "--json"])
        .output()
        .unwrap();
    assert_eq!(blocked.status.code(), Some(5));

    // Verify table output works cleanly
    let table_out = Command::new(aurora_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["health"])
        .output()
        .unwrap();
    assert!(table_out.status.success());
    assert!(String::from_utf8_lossy(&table_out.stdout).contains("Vault Doctor"));
}
