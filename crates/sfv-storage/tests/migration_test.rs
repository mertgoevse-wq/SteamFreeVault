#![allow(clippy::unwrap_used)]

use std::path::Path;

use rusqlite::Connection;
use sfv_storage::{migrations::apply_migrations, VaultStore};

const LATEST_VERSION: i64 = 20_261_218_000_001;

fn legacy_database(conn: &Connection) {
    // Historical SQL is fixture setup only; every upgrade runs through apply_migrations.
    conn.execute_batch(include_str!("../migrations/0001_init.sql"))
        .unwrap();
    conn.execute_batch(
        "INSERT INTO schema_migrations VALUES (1, '2026-01-01T00:00:00Z');
         INSERT INTO offers (
             id, dedup_key, steam_app_id, title, description, developer, publisher,
             content_type, category, store_url, source_provider, regional_availability,
             ownership_status, status, verification_status, first_seen_at, updated_at
         ) VALUES (
             'offer-42', 'steam-app-42', 42, 'Existing game', 'Description', 'Developer',
             'Publisher', 'game', 'FREE_TO_KEEP', 'https://store.steampowered.com/app/42/',
             'steam_store', 'GLOBAL', 'OWNED', 'CLAIMED', 'VERIFIED',
             '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z'
         );
         INSERT INTO auth_state VALUES (
             1, '76561198000000000', 'Current persona', 1, 1, 1, 'keyring',
             '2026-01-02T00:00:00Z'
         );
         INSERT INTO owned_library_cache VALUES (42, 'Existing game', '2026-01-02T00:00:00Z');
         INSERT INTO claim_history (
             offer_id, title, category, status, source_provider, is_simulated, recorded_at
         ) VALUES ('offer-42', 'Existing game', 'FREE_TO_KEEP', 'CLAIMED', 'steam_store', 0,
                   '2026-01-01T00:00:00Z');
         INSERT INTO app_settings VALUES ('existing-setting', 'true');",
    )
    .unwrap();
}

fn count(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn migration_backups(path: &Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|entry| {
            entry
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("vault.db.pre-migration-")
                && entry.extension().is_some_and(|ext| ext == "bak")
        })
        .collect()
}

#[test]
fn fresh_database_uses_registered_universal_migrations() {
    let mut conn = Connection::open_in_memory().unwrap();
    apply_migrations(&mut conn).unwrap();

    for table in [
        "universal_products",
        "universal_accounts",
        "universal_entitlements",
        "store_capabilities",
    ] {
        assert_eq!(count(&conn, table), 0);
    }
    assert_eq!(count(&conn, "schema_migrations"), 5);
    assert!(conn
        .execute(
            "INSERT INTO universal_entitlements VALUES (
                 'invalid', 'steam', 'missing-account', 'missing-product', 'permanent',
                 '2026-01-01T00:00:00Z', NULL, 1)",
            [],
        )
        .is_err());
    assert_eq!(
        VaultStore::open_in_memory()
            .unwrap()
            .schema_version()
            .unwrap(),
        LATEST_VERSION
    );
}

#[test]
fn v1_upgrade_preserves_data_without_inventing_account_ownership() {
    let mut conn = Connection::open_in_memory().unwrap();
    legacy_database(&conn);
    apply_migrations(&mut conn).unwrap();

    let product: (String, String, String, String, String) = conn
        .query_row(
            "SELECT id, canonical_title, developer, publisher, created_at FROM universal_products",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        product,
        (
            "steam-app-42".into(),
            "Existing game".into(),
            "Developer".into(),
            "Publisher".into(),
            "2026-01-01T00:00:00Z".into()
        )
    );
    assert_eq!(count(&conn, "universal_accounts"), 0);
    assert_eq!(count(&conn, "universal_entitlements"), 0);
    for table in [
        "offers",
        "auth_state",
        "owned_library_cache",
        "claim_history",
        "app_settings",
    ] {
        assert_eq!(count(&conn, table), 1);
    }
    let account: String = conn
        .query_row("SELECT steam_id64 FROM auth_state", [], |row| row.get(0))
        .unwrap();
    assert_eq!(account, "76561198000000000");
    assert_eq!(
        conn.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    assert!(!conn
        .prepare("PRAGMA foreign_key_check")
        .unwrap()
        .exists([])
        .unwrap());
}

#[test]
fn repeating_runner_preserves_migration_timestamps_and_later_products() {
    let mut conn = Connection::open_in_memory().unwrap();
    legacy_database(&conn);
    apply_migrations(&mut conn).unwrap();
    conn.execute("UPDATE schema_migrations SET applied_at = 'original'", [])
        .unwrap();
    conn.execute(
        "UPDATE universal_products SET canonical_title = 'Updated title'",
        [],
    )
    .unwrap();

    apply_migrations(&mut conn).unwrap();

    assert_eq!(count(&conn, "schema_migrations"), 5);
    assert_eq!(
        conn.query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE applied_at = 'original'",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        5
    );
    assert_eq!(
        conn.query_row(
            "SELECT canonical_title FROM universal_products",
            [],
            |row| row.get::<_, String>(0)
        )
        .unwrap(),
        "Updated title"
    );
}

#[test]
fn failure_rolls_back_all_pending_migrations_and_ledger() {
    let mut conn = Connection::open_in_memory().unwrap();
    legacy_database(&conn);
    conn.execute_batch(
        "CREATE TRIGGER reject_correction BEFORE INSERT ON schema_migrations
         WHEN NEW.version = 20261216000002
         BEGIN SELECT RAISE(ABORT, 'injected migration failure'); END;",
    )
    .unwrap();

    let error = apply_migrations(&mut conn).unwrap_err();
    assert!(error.to_string().contains("injected migration failure"));
    assert_eq!(count(&conn, "schema_migrations"), 1);
    assert_eq!(
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name LIKE 'universal_%'",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(count(&conn, "offers"), 1);
    assert!(conn.is_autocommit());

    conn.execute_batch("DROP TRIGGER reject_correction")
        .unwrap();
    apply_migrations(&mut conn).unwrap();
    assert_eq!(count(&conn, "universal_accounts"), 0);
}

#[test]
fn file_upgrade_has_verified_pre_migration_backup_including_wal_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    legacy_database(&conn);

    let store = VaultStore::open(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), LATEST_VERSION);
    let backups = migration_backups(&path);
    assert_eq!(backups.len(), 1);
    let backup = Connection::open(&backups[0]).unwrap();
    assert_eq!(count(&backup, "schema_migrations"), 1);
    assert_eq!(count(&backup, "offers"), 1);
    assert_eq!(
        backup
            .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    drop(store);
    drop(backup);

    let reopened = VaultStore::open(&path).unwrap();
    assert_eq!(reopened.schema_version().unwrap(), LATEST_VERSION);
    assert_eq!(migration_backups(&path), backups);
}

#[test]
fn correction_preserves_placeholder_accounts_referenced_by_capabilities() {
    let mut conn = Connection::open_in_memory().unwrap();
    apply_migrations(&mut conn).unwrap();
    // Reproduce a previously applied universal schema with independently populated data.
    conn.execute_batch(
        "DELETE FROM schema_migrations WHERE version = 20261216000002;
         INSERT INTO universal_accounts VALUES ('steam-legacy-account', 'steam', 'Imported', 0, 0, 'now');
         INSERT INTO store_capabilities VALUES ('steam', 'steam-legacy-account', 'library', 'unknown', NULL, 'now');",
    ).unwrap();

    apply_migrations(&mut conn).unwrap();

    assert_eq!(count(&conn, "universal_accounts"), 1);
    assert_eq!(count(&conn, "store_capabilities"), 1);
}

#[test]
fn failed_file_upgrade_retains_recovery_backup_and_legacy_schema() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let conn = Connection::open(&path).unwrap();
    legacy_database(&conn);
    conn.execute_batch(
        "CREATE TRIGGER reject_correction BEFORE INSERT ON schema_migrations
         WHEN NEW.version = 20261216000002
         BEGIN SELECT RAISE(ABORT, 'injected migration failure'); END;",
    )
    .unwrap();

    assert!(VaultStore::open(&path).is_err());

    assert_eq!(count(&conn, "schema_migrations"), 1);
    assert_eq!(count(&conn, "claim_history"), 1);
    let backups = migration_backups(&path);
    assert_eq!(backups.len(), 1);
    let backup = Connection::open(&backups[0]).unwrap();
    assert_eq!(count(&backup, "schema_migrations"), 1);
    assert_eq!(count(&backup, "claim_history"), 1);
    assert_eq!(
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'universal_products'",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
}

#[test]
fn runner_rejects_existing_foreign_key_violations_without_marking_upgrade() {
    let mut conn = Connection::open_in_memory().unwrap();
    legacy_database(&conn);
    conn.pragma_update(None, "foreign_keys", "OFF").unwrap();
    conn.execute_batch(
        "INSERT INTO offer_sources VALUES ('missing', 'provider', 'https://example.com', 'now', 'now');",
    ).unwrap();

    assert!(apply_migrations(&mut conn).is_err());
    assert_eq!(count(&conn, "schema_migrations"), 1);
}
