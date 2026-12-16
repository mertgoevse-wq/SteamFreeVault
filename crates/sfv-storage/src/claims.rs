use chrono::Utc;
use rusqlite::params;
use sfv_core::{
    ClaimHistoryEntry, ClaimQueueItem, LibraryEntry, Offer, OfferCategory, OfferStatus,
    OwnershipStatus, VerificationStatus,
};

use crate::error::StorageError;
use crate::offers::parse_dt;
use crate::store::VaultStore;

impl VaultStore {
    pub fn enqueue_claim(
        &self,
        offer_id: &str,
        initial_status: OfferStatus,
        is_simulated: bool,
    ) -> Result<i64, StorageError> {
        let conn = self.lock_conn()?;
        let now_str = Utc::now().to_rfc3339();
        let status_json = serde_json::to_string(&initial_status)?;
        let paused: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(is_paused), 0) FROM claim_queue",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        conn.execute(
            "INSERT INTO claim_queue (offer_id, status, attempts, is_paused, is_simulated, created_at, updated_at)
             VALUES (?1, ?2, 0, ?3, ?4, ?5, ?5)
             ON CONFLICT(offer_id) DO UPDATE SET
                status = CASE
                    WHEN claim_queue.status = '\"CLAIMED\"' THEN claim_queue.status
                    ELSE excluded.status
                END,
                updated_at = excluded.updated_at",
            params![
                offer_id,
                status_json,
                paused,
                i64::from(is_simulated),
                now_str
            ],
        )?;

        Ok(conn.last_insert_rowid())
    }

    pub fn list_claim_queue(&self) -> Result<Vec<ClaimQueueItem>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT q.id, q.offer_id, o.title, o.category, o.store_url, q.status,
                    q.attempts, q.last_error, q.is_paused, q.is_simulated, q.created_at, q.updated_at
             FROM claim_queue q
             JOIN offers o ON o.id = q.offer_id
             ORDER BY q.created_at ASC",
        )?;

        let rows = stmt.query_map([], |row| {
            let cat_str: String = row.get(3)?;
            let status_str: String = row.get(5)?;
            let created_str: String = row.get(10)?;
            let updated_str: String = row.get(11)?;
            Ok(ClaimQueueItem {
                id: row.get(0)?,
                offer_id: row.get(1)?,
                title: row.get(2)?,
                category: serde_json::from_str(&cat_str).unwrap_or(OfferCategory::FreeToKeep),
                store_url: row.get(4)?,
                status: serde_json::from_str(&status_str).unwrap_or(OfferStatus::Pending),
                attempts: u32::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
                last_error: row.get(7)?,
                is_paused: row.get::<_, i64>(8)? != 0,
                is_simulated: row.get::<_, i64>(9)? != 0,
                created_at: parse_dt(&created_str).unwrap_or_else(Utc::now),
                updated_at: parse_dt(&updated_str).unwrap_or_else(Utc::now),
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn update_claim_queue_item(
        &self,
        offer_id: &str,
        status: OfferStatus,
        increment_attempts: bool,
        last_error: Option<&str>,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let status_json = serde_json::to_string(&status)?;
        let now_str = Utc::now().to_rfc3339();
        let inc = i64::from(increment_attempts);
        conn.execute(
            "UPDATE claim_queue
             SET status = ?2, attempts = attempts + ?3, last_error = ?4, updated_at = ?5
             WHERE offer_id = ?1",
            params![offer_id, status_json, inc, last_error, now_str],
        )?;
        Ok(())
    }

    pub fn set_claim_queue_paused(&self, paused: bool) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE claim_queue SET is_paused = ?1, updated_at = ?2",
            params![i64::from(paused), Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn record_claim_history(
        &self,
        offer: &Offer,
        status: OfferStatus,
        reason: Option<&str>,
        is_simulated: bool,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let cat_json = serde_json::to_string(&offer.category)?;
        let status_json = serde_json::to_string(&status)?;
        conn.execute(
            "INSERT INTO claim_history (
                offer_id, title, category, status, source_provider,
                original_price_cents, currency, reason, is_simulated, recorded_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                offer.id,
                offer.title,
                cat_json,
                status_json,
                offer.source_provider,
                offer.original_price_cents.map(|v| v as i64),
                offer.currency,
                reason,
                i64::from(is_simulated),
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_claim_history(
        &self,
        limit: usize,
        include_simulated: bool,
    ) -> Result<Vec<ClaimHistoryEntry>, StorageError> {
        let conn = self.lock_conn()?;
        let sql = if include_simulated {
            "SELECT id, offer_id, title, category, status, source_provider,
                    original_price_cents, currency, reason, is_simulated, recorded_at
             FROM claim_history ORDER BY id DESC LIMIT ?1"
        } else {
            "SELECT id, offer_id, title, category, status, source_provider,
                    original_price_cents, currency, reason, is_simulated, recorded_at
             FROM claim_history WHERE is_simulated = 0 ORDER BY id DESC LIMIT ?1"
        };
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let cat_str: String = row.get(3)?;
            let status_str: String = row.get(4)?;
            let rec_str: String = row.get(10)?;
            Ok(ClaimHistoryEntry {
                id: row.get(0)?,
                offer_id: row.get(1)?,
                title: row.get(2)?,
                category: serde_json::from_str(&cat_str).unwrap_or(OfferCategory::FreeToKeep),
                status: serde_json::from_str(&status_str).unwrap_or(OfferStatus::Unverified),
                source_provider: row.get(5)?,
                original_price_cents: row
                    .get::<_, Option<i64>>(6)?
                    .and_then(|v| u64::try_from(v).ok()),
                currency: row.get(7)?,
                reason: row.get(8)?,
                is_simulated: row.get::<_, i64>(9)? != 0,
                recorded_at: parse_dt(&rec_str).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    /// Lists only real verified claimed offers; simulated claims never appear here.
    pub fn list_claimed_library(&self) -> Result<Vec<LibraryEntry>, StorageError> {
        let conn = self.lock_conn()?;
        let claimed_json = serde_json::to_string(&OfferStatus::Claimed)?;
        let mut stmt = conn.prepare(
            "SELECT o.id, o.steam_app_id, o.title, o.category,
                    COALESCE((SELECT MAX(h.recorded_at) FROM claim_history h WHERE h.offer_id = o.id AND h.status = ?1 AND h.is_simulated = 0), o.updated_at) AS claimed_at,
                    o.original_price_cents, o.currency, o.source_provider,
                    o.ownership_status, o.verification_status, o.store_url
             FROM offers o
             WHERE o.status = ?1
               AND NOT EXISTS (
                   SELECT 1 FROM claim_queue q WHERE q.offer_id = o.id AND q.is_simulated = 1
               )
             ORDER BY claimed_at DESC",
        )?;

        let rows = stmt.query_map(params![claimed_json], |row| {
            let cat_str: String = row.get(3)?;
            let claimed_str: String = row.get(4)?;
            let own_str: String = row.get(8)?;
            let verif_str: String = row.get(9)?;
            Ok(LibraryEntry {
                offer_id: row.get(0)?,
                steam_app_id: row
                    .get::<_, Option<i64>>(1)?
                    .and_then(|v| u32::try_from(v).ok()),
                title: row.get(2)?,
                category: serde_json::from_str(&cat_str).unwrap_or(OfferCategory::FreeToKeep),
                claimed_at: parse_dt(&claimed_str).unwrap_or_else(Utc::now),
                original_price_cents: row
                    .get::<_, Option<i64>>(5)?
                    .and_then(|v| u64::try_from(v).ok()),
                currency: row.get(6)?,
                source_provider: row.get(7)?,
                ownership_status: serde_json::from_str(&own_str)
                    .unwrap_or(OwnershipStatus::Unknown),
                verification_status: serde_json::from_str(&verif_str)
                    .unwrap_or(VerificationStatus::Unverified),
                store_url: row.get(10)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }
}
