use std::path::Path;

use rusqlite::backup::Backup;
use rusqlite::Connection;

use crate::error::StorageError;
use crate::offers::OfferFilter;
use crate::store::VaultStore;

pub(crate) fn backup_connection(conn: &Connection, backup_path: &Path) -> Result<(), StorageError> {
    let mut dst = Connection::open(backup_path)?;
    let backup = Backup::new(conn, &mut dst)?;
    backup.run_to_completion(100, std::time::Duration::from_millis(10), None)?;
    Ok(())
}

impl VaultStore {
    pub fn export_offers_json_string(&self) -> Result<(String, usize), StorageError> {
        let offers = self.list_offers(&OfferFilter {
            include_excluded_defaults: true,
            ..OfferFilter::default()
        })?;
        let count = offers.len();
        let json = serde_json::to_string_pretty(&offers)?;
        Ok((json, count))
    }

    pub fn export_offers_json(&self, target: &Path) -> Result<usize, StorageError> {
        let (json, count) = self.export_offers_json_string()?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(target, json)?;
        Ok(count)
    }

    pub fn export_history_csv_string(&self) -> Result<(String, usize), StorageError> {
        let history = self.list_claim_history(10_000, false)?;
        let count = history.len();
        let mut writer = csv::Writer::from_writer(Vec::new());
        writer.write_record([
            "id",
            "offer_id",
            "title",
            "category",
            "status",
            "source_provider",
            "original_price_cents",
            "currency",
            "reason",
            "recorded_at",
        ])?;
        for row in history {
            writer.write_record([
                row.id.to_string(),
                row.offer_id,
                row.title,
                row.category.as_str().to_string(),
                row.status.as_str().to_string(),
                row.source_provider,
                row.original_price_cents
                    .map(|p| p.to_string())
                    .unwrap_or_default(),
                row.currency.unwrap_or_default(),
                row.reason.unwrap_or_default(),
                row.recorded_at.to_rfc3339(),
            ])?;
        }
        writer.flush()?;
        let bytes = writer
            .into_inner()
            .map_err(|err| StorageError::Io(err.into_error()))?;
        let csv_text = String::from_utf8(bytes)
            .map_err(|err| StorageError::IntegrityFailed(err.to_string()))?;
        Ok((csv_text, count))
    }

    pub fn export_history_csv(&self, target: &Path) -> Result<usize, StorageError> {
        let (csv_text, count) = self.export_history_csv_string()?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(target, csv_text)?;
        Ok(count)
    }

    pub fn create_backup(&self, backup_path: &Path) -> Result<(), StorageError> {
        if let Some(parent) = backup_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = self.lock_conn()?;
        backup_connection(&conn, backup_path)
    }

    /// Validates backup integrity and schema before replacing the active database file.
    pub fn restore_backup_into(
        backup_path: &Path,
        live_db_path: &Path,
    ) -> Result<(), StorageError> {
        if !backup_path.exists() {
            return Err(StorageError::NotFound(backup_path.display().to_string()));
        }

        let probe = Connection::open(backup_path)?;
        let integrity: String = probe
            .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
            .map_err(|err| StorageError::IntegrityFailed(err.to_string()))?;
        if !integrity.eq_ignore_ascii_case("ok") {
            return Err(StorageError::IntegrityFailed(integrity));
        }
        let has_offers_table: i64 = probe
            .query_row(
                "SELECT COUNT(1) FROM sqlite_master WHERE type='table' AND name='offers'",
                [],
                |row| row.get(0),
            )
            .map_err(|err| StorageError::IntegrityFailed(err.to_string()))?;
        if has_offers_table == 0 {
            return Err(StorageError::IntegrityFailed(
                "backup is missing offers table".to_string(),
            ));
        }
        drop(probe);

        if let Some(parent) = live_db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(backup_path, live_db_path)?;
        Ok(())
    }
}
