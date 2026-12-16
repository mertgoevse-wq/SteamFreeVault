use chrono::Utc;
use rusqlite::params;
use sfv_core::{NotificationCategory, ProviderHealthStatus, ProviderStat};

use crate::error::StorageError;
use crate::offers::parse_dt;
use crate::store::VaultStore;

impl VaultStore {
    pub fn ensure_provider_registered(&self, provider: &ProviderStat) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let health_json = serde_json::to_string(&provider.health)?;
        conn.execute(
            "INSERT INTO provider_state (
                provider_id, display_name, enabled, configured, requires_api_key,
                health, offers_found, error_count, success_count, interval_minutes,
                last_success_at, last_error, rate_limit_note
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            ON CONFLICT(provider_id) DO UPDATE SET
                display_name = excluded.display_name,
                configured = excluded.configured,
                requires_api_key = excluded.requires_api_key,
                rate_limit_note = excluded.rate_limit_note,
                health = CASE WHEN excluded.configured = 0 THEN '\"NOT_CONFIGURED\"' ELSE provider_state.health END",
            params![
                provider.provider_id,
                provider.display_name,
                i64::from(provider.enabled),
                i64::from(provider.configured),
                i64::from(provider.requires_api_key),
                health_json,
                provider.offers_found as i64,
                provider.error_count as i64,
                provider.success_count as i64,
                i64::from(provider.interval_minutes),
                provider.last_success_at.map(|d| d.to_rfc3339()),
                provider.last_error,
                provider.rate_limit_note,
            ],
        )?;
        Ok(())
    }

    pub fn list_providers(&self) -> Result<Vec<ProviderStat>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT provider_id, display_name, enabled, configured, requires_api_key,
                    health, offers_found, error_count, success_count, interval_minutes,
                    last_success_at, last_error, rate_limit_note
             FROM provider_state ORDER BY provider_id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let health_str: String = row.get(5)?;
            let last_ok_str: Option<String> = row.get(10)?;
            Ok(ProviderStat {
                provider_id: row.get(0)?,
                display_name: row.get(1)?,
                enabled: row.get::<_, i64>(2)? != 0,
                configured: row.get::<_, i64>(3)? != 0,
                requires_api_key: row.get::<_, i64>(4)? != 0,
                health: serde_json::from_str(&health_str)
                    .unwrap_or(ProviderHealthStatus::NotConfigured),
                offers_found: u64::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
                error_count: u64::try_from(row.get::<_, i64>(7)?).unwrap_or(0),
                success_count: u64::try_from(row.get::<_, i64>(8)?).unwrap_or(0),
                interval_minutes: u32::try_from(row.get::<_, i64>(9)?).unwrap_or(120),
                last_success_at: last_ok_str.and_then(|s| parse_dt(&s)),
                last_error: row.get(11)?,
                rate_limit_note: row.get(12)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn set_provider_enabled(
        &self,
        provider_id: &str,
        enabled: bool,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let rows = conn.execute(
            "UPDATE provider_state SET enabled = ?2 WHERE provider_id = ?1",
            params![provider_id, i64::from(enabled)],
        )?;
        if rows == 0 {
            return Err(StorageError::NotFound(provider_id.to_string()));
        }
        Ok(())
    }

    pub fn record_provider_success(
        &self,
        provider_id: &str,
        offers_found: usize,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let healthy_json = serde_json::to_string(&ProviderHealthStatus::Healthy)?;
        conn.execute(
            "UPDATE provider_state
             SET health = ?2, offers_found = ?3, success_count = success_count + 1,
                 last_success_at = ?4, last_error = NULL
             WHERE provider_id = ?1",
            params![
                provider_id,
                healthy_json,
                offers_found as i64,
                Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }

    pub fn record_provider_error(
        &self,
        provider_id: &str,
        health: ProviderHealthStatus,
        error_message: &str,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let health_json = serde_json::to_string(&health)?;
        conn.execute(
            "UPDATE provider_state
             SET health = ?2, error_count = error_count + 1, last_error = ?3
             WHERE provider_id = ?1",
            params![provider_id, health_json, error_message],
        )?;
        Ok(())
    }

    pub fn has_notification_been_sent(&self, dedup_key: &str) -> Result<bool, StorageError> {
        let conn = self.lock_conn()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(1) FROM notification_log WHERE dedup_key = ?1",
            params![dedup_key],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn record_notification_sent(
        &self,
        dedup_key: &str,
        category: NotificationCategory,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let cat_json = serde_json::to_string(&category)?;
        conn.execute(
            "INSERT OR IGNORE INTO notification_log (dedup_key, category, sent_at) VALUES (?1, ?2, ?3)",
            params![dedup_key, cat_json, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }
}
