use chrono::Utc;
use rusqlite::Connection;

use crate::backup::backup_connection;
use crate::error::StorageError;

struct Migration {
    version: i64,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: include_str!("../migrations/0001_init.sql"),
    },
    Migration {
        version: 20_261_216_000_001,
        sql: include_str!("../migrations/20261216000001_universal_vault.sql"),
    },
    Migration {
        version: 20_261_216_000_002,
        sql: include_str!("../migrations/20261216000002_remove_synthetic_account.sql"),
    },
    Migration {
        version: 20_261_217_000_001,
        sql: include_str!("../migrations/20261217000001_dlc_guardian.sql"),
    },
    Migration {
        version: 20_261_218_000_001,
        sql: include_str!("../migrations/20261218000001_aurora_platform.sql"),
    },
];

pub(crate) fn validate_database(conn: &Connection) -> Result<(), StorageError> {
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if !integrity.eq_ignore_ascii_case("ok") {
        return Err(StorageError::IntegrityFailed(integrity));
    }
    let mut statement = conn.prepare("PRAGMA foreign_key_check")?;
    if statement.exists([])? {
        return Err(StorageError::IntegrityFailed(
            "foreign_key_check reported orphaned rows".to_string(),
        ));
    }
    Ok(())
}

pub fn apply_migrations(conn: &mut Connection) -> Result<(), StorageError> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // Pin the read snapshot used by both the backup and the upgrade transaction.
    let tx = conn.transaction()?;
    let has_ledger: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_migrations')",
        [],
        |row| row.get(0),
    )?;
    let current_version: i64 = if has_ledger {
        tx.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?
    } else {
        0
    };
    validate_database(&tx)?;
    let pending: Vec<_> = MIGRATIONS
        .iter()
        .filter(|migration| migration.version > current_version)
        .collect();
    if pending.is_empty() {
        return Ok(());
    }

    let has_tables: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table')",
        [],
        |row| row.get(0),
    )?;
    if let Some(path) = tx.path().filter(|path| !path.is_empty() && has_tables) {
        let mut backup_path = std::ffi::OsString::from(path);
        backup_path.push(format!(
            ".pre-migration-{}-{}.bak",
            Utc::now().format("%Y%m%dT%H%M%S%.9f"),
            std::process::id()
        ));
        let backup_path = std::path::Path::new(&backup_path);
        // Reserve without overwriting an earlier recovery snapshot.
        let reservation = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(backup_path)?;
        drop(reservation);
        backup_connection(&tx, backup_path)?;
        let backup = Connection::open(backup_path)?;
        validate_database(&backup)?;
    }

    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )?;
    for migration in pending {
        tx.execute_batch(migration.sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
            rusqlite::params![migration.version, Utc::now().to_rfc3339()],
        )?;
    }
    validate_database(&tx)?;
    tx.commit()?;
    Ok(())
}
