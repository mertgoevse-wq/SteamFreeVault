use std::path::Path;
use std::process::Command;

use chrono::{Duration, Utc};
use serde_json::Value;
use sfv_core::{
    Offer, OfferCategory, OfferStatus, OwnershipStatus, RegionalAvailability, VerificationStatus,
};
use sfv_scheduler::ScanLock;
use sfv_storage::VaultStore;

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_steamfreevault")
}

fn seed_offer(
    data_dir: &Path,
    id: &str,
    app_id: u32,
    cat: OfferCategory,
) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = data_dir.join("steamfreevault.db");
    let store = VaultStore::open(&db_path)?;
    let now = Utc::now();
    let offer = Offer {
        id: id.to_string(),
        steam_app_id: Some(app_id),
        steam_package_id: None,
        steam_bundle_id: None,
        title: format!("CLI Test Offer {id}"),
        description: "Limited free promotion.".to_string(),
        publisher: Some("Publisher".to_string()),
        developer: Some("Developer".to_string()),
        content_type: "game".to_string(),
        category: cat,
        original_price_cents: Some(1999),
        current_price_cents: Some(0),
        currency: Some("EUR".to_string()),
        discount_percent: Some(100),
        starts_at: Some(now - Duration::hours(1)),
        expires_at: Some(now + Duration::hours(24)),
        store_url: format!("https://store.steampowered.com/app/{app_id}/"),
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
    store.upsert_offers(std::slice::from_ref(&offer))?;
    store.record_claim_history(&offer, OfferStatus::Available, Some("seeded"), false)?;
    Ok(())
}

#[test]
fn cli_version_and_doctor_json() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sfv-data");
    std::fs::create_dir_all(&data_dir).unwrap();

    let ver_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["version", "--json"])
        .output()
        .unwrap();
    assert!(ver_out.status.success());
    let ver_json: Value = serde_json::from_slice(&ver_out.stdout).unwrap();
    assert_eq!(ver_json["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(ver_json["auto_claim_supported"], false);

    let doc_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["doctor", "--json"])
        .output()
        .unwrap();
    assert!(doc_out.status.success());
    let doc_json: Value = serde_json::from_slice(&doc_out.stdout).unwrap();
    assert_eq!(doc_json["db_integrity"], "ok");
    assert_eq!(doc_json["schema_version"], 20_261_218_000_001_i64);
    assert_eq!(doc_json["auto_claim_supported"], false);
}

#[test]
fn cli_offers_status_and_claim_dry_run_isolation() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sfv-data");
    std::fs::create_dir_all(&data_dir).unwrap();
    seed_offer(&data_dir, "cli-ftk-1", 245_600, OfferCategory::FreeToKeep).unwrap();

    let offers_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["offers", "--type", "free-to-keep", "--json"])
        .output()
        .unwrap();
    assert!(offers_out.status.success());
    let offers_json: Value = serde_json::from_slice(&offers_out.stdout).unwrap();
    assert_eq!(offers_json.as_array().unwrap().len(), 1);
    assert_eq!(offers_json[0]["id"], "cli-ftk-1");

    let claim_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["claim", "--dry-run", "--offer-id", "cli-ftk-1", "--json"])
        .output()
        .unwrap();
    assert!(claim_out.status.success());
    let claim_json: Value = serde_json::from_slice(&claim_out.stdout).unwrap();
    assert_eq!(claim_json["results"][0]["is_simulated"], true);
    assert_eq!(claim_json["results"][0]["status"], "CLAIMED");

    let claim_blocked = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["claim", "--offer-id", "cli-ftk-1", "--json"])
        .output()
        .unwrap();
    assert_eq!(claim_blocked.status.code(), Some(5));

    let status_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["status", "--json"])
        .output()
        .unwrap();
    assert!(status_out.status.success());
    let status_json: Value = serde_json::from_slice(&status_out.stdout).unwrap();
    assert_eq!(status_json["statistics"]["claimed_games"], 0);
    assert_eq!(status_json["statistics"]["verified_savings_cents"], 0);
    assert_eq!(status_json["auth"]["auto_claim_supported"], false);
}

#[test]
fn cli_config_and_providers_list() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sfv-data");
    std::fs::create_dir_all(&data_dir).unwrap();

    let cfg_set_ok = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["config", "set", "scan_interval_minutes", "60", "--json"])
        .output()
        .unwrap();
    assert!(cfg_set_ok.status.success());
    let cfg_json: Value = serde_json::from_slice(&cfg_set_ok.stdout).unwrap();
    assert_eq!(cfg_json["scan_interval_minutes"], 60);

    let cfg_set_auto = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["config", "set", "operating_mode", "auto_claim", "--json"])
        .output()
        .unwrap();
    assert_eq!(cfg_set_auto.status.code(), Some(5));

    let prov_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["providers", "list", "--json"])
        .output()
        .unwrap();
    assert!(prov_out.status.success());
    let prov_json: Value = serde_json::from_slice(&prov_out.stdout).unwrap();
    let list = prov_json.as_array().unwrap();
    assert!(list.iter().any(|p| p["provider_id"] == "gamerpower"));
    assert!(list
        .iter()
        .any(|p| p["provider_id"] == "isthereanydeal" && p["configured"] == false));
}

#[test]
fn cli_export_backup_and_restore() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sfv-data");
    std::fs::create_dir_all(&data_dir).unwrap();
    seed_offer(&data_dir, "cli-ftk-1", 245_600, OfferCategory::FreeToKeep).unwrap();

    let json_export_path = tmp.path().join("export-offers.json");
    let csv_export_path = tmp.path().join("export-history.csv");
    let exp_json_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args([
            "export",
            "--format",
            "json",
            "--output",
            json_export_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(exp_json_out.status.success());
    let exported_offers: Value =
        serde_json::from_str(&std::fs::read_to_string(&json_export_path).unwrap()).unwrap();
    assert_eq!(exported_offers.as_array().unwrap().len(), 1);

    let exp_csv_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args([
            "export",
            "--format",
            "csv",
            "--output",
            csv_export_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(exp_csv_out.status.success());
    assert!(std::fs::read_to_string(&csv_export_path)
        .unwrap()
        .contains("cli-ftk-1"));

    let backup_path = tmp.path().join("vault-backup.db");
    let backup_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args([
            "backup",
            "--output",
            backup_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(backup_out.status.success());
    assert!(backup_path.exists());

    seed_offer(
        &data_dir,
        "cli-after-backup",
        999_888,
        OfferCategory::FreeToKeep,
    )
    .unwrap();

    let restore_out = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["restore", backup_path.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(restore_out.status.success());

    let offers_after_restore = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["offers", "--json"])
        .output()
        .unwrap();
    assert!(offers_after_restore.status.success());
    let restored_list: Value = serde_json::from_slice(&offers_after_restore.stdout).unwrap();
    assert_eq!(restored_list.as_array().unwrap().len(), 1);
    assert_eq!(restored_list[0]["id"], "cli-ftk-1");
}

#[test]
fn cli_scan_exits_with_code_6_when_scan_lock_is_held() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("sfv-data");
    std::fs::create_dir_all(&data_dir).unwrap();

    let _held_lock = ScanLock::try_acquire(&data_dir.join("scan.lock")).unwrap();
    let scan_locked = Command::new(cli_bin())
        .env("SFV_DATA_DIR", &data_dir)
        .args(["scan", "--json"])
        .output()
        .unwrap();
    assert_eq!(scan_locked.status.code(), Some(6));
}
