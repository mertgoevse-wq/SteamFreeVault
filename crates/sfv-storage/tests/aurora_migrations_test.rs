use rusqlite::Connection;
use sfv_storage::{migrations::apply_migrations, NewStoreAccount, VaultStore};

const AURORA_LATEST_VERSION: i64 = 20_261_218_000_001;

#[test]
fn aurora_platform_migration_creates_all_domain_tables_and_enforces_foreign_keys() {
    let store = VaultStore::open_in_memory().unwrap();
    assert_eq!(store.schema_version().unwrap(), AURORA_LATEST_VERSION);
    assert_eq!(store.check_integrity().unwrap().to_lowercase(), "ok");

    let conn = Connection::open_in_memory().unwrap();
    let mut conn = conn;
    apply_migrations(&mut conn).unwrap();

    let required_tables = [
        "aurora_profiles",
        "canonical_games",
        "game_editions",
        "store_products",
        "gamedna_relations",
        "claim_evidence_history",
        "bundles",
        "bundle_items",
        "price_observations",
        "hardware_profiles",
        "backlog_entries",
        "collections",
        "collection_items",
        "saved_filters",
        "game_journal_entries",
        "deal_agent_preferences",
        "notification_center",
        "reversible_actions",
        "media_cache_index",
    ];
    for table in required_tables {
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(exists, 1, "missing table {table}");
    }

    // Foreign keys must block orphaned backlog entries or bundle items.
    assert!(conn
        .execute(
            "INSERT INTO backlog_entries (
                canonical_game_id, profile_id, play_status, priority, updated_at
             ) VALUES ('missing-game', 'missing-profile', 'unplayed', 0, '2026-12-18T00:00:00Z')",
            [],
        )
        .is_err());
}

#[test]
fn aurora_profile_and_account_roundtrip_enforces_isolation() {
    let store = VaultStore::open_in_memory().unwrap();
    let p1 = store.create_profile("Main Desk", false).unwrap();
    let p2 = store.create_profile("Laptop", true).unwrap();
    assert_ne!(p1.id, p2.id);

    let acc1 = store
        .upsert_store_account(&NewStoreAccount {
            profile_id: &p1.id,
            store_id: "steam",
            account_name: "MainSteam",
            account_group: Some("Work"),
            avatar_path: None,
            is_authenticated: true,
            is_primary: true,
        })
        .unwrap();
    let acc2 = store
        .upsert_store_account(&NewStoreAccount {
            profile_id: &p2.id,
            store_id: "epic",
            account_name: "LaptopEpic",
            account_group: None,
            avatar_path: None,
            is_authenticated: false,
            is_primary: true,
        })
        .unwrap();

    let p1_accounts = store.list_store_accounts(Some(&p1.id)).unwrap();
    assert_eq!(p1_accounts.len(), 1);
    assert_eq!(p1_accounts[0].id, acc1.id);

    let all_accounts = store.list_store_accounts(None).unwrap();
    assert_eq!(all_accounts.len(), 2);
    assert!(all_accounts.iter().any(|a| a.id == acc2.id));
}
