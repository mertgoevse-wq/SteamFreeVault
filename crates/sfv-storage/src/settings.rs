use chrono::{DateTime, Utc};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sfv_core::{AppSettings, AuthCapabilities, ClaimMode};

use crate::error::StorageError;
use crate::offers::parse_dt;
use crate::store::VaultStore;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SchedulerState {
    pub last_scan_at: Option<DateTime<Utc>>,
    pub next_scan_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub is_paused: bool,
}

impl VaultStore {
    pub fn load_settings(&self) -> Result<AppSettings, StorageError> {
        let conn = self.lock_conn()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = 'app_settings'",
                [],
                |row| row.get(0),
            )
            .ok();

        match raw {
            Some(json) => {
                let mut settings: AppSettings = serde_json::from_str(&json)?;
                // Never allow unauthorized AutoClaim activation via edited database/config.
                if settings.operating_mode == ClaimMode::AutoClaim {
                    settings.operating_mode = ClaimMode::AssistedClaim;
                }
                Ok(settings)
            }
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), StorageError> {
        let mut sanitized = settings.clone();
        if sanitized.operating_mode == ClaimMode::AutoClaim {
            sanitized.operating_mode = ClaimMode::AssistedClaim;
        }
        let conn = self.lock_conn()?;
        let json = serde_json::to_string(&sanitized)?;
        conn.execute(
            "INSERT INTO app_settings (key, value_json) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![json],
        )?;
        Ok(())
    }

    pub fn get_setting_value(&self, key: &str) -> Result<Option<String>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare("SELECT value_json FROM app_settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set_setting_value(&self, key: &str, value_json: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO app_settings (key, value_json) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, value_json],
        )?;
        Ok(())
    }

    pub fn load_auth_capabilities(&self) -> Result<AuthCapabilities, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT steam_id64, persona_name, identity_verified, library_sync_available, library_owned_count, storage_backend
                 FROM auth_state WHERE id = 1",
                [],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, Option<i64>>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                },
            )
            .ok();

        let mut caps = AuthCapabilities::default();
        if let Some((steam_id, persona, id_ok, lib_ok, owned_count, backend)) = row {
            caps.steam_id64 = steam_id;
            caps.persona_name = persona;
            caps.identity_verified = id_ok != 0;
            caps.library_sync_available = lib_ok != 0;
            caps.library_owned_count = owned_count.and_then(|v| u64::try_from(v).ok());
            caps.storage_backend = backend;
        }
        Ok(caps)
    }

    pub fn save_auth_capabilities(&self, caps: &AuthCapabilities) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO auth_state (
                id, steam_id64, persona_name, identity_verified, library_sync_available,
                library_owned_count, storage_backend, updated_at
             ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                steam_id64 = excluded.steam_id64,
                persona_name = excluded.persona_name,
                identity_verified = excluded.identity_verified,
                library_sync_available = excluded.library_sync_available,
                library_owned_count = excluded.library_owned_count,
                storage_backend = excluded.storage_backend,
                updated_at = excluded.updated_at",
            params![
                caps.steam_id64,
                caps.persona_name,
                i64::from(caps.identity_verified),
                i64::from(caps.library_sync_available),
                caps.library_owned_count.map(|v| v as i64),
                caps.storage_backend,
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn clear_auth_data(&self) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM auth_state WHERE id = 1", [])?;
        conn.execute("DELETE FROM owned_library_cache", [])?;
        Ok(())
    }

    pub fn load_scheduler_state(&self) -> Result<SchedulerState, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT last_scan_at, next_scan_at, last_error, is_paused FROM scheduler_meta WHERE id = 1",
                [],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                },
            )
            .ok();

        Ok(match row {
            Some((last_s, next_s, err, paused)) => SchedulerState {
                last_scan_at: last_s.and_then(|s| parse_dt(&s)),
                next_scan_at: next_s.and_then(|s| parse_dt(&s)),
                last_error: err,
                is_paused: paused != 0,
            },
            None => SchedulerState::default(),
        })
    }

    pub fn save_scheduler_state(&self, state: &SchedulerState) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO scheduler_meta (id, last_scan_at, next_scan_at, last_error, is_paused)
             VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                last_scan_at = excluded.last_scan_at,
                next_scan_at = excluded.next_scan_at,
                last_error = excluded.last_error,
                is_paused = excluded.is_paused",
            params![
                state.last_scan_at.map(|d| d.to_rfc3339()),
                state.next_scan_at.map(|d| d.to_rfc3339()),
                state.last_error,
                i64::from(state.is_paused),
            ],
        )?;
        Ok(())
    }

    pub fn reset_all_data(&self) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        for table in [
            "media_cache_index",
            "reversible_actions",
            "notification_center",
            "deal_agent_preferences",
            "game_journal_entries",
            "saved_filters",
            "collection_items",
            "collections",
            "backlog_entries",
            "hardware_profiles",
            "price_observations",
            "bundle_items",
            "bundles",
            "claim_evidence_history",
            "gamedna_relations",
            "store_products",
            "game_editions",
            "canonical_games",
            "store_account_profiles",
            "universal_entitlements",
            "universal_accounts",
            "universal_products",
            "store_capabilities",
            "aurora_profiles",
            "dlc_guardian_status",
            "claim_queue",
            "claim_history",
            "offer_sources",
            "offers",
            "owned_library_cache",
            "notification_log",
            "app_settings",
            "auth_state",
            "scheduler_meta",
        ] {
            tx.execute(&format!("DELETE FROM {table}"), [])?;
        }
        tx.commit()?;
        Ok(())
    }
}
