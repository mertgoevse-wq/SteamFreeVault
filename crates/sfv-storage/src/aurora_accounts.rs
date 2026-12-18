use chrono::{DateTime, Utc};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::error::StorageError;
use crate::offers::parse_dt;
use crate::store::VaultStore;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuroraProfile {
    pub id: String,
    pub name: String,
    pub share_collections_readonly: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreAccountRecord {
    pub id: String,
    pub profile_id: String,
    pub store_id: String,
    pub account_name: String,
    pub account_group: Option<String>,
    pub avatar_path: Option<String>,
    pub is_authenticated: bool,
    pub is_primary: bool,
    pub auth_state: String,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub import_source: Option<String>,
    pub missing_permissions: Option<String>,
    pub updated_at: DateTime<Utc>,
}

fn generate_slug_id(prefix: &str, name: &str) -> String {
    let clean: String = name
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = clean.trim_matches('-');
    let suffix = Utc::now().timestamp_nanos_opt().unwrap_or_default();
    if trimmed.is_empty() {
        format!("{prefix}-{suffix}")
    } else {
        format!("{prefix}-{trimmed}-{suffix}")
    }
}

#[derive(Debug, Clone)]
pub struct NewStoreAccount<'a> {
    pub profile_id: &'a str,
    pub store_id: &'a str,
    pub account_name: &'a str,
    pub account_group: Option<&'a str>,
    pub avatar_path: Option<&'a str>,
    pub is_authenticated: bool,
    pub is_primary: bool,
}

impl VaultStore {
    pub fn create_profile(
        &self,
        name: &str,
        share_collections_readonly: bool,
    ) -> Result<AuroraProfile, StorageError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(StorageError::InvalidInput(
                "profile name must not be empty".to_string(),
            ));
        }
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let id = generate_slug_id("prof", trimmed);
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO aurora_profiles (id, name, share_collections_readonly, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![id, trimmed, i64::from(share_collections_readonly), now_str],
        )?;
        Ok(AuroraProfile {
            id,
            name: trimmed.to_string(),
            share_collections_readonly,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn list_profiles(&self) -> Result<Vec<AuroraProfile>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, share_collections_readonly, created_at, updated_at
             FROM aurora_profiles ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let created_s: String = row.get(3)?;
            let updated_s: String = row.get(4)?;
            Ok(AuroraProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                share_collections_readonly: row.get::<_, i64>(2)? != 0,
                created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
                updated_at: parse_dt(&updated_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn ensure_default_profile(&self) -> Result<AuroraProfile, StorageError> {
        let existing = self.list_profiles()?;
        if let Some(first) = existing.into_iter().next() {
            return Ok(first);
        }
        self.create_profile("Default", false)
    }

    pub fn upsert_store_account(
        &self,
        input: &NewStoreAccount<'_>,
    ) -> Result<StoreAccountRecord, StorageError> {
        let trimmed_name = input.account_name.trim();
        if trimmed_name.is_empty() {
            return Err(StorageError::InvalidInput(
                "account name must not be empty".to_string(),
            ));
        }
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let account_id = generate_slug_id(input.store_id, trimmed_name);
        let auth_state = if input.is_authenticated {
            "authenticated".to_string()
        } else {
            "manual_or_unlinked".to_string()
        };

        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        if input.is_primary {
            tx.execute(
                "UPDATE universal_accounts SET is_primary = 0
                 WHERE store_id = ?1 AND id IN (
                    SELECT account_id FROM store_account_profiles WHERE profile_id = ?2
                 )",
                params![input.store_id, input.profile_id],
            )?;
        }
        tx.execute(
            "INSERT INTO universal_accounts (
                id, store_id, account_name, is_authenticated, is_primary, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                account_id,
                input.store_id,
                trimmed_name,
                i64::from(input.is_authenticated),
                i64::from(input.is_primary),
                now_str,
            ],
        )?;
        tx.execute(
            "INSERT INTO store_account_profiles (
                account_id, profile_id, display_label, avatar_path, account_group, auth_state
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                account_id,
                input.profile_id,
                trimmed_name,
                input.avatar_path,
                input.account_group,
                auth_state,
            ],
        )?;
        tx.commit()?;

        Ok(StoreAccountRecord {
            id: account_id,
            profile_id: input.profile_id.to_string(),
            store_id: input.store_id.to_string(),
            account_name: trimmed_name.to_string(),
            account_group: input.account_group.map(str::to_string),
            avatar_path: input.avatar_path.map(str::to_string),
            is_authenticated: input.is_authenticated,
            is_primary: input.is_primary,
            auth_state,
            last_synced_at: None,
            import_source: None,
            missing_permissions: None,
            updated_at: now,
        })
    }

    pub fn list_store_accounts(
        &self,
        profile_id: Option<&str>,
    ) -> Result<Vec<StoreAccountRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let sql = "SELECT ua.id, sap.profile_id, ua.store_id, ua.account_name,
                          sap.account_group, sap.avatar_path, ua.is_authenticated,
                          ua.is_primary, sap.auth_state, sap.last_synced_at,
                          sap.import_source, sap.missing_permissions, ua.updated_at
                   FROM universal_accounts ua
                   INNER JOIN store_account_profiles sap ON sap.account_id = ua.id
                   WHERE (?1 IS NULL OR sap.profile_id = ?1)
                   ORDER BY ua.store_id ASC, ua.is_primary DESC, ua.account_name ASC";
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![profile_id], |row| {
            let synced_s: Option<String> = row.get(9)?;
            let updated_s: String = row.get(12)?;
            Ok(StoreAccountRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                store_id: row.get(2)?,
                account_name: row.get(3)?,
                account_group: row.get(4)?,
                avatar_path: row.get(5)?,
                is_authenticated: row.get::<_, i64>(6)? != 0,
                is_primary: row.get::<_, i64>(7)? != 0,
                auth_state: row.get(8)?,
                last_synced_at: synced_s.and_then(|s| parse_dt(&s)),
                import_source: row.get(10)?,
                missing_permissions: row.get(11)?,
                updated_at: parse_dt(&updated_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn rename_store_account(
        &self,
        account_id: &str,
        new_name: &str,
        account_group: Option<&str>,
    ) -> Result<(), StorageError> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(StorageError::InvalidInput(
                "account name must not be empty".to_string(),
            ));
        }
        let now_str = Utc::now().to_rfc3339();
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let changed = tx.execute(
            "UPDATE universal_accounts SET account_name = ?2, updated_at = ?3 WHERE id = ?1",
            params![account_id, trimmed, now_str],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(account_id.to_string()));
        }
        tx.execute(
            "UPDATE store_account_profiles
             SET display_label = ?2, account_group = ?3
             WHERE account_id = ?1",
            params![account_id, trimmed, account_group],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn set_primary_store_account(&self, account_id: &str) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let (store_id, profile_id): (String, String) = tx
            .query_row(
                "SELECT ua.store_id, sap.profile_id
                 FROM universal_accounts ua
                 INNER JOIN store_account_profiles sap ON sap.account_id = ua.id
                 WHERE ua.id = ?1",
                params![account_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => {
                    StorageError::NotFound(account_id.to_string())
                }
                other => StorageError::Sqlite(other),
            })?;
        tx.execute(
            "UPDATE universal_accounts SET is_primary = 0
             WHERE store_id = ?1 AND id IN (
                SELECT account_id FROM store_account_profiles WHERE profile_id = ?2
             )",
            params![store_id, profile_id],
        )?;
        tx.execute(
            "UPDATE universal_accounts SET is_primary = 1, updated_at = ?2 WHERE id = ?1",
            params![account_id, Utc::now().to_rfc3339()],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn remove_store_account(&self, account_id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let rows = conn.execute(
            "DELETE FROM universal_accounts WHERE id = ?1",
            params![account_id],
        )?;
        if rows == 0 {
            return Err(StorageError::NotFound(account_id.to_string()));
        }
        Ok(())
    }
}
