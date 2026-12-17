use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sfv_core::dlc::DlcCompatibilityState;
use sfv_core::StoreId;

use crate::error::StorageError;
use crate::store::VaultStore;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DlcGuardianStatusRecord {
    pub offer_id: String,
    pub store_id: StoreId,
    pub product_id: String,
    pub compatibility_state: DlcCompatibilityState,
    pub required_base_product_id: Option<String>,
    pub base_game_owned: bool,
    pub last_checked_at: DateTime<Utc>,
}

impl VaultStore {
    pub fn upsert_dlc_guardian_status(
        &self,
        record: &DlcGuardianStatusRecord,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO dlc_guardian_status (
                offer_id, store_id, product_id, compatibility_state,
                required_base_product_id, base_game_owned, last_checked_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(offer_id) DO UPDATE SET
                compatibility_state = ?4,
                required_base_product_id = ?5,
                base_game_owned = ?6,
                last_checked_at = ?7",
            rusqlite::params![
                record.offer_id,
                serde_json::to_string(&record.store_id)
                    .unwrap_or_default()
                    .trim_matches('"'),
                record.product_id,
                serde_json::to_string(&record.compatibility_state)
                    .unwrap_or_default()
                    .trim_matches('"'),
                record.required_base_product_id,
                i32::from(record.base_game_owned),
                record.last_checked_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_dlc_guardian_status(
        &self,
        offer_id: &str,
    ) -> Result<Option<DlcGuardianStatusRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT offer_id, store_id, product_id, compatibility_state,
                    required_base_product_id, base_game_owned, last_checked_at
             FROM dlc_guardian_status WHERE offer_id = ?1",
        )?;
        let mut rows = stmt.query(rusqlite::params![offer_id])?;
        if let Some(row) = rows.next()? {
            let store_id_str: String = row.get(1)?;
            let store_id: StoreId =
                serde_json::from_str(&format!("\"{store_id_str}\"")).unwrap_or(StoreId::Steam);
            let state_str: String = row.get(3)?;
            let state: DlcCompatibilityState = serde_json::from_str(&format!("\"{state_str}\""))
                .unwrap_or(DlcCompatibilityState::UnknownCompatibility);
            let base_owned_int: i32 = row.get(5)?;
            let last_checked_str: String = row.get(6)?;
            let last_checked_at = DateTime::parse_from_rfc3339(&last_checked_str)
                .map_or_else(|_| Utc::now(), |dt| dt.with_timezone(&Utc));

            Ok(Some(DlcGuardianStatusRecord {
                offer_id: row.get(0)?,
                store_id,
                product_id: row.get(2)?,
                compatibility_state: state,
                required_base_product_id: row.get(4)?,
                base_game_owned: base_owned_int != 0,
                last_checked_at,
            }))
        } else {
            Ok(None)
        }
    }
}
