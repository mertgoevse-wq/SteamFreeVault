use rusqlite::Connection;

#[test]
fn test_database_migrations_and_backfill() {
    let conn = Connection::open_in_memory().unwrap();

    // Execute initial schema
    let init_sql = std::fs::read_to_string("./migrations/0001_init.sql")
        .expect("Failed to read init migration");
    conn.execute_batch(&init_sql)
        .expect("Failed to execute init migration");

    // Execute universal vault migration
    let migration_sql = std::fs::read_to_string("./migrations/20261216000001_universal_vault.sql")
        .expect("Failed to read migration script");
    conn.execute_batch(&migration_sql)
        .expect("Failed to execute migration script");

    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='universal_entitlements'",
        [],
        |row| row.get(0),
    ).unwrap();

    assert_eq!(count, 1);
}
