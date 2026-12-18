use std::collections::BTreeSet;

use chrono::{DateTime, Datelike, Utc};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sfv_core::hardware::{HardwareProfile, OperatingSystemKind};
use sfv_core::HardwareProfileId;

use crate::error::StorageError;
use crate::offers::parse_dt;
use crate::store::VaultStore;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalGameRecord {
    pub id: String,
    pub canonical_title: String,
    pub normalized_title: String,
    pub release_date: Option<String>,
    pub developer_id: Option<String>,
    pub publisher_id: Option<String>,
    pub franchise_id: Option<String>,
    pub genres: Vec<String>,
    pub platforms: Vec<String>,
    pub min_reqs_json: Option<String>,
    pub rec_reqs_json: Option<String>,
    pub linux_compat: String,
    pub cover_url: Option<String>,
    pub hero_url: Option<String>,
    pub description: String,
    pub metadata_source: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDnaRelationRecord {
    pub id: i64,
    pub from_game_id: String,
    pub to_id: String,
    pub relation_type: String,
    pub confidence: String,
    pub source: String,
    pub is_manual_override: bool,
    pub override_note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimEvidenceHistoryRecord {
    pub id: i64,
    pub offer_id: String,
    pub store_id: String,
    pub account_id: Option<String>,
    pub source_provider: String,
    pub validated_at: DateTime<Utc>,
    pub verified_price_minor: Option<u64>,
    pub currency: Option<String>,
    pub price_status: String,
    pub user_decision: String,
    pub claim_mode: String,
    pub action_result: String,
    pub ownership_confirmed: bool,
    pub error_reason: Option<String>,
    pub next_check_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleRecord {
    pub id: String,
    pub title: String,
    pub store_id: String,
    pub bundle_price_minor: Option<u64>,
    pub currency: Option<String>,
    pub source: String,
    pub url: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleItemRecord {
    pub id: i64,
    pub bundle_id: String,
    pub canonical_game_id: Option<String>,
    pub title: String,
    pub item_kind: String,
    pub individual_price_minor: Option<u64>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceObservationRecord {
    pub id: i64,
    pub product_id: String,
    pub store_id: String,
    pub observed_at: DateTime<Utc>,
    pub current_price_minor: Option<u64>,
    pub base_price_minor: Option<u64>,
    pub currency: Option<String>,
    pub discount_pct: Option<u8>,
    pub offer_kind: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogEntryRecord {
    pub canonical_game_id: String,
    pub profile_id: String,
    pub play_status: String,
    pub priority: i32,
    pub personal_rating: Option<i32>,
    pub estimated_remaining_mins: Option<i32>,
    pub preferred_session_mins: Option<i32>,
    pub progress_pct: i32,
    pub tags: Vec<String>,
    pub notes: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionRecord {
    pub id: String,
    pub profile_id: String,
    pub name: String,
    pub description: String,
    pub is_smart_filter: bool,
    pub filter_json: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFilterRecord {
    pub id: String,
    pub profile_id: String,
    pub name: String,
    pub filter_json: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameJournalEntryRecord {
    pub id: String,
    pub canonical_game_id: String,
    pub profile_id: String,
    pub entry_type: String,
    pub title: String,
    pub notes_md: String,
    pub started_on: Option<String>,
    pub completed_on: Option<String>,
    pub rating: Option<i32>,
    pub screenshot_path: Option<String>,
    pub highlights: Vec<String>,
    pub favorite_characters: Vec<String>,
    pub goals: Vec<String>,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// Year in Gaming summary derived strictly from persisted journal entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearInGamingSummary {
    pub profile_id: String,
    pub year: i32,
    pub journal_entry_count: usize,
    pub distinct_games_count: usize,
    pub completed_count: usize,
    pub rated_count: usize,
    /// Average personal rating in tenths (for example `85` = 8.5/10), `None` when no entries are rated.
    pub average_rating_tenths: Option<i32>,
    pub highlights_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealAgentPreferencesRecord {
    pub profile_id: String,
    pub favorite_genres: Vec<String>,
    pub preferred_stores: Vec<String>,
    pub hidden_publishers: Vec<String>,
    pub max_budget_minor: Option<u64>,
    pub budget_currency: Option<String>,
    pub permanent_free_only: bool,
    pub allowed_license_types: Vec<String>,
    pub weights_json: String,
    pub feedback_history_json: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationCenterRecord {
    pub id: i64,
    pub category: String,
    pub priority: i32,
    pub title: String,
    pub body: String,
    pub offer_id: Option<String>,
    pub is_read: bool,
    pub is_starred: bool,
    pub is_archived: bool,
    pub muted_rule: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReversibleActionRecord {
    pub id: String,
    pub action_kind: String,
    pub payload_before_json: String,
    pub payload_after_json: String,
    pub created_at: DateTime<Utc>,
    pub undone_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaCacheIndexRecord {
    pub cache_key: String,
    pub source_url: String,
    pub local_rel_path: String,
    pub mime_type: String,
    pub byte_size: u64,
    pub width: u32,
    pub height: u32,
    pub sha256: String,
    pub last_accessed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DbIntegrityReport {
    pub ok: bool,
    pub integrity_messages: Vec<String>,
    pub foreign_key_violations: usize,
    pub foreign_key_details: Vec<String>,
    pub schema_version: i64,
}

fn parse_string_vec(raw: &str) -> Vec<String> {
    serde_json::from_str(raw).unwrap_or_default()
}

fn opt_u64_to_i64(val: Option<u64>) -> Option<i64> {
    val.and_then(|v| i64::try_from(v).ok())
}

fn opt_i64_to_u64(val: Option<i64>) -> Option<u64> {
    val.and_then(|v| u64::try_from(v).ok())
}

fn row_to_canonical_game(row: &rusqlite::Row<'_>) -> rusqlite::Result<CanonicalGameRecord> {
    let genres_s: String = row.get(7)?;
    let platforms_s: String = row.get(8)?;
    let updated_s: String = row.get(16)?;
    Ok(CanonicalGameRecord {
        id: row.get(0)?,
        canonical_title: row.get(1)?,
        normalized_title: row.get(2)?,
        release_date: row.get(3)?,
        developer_id: row.get(4)?,
        publisher_id: row.get(5)?,
        franchise_id: row.get(6)?,
        genres: parse_string_vec(&genres_s),
        platforms: parse_string_vec(&platforms_s),
        min_reqs_json: row.get(9)?,
        rec_reqs_json: row.get(10)?,
        linux_compat: row.get(11)?,
        cover_url: row.get(12)?,
        hero_url: row.get(13)?,
        description: row.get(14)?,
        metadata_source: row.get(15)?,
        updated_at: parse_dt(&updated_s).unwrap_or_else(Utc::now),
    })
}

fn row_to_hardware_profile(row: &rusqlite::Row<'_>) -> rusqlite::Result<HardwareProfile> {
    let os_str: String = row.get(3)?;
    let apis_s: String = row.get(11)?;
    Ok(HardwareProfile {
        id: HardwareProfileId::new(row.get::<_, String>(0)?),
        name: row.get(1)?,
        is_detected_host: row.get::<_, i64>(2)? != 0,
        os: OperatingSystemKind::from_env_os(&os_str),
        arch: row.get(4)?,
        cpu_model: row.get(5)?,
        cpu_cores: u32::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
        gpu_model: row.get(7)?,
        dedicated_vram_mb: u32::try_from(row.get::<_, i64>(8)?).unwrap_or(0),
        shared_memory_mb: u32::try_from(row.get::<_, i64>(9)?).unwrap_or(0),
        ram_mb: u32::try_from(row.get::<_, i64>(10)?).unwrap_or(0),
        graphics_apis: parse_string_vec(&apis_s),
        free_storage_gb: u32::try_from(row.get::<_, i64>(12)?).unwrap_or(0),
    })
}

fn row_to_backlog_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<BacklogEntryRecord> {
    let tags_s: String = row.get(8)?;
    let updated_s: String = row.get(10)?;
    Ok(BacklogEntryRecord {
        canonical_game_id: row.get(0)?,
        profile_id: row.get(1)?,
        play_status: row.get(2)?,
        priority: row.get(3)?,
        personal_rating: row.get(4)?,
        estimated_remaining_mins: row.get(5)?,
        preferred_session_mins: row.get(6)?,
        progress_pct: row.get(7)?,
        tags: parse_string_vec(&tags_s),
        notes: row.get(9)?,
        updated_at: parse_dt(&updated_s).unwrap_or_else(Utc::now),
    })
}

fn row_to_journal_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<GameJournalEntryRecord> {
    let highlights_s: String = row.get(10)?;
    let chars_s: String = row.get(11)?;
    let goals_s: String = row.get(12)?;
    let tags_s: String = row.get(13)?;
    let created_s: String = row.get(14)?;
    Ok(GameJournalEntryRecord {
        id: row.get(0)?,
        canonical_game_id: row.get(1)?,
        profile_id: row.get(2)?,
        entry_type: row.get(3)?,
        title: row.get(4)?,
        notes_md: row.get(5)?,
        started_on: row.get(6)?,
        completed_on: row.get(7)?,
        rating: row.get(8)?,
        screenshot_path: row.get(9)?,
        highlights: parse_string_vec(&highlights_s),
        favorite_characters: parse_string_vec(&chars_s),
        goals: parse_string_vec(&goals_s),
        tags: parse_string_vec(&tags_s),
        created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
    })
}

impl VaultStore {
    pub fn check_integrity_report(&self) -> Result<DbIntegrityReport, StorageError> {
        let conn = self.lock_conn()?;
        let mut integrity_stmt = conn.prepare("PRAGMA integrity_check;")?;
        let integrity_messages: Vec<String> = integrity_stmt
            .query_map([], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut fk_stmt = conn.prepare("PRAGMA foreign_key_check;")?;
        let foreign_key_details: Vec<String> = fk_stmt
            .query_map([], |r| {
                let table: String = r.get(0)?;
                let rowid: i64 = r.get(1)?;
                let parent: String = r.get(2)?;
                Ok(format!("{table} row {rowid} references missing {parent}"))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let schema_version: i64 = conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )?;

        let integrity_ok = integrity_messages.len() == 1
            && integrity_messages
                .first()
                .is_some_and(|m| m.eq_ignore_ascii_case("ok"));
        let foreign_key_violations = foreign_key_details.len();

        Ok(DbIntegrityReport {
            ok: integrity_ok && foreign_key_violations == 0,
            integrity_messages,
            foreign_key_violations,
            foreign_key_details,
            schema_version,
        })
    }

    pub fn upsert_canonical_game(&self, game: &CanonicalGameRecord) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let genres_json = serde_json::to_string(&game.genres)?;
        let platforms_json = serde_json::to_string(&game.platforms)?;
        conn.execute(
            "INSERT INTO canonical_games (
                id, canonical_title, normalized_title, release_date, developer_id, publisher_id,
                franchise_id, genres_json, platforms_json, min_reqs_json, rec_reqs_json,
                linux_compat, cover_url, hero_url, description, metadata_source, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
             ON CONFLICT(id) DO UPDATE SET
                canonical_title = excluded.canonical_title,
                normalized_title = excluded.normalized_title,
                release_date = excluded.release_date,
                developer_id = excluded.developer_id,
                publisher_id = excluded.publisher_id,
                franchise_id = excluded.franchise_id,
                genres_json = excluded.genres_json,
                platforms_json = excluded.platforms_json,
                min_reqs_json = excluded.min_reqs_json,
                rec_reqs_json = excluded.rec_reqs_json,
                linux_compat = excluded.linux_compat,
                cover_url = excluded.cover_url,
                hero_url = excluded.hero_url,
                description = excluded.description,
                metadata_source = excluded.metadata_source,
                updated_at = excluded.updated_at",
            params![
                game.id,
                game.canonical_title,
                game.normalized_title,
                game.release_date,
                game.developer_id,
                game.publisher_id,
                game.franchise_id,
                genres_json,
                platforms_json,
                game.min_reqs_json,
                game.rec_reqs_json,
                game.linux_compat,
                game.cover_url,
                game.hero_url,
                game.description,
                game.metadata_source,
                game.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_canonical_game(
        &self,
        id: &str,
    ) -> Result<Option<CanonicalGameRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT id, canonical_title, normalized_title, release_date, developer_id,
                        publisher_id, franchise_id, genres_json, platforms_json, min_reqs_json,
                        rec_reqs_json, linux_compat, cover_url, hero_url, description,
                        metadata_source, updated_at
                 FROM canonical_games WHERE id = ?1",
                params![id],
                row_to_canonical_game,
            )
            .optional()?;
        Ok(row)
    }

    pub fn list_canonical_games(&self) -> Result<Vec<CanonicalGameRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, canonical_title, normalized_title, release_date, developer_id,
                    publisher_id, franchise_id, genres_json, platforms_json, min_reqs_json,
                    rec_reqs_json, linux_compat, cover_url, hero_url, description,
                    metadata_source, updated_at
             FROM canonical_games ORDER BY canonical_title ASC",
        )?;
        let rows = stmt.query_map([], row_to_canonical_game)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn insert_gamedna_relation(
        &self,
        rel: &GameDnaRelationRecord,
    ) -> Result<i64, StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO gamedna_relations (
                from_game_id, to_id, relation_type, confidence, source,
                is_manual_override, override_note, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                rel.from_game_id,
                rel.to_id,
                rel.relation_type,
                rel.confidence,
                rel.source,
                i64::from(rel.is_manual_override),
                rel.override_note,
                rel.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_gamedna_relation_override(
        &self,
        id: i64,
        confidence: &str,
        is_manual_override: bool,
        override_note: Option<&str>,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let changed = conn.execute(
            "UPDATE gamedna_relations
             SET confidence = ?2, is_manual_override = ?3, override_note = ?4, updated_at = ?5
             WHERE id = ?1",
            params![
                id,
                confidence,
                i64::from(is_manual_override),
                override_note,
                Utc::now().to_rfc3339(),
            ],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(format!("gamedna_relation {id}")));
        }
        Ok(())
    }

    pub fn list_gamedna_relations(
        &self,
        from_game_id: &str,
    ) -> Result<Vec<GameDnaRelationRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, from_game_id, to_id, relation_type, confidence, source,
                    is_manual_override, override_note, updated_at
             FROM gamedna_relations WHERE from_game_id = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![from_game_id], |row| {
            let updated_s: String = row.get(8)?;
            Ok(GameDnaRelationRecord {
                id: row.get(0)?,
                from_game_id: row.get(1)?,
                to_id: row.get(2)?,
                relation_type: row.get(3)?,
                confidence: row.get(4)?,
                source: row.get(5)?,
                is_manual_override: row.get::<_, i64>(6)? != 0,
                override_note: row.get(7)?,
                updated_at: parse_dt(&updated_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn insert_claim_evidence(
        &self,
        rec: &ClaimEvidenceHistoryRecord,
    ) -> Result<i64, StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO claim_evidence_history (
                offer_id, store_id, account_id, source_provider, validated_at,
                verified_price_minor, currency, price_status, user_decision, claim_mode,
                action_result, ownership_confirmed, error_reason, next_check_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                rec.offer_id,
                rec.store_id,
                rec.account_id,
                rec.source_provider,
                rec.validated_at.to_rfc3339(),
                opt_u64_to_i64(rec.verified_price_minor),
                rec.currency,
                rec.price_status,
                rec.user_decision,
                rec.claim_mode,
                rec.action_result,
                i64::from(rec.ownership_confirmed),
                rec.error_reason,
                rec.next_check_at.map(|d| d.to_rfc3339()),
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_claim_evidence(
        &self,
        offer_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<ClaimEvidenceHistoryRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let lim = i64::try_from(limit.max(1)).unwrap_or(50);
        let mut stmt = conn.prepare(
            "SELECT id, offer_id, store_id, account_id, source_provider, validated_at,
                    verified_price_minor, currency, price_status, user_decision, claim_mode,
                    action_result, ownership_confirmed, error_reason, next_check_at
             FROM claim_evidence_history
             WHERE (?1 IS NULL OR offer_id = ?1)
             ORDER BY id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![offer_id, lim], |row| {
            let val_s: String = row.get(5)?;
            let next_s: Option<String> = row.get(14)?;
            Ok(ClaimEvidenceHistoryRecord {
                id: row.get(0)?,
                offer_id: row.get(1)?,
                store_id: row.get(2)?,
                account_id: row.get(3)?,
                source_provider: row.get(4)?,
                validated_at: parse_dt(&val_s).unwrap_or_else(Utc::now),
                verified_price_minor: opt_i64_to_u64(row.get(6)?),
                currency: row.get(7)?,
                price_status: row.get(8)?,
                user_decision: row.get(9)?,
                claim_mode: row.get(10)?,
                action_result: row.get(11)?,
                ownership_confirmed: row.get::<_, i64>(12)? != 0,
                error_reason: row.get(13)?,
                next_check_at: next_s.and_then(|s| parse_dt(&s)),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn upsert_bundle(&self, bundle: &BundleRecord) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO bundles (
                id, title, store_id, bundle_price_minor, currency, source, url, expires_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                store_id = excluded.store_id,
                bundle_price_minor = excluded.bundle_price_minor,
                currency = excluded.currency,
                source = excluded.source,
                url = excluded.url,
                expires_at = excluded.expires_at,
                updated_at = excluded.updated_at",
            params![
                bundle.id,
                bundle.title,
                bundle.store_id,
                opt_u64_to_i64(bundle.bundle_price_minor),
                bundle.currency,
                bundle.source,
                bundle.url,
                bundle.expires_at.map(|d| d.to_rfc3339()),
                bundle.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_bundles(&self) -> Result<Vec<BundleRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, store_id, bundle_price_minor, currency, source, url, expires_at, updated_at
             FROM bundles ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let exp_s: Option<String> = row.get(7)?;
            let upd_s: String = row.get(8)?;
            Ok(BundleRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                store_id: row.get(2)?,
                bundle_price_minor: opt_i64_to_u64(row.get(3)?),
                currency: row.get(4)?,
                source: row.get(5)?,
                url: row.get(6)?,
                expires_at: exp_s.and_then(|s| parse_dt(&s)),
                updated_at: parse_dt(&upd_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn replace_bundle_items(
        &self,
        bundle_id: &str,
        items: &[BundleItemRecord],
    ) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        tx.execute(
            "DELETE FROM bundle_items WHERE bundle_id = ?1",
            params![bundle_id],
        )?;
        for item in items {
            tx.execute(
                "INSERT INTO bundle_items (
                    bundle_id, canonical_game_id, title, item_kind, individual_price_minor, currency
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    bundle_id,
                    item.canonical_game_id,
                    item.title,
                    item.item_kind,
                    opt_u64_to_i64(item.individual_price_minor),
                    item.currency,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_bundle_items(
        &self,
        bundle_id: &str,
    ) -> Result<Vec<BundleItemRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, bundle_id, canonical_game_id, title, item_kind, individual_price_minor, currency
             FROM bundle_items WHERE bundle_id = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![bundle_id], |row| {
            Ok(BundleItemRecord {
                id: row.get(0)?,
                bundle_id: row.get(1)?,
                canonical_game_id: row.get(2)?,
                title: row.get(3)?,
                item_kind: row.get(4)?,
                individual_price_minor: opt_i64_to_u64(row.get(5)?),
                currency: row.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn insert_price_observation(
        &self,
        obs: &PriceObservationRecord,
    ) -> Result<i64, StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO price_observations (
                product_id, store_id, observed_at, current_price_minor, base_price_minor,
                currency, discount_pct, offer_kind, source
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                obs.product_id,
                obs.store_id,
                obs.observed_at.to_rfc3339(),
                opt_u64_to_i64(obs.current_price_minor),
                opt_u64_to_i64(obs.base_price_minor),
                obs.currency,
                obs.discount_pct.map(i64::from),
                obs.offer_kind,
                obs.source,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_price_observations(
        &self,
        product_id: &str,
        limit: usize,
    ) -> Result<Vec<PriceObservationRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let lim = i64::try_from(limit.max(1)).unwrap_or(100);
        let mut stmt = conn.prepare(
            "SELECT id, product_id, store_id, observed_at, current_price_minor, base_price_minor,
                    currency, discount_pct, offer_kind, source
             FROM price_observations WHERE product_id = ?1 ORDER BY observed_at DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![product_id, lim], |row| {
            let obs_s: String = row.get(3)?;
            let pct_opt: Option<i64> = row.get(7)?;
            Ok(PriceObservationRecord {
                id: row.get(0)?,
                product_id: row.get(1)?,
                store_id: row.get(2)?,
                observed_at: parse_dt(&obs_s).unwrap_or_else(Utc::now),
                current_price_minor: opt_i64_to_u64(row.get(4)?),
                base_price_minor: opt_i64_to_u64(row.get(5)?),
                currency: row.get(6)?,
                discount_pct: pct_opt.and_then(|v| u8::try_from(v).ok()),
                offer_kind: row.get(8)?,
                source: row.get(9)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn upsert_hardware_profile(
        &self,
        profile_id: Option<&str>,
        hw: &HardwareProfile,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let apis_json = serde_json::to_string(&hw.graphics_apis)?;
        conn.execute(
            "INSERT INTO hardware_profiles (
                id, profile_id, name, is_detected_host, os, arch, cpu_model, cpu_cores,
                gpu_model, dedicated_vram_mb, shared_memory_mb, ram_mb, graphics_apis_json,
                free_storage_gb, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
             ON CONFLICT(id) DO UPDATE SET
                profile_id = excluded.profile_id,
                name = excluded.name,
                is_detected_host = excluded.is_detected_host,
                os = excluded.os,
                arch = excluded.arch,
                cpu_model = excluded.cpu_model,
                cpu_cores = excluded.cpu_cores,
                gpu_model = excluded.gpu_model,
                dedicated_vram_mb = excluded.dedicated_vram_mb,
                shared_memory_mb = excluded.shared_memory_mb,
                ram_mb = excluded.ram_mb,
                graphics_apis_json = excluded.graphics_apis_json,
                free_storage_gb = excluded.free_storage_gb,
                updated_at = excluded.updated_at",
            params![
                hw.id.as_str(),
                profile_id,
                hw.name,
                i64::from(hw.is_detected_host),
                hw.os.as_str(),
                hw.arch,
                hw.cpu_model,
                i64::from(hw.cpu_cores),
                hw.gpu_model,
                i64::from(hw.dedicated_vram_mb),
                i64::from(hw.shared_memory_mb),
                i64::from(hw.ram_mb),
                apis_json,
                i64::from(hw.free_storage_gb),
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_hardware_profile(&self, id: &str) -> Result<Option<HardwareProfile>, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT id, name, is_detected_host, os, arch, cpu_model, cpu_cores, gpu_model,
                        dedicated_vram_mb, shared_memory_mb, ram_mb, graphics_apis_json, free_storage_gb
                 FROM hardware_profiles WHERE id = ?1",
                params![id],
                row_to_hardware_profile,
            )
            .optional()?;
        Ok(row)
    }

    pub fn list_hardware_profiles(
        &self,
        profile_id: Option<&str>,
    ) -> Result<Vec<HardwareProfile>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, is_detected_host, os, arch, cpu_model, cpu_cores, gpu_model,
                    dedicated_vram_mb, shared_memory_mb, ram_mb, graphics_apis_json, free_storage_gb
             FROM hardware_profiles
             WHERE (?1 IS NULL OR profile_id = ?1)
             ORDER BY is_detected_host DESC, name ASC",
        )?;
        let rows = stmt.query_map(params![profile_id], row_to_hardware_profile)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_hardware_profile(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM hardware_profiles WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn upsert_backlog_entry(&self, entry: &BacklogEntryRecord) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let tags_json = serde_json::to_string(&entry.tags)?;
        conn.execute(
            "INSERT INTO backlog_entries (
                canonical_game_id, profile_id, play_status, priority, personal_rating,
                estimated_remaining_mins, preferred_session_mins, progress_pct,
                tags_json, notes, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(canonical_game_id, profile_id) DO UPDATE SET
                play_status = excluded.play_status,
                priority = excluded.priority,
                personal_rating = excluded.personal_rating,
                estimated_remaining_mins = excluded.estimated_remaining_mins,
                preferred_session_mins = excluded.preferred_session_mins,
                progress_pct = excluded.progress_pct,
                tags_json = excluded.tags_json,
                notes = excluded.notes,
                updated_at = excluded.updated_at",
            params![
                entry.canonical_game_id,
                entry.profile_id,
                entry.play_status,
                entry.priority,
                entry.personal_rating,
                entry.estimated_remaining_mins,
                entry.preferred_session_mins,
                entry.progress_pct,
                tags_json,
                entry.notes,
                entry.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_backlog_entry(
        &self,
        canonical_game_id: &str,
        profile_id: &str,
    ) -> Result<Option<BacklogEntryRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT canonical_game_id, profile_id, play_status, priority, personal_rating,
                        estimated_remaining_mins, preferred_session_mins, progress_pct,
                        tags_json, notes, updated_at
                 FROM backlog_entries WHERE canonical_game_id = ?1 AND profile_id = ?2",
                params![canonical_game_id, profile_id],
                row_to_backlog_entry,
            )
            .optional()?;
        Ok(row)
    }

    pub fn list_backlog_entries(
        &self,
        profile_id: &str,
        play_status: Option<&str>,
    ) -> Result<Vec<BacklogEntryRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT canonical_game_id, profile_id, play_status, priority, personal_rating,
                    estimated_remaining_mins, preferred_session_mins, progress_pct,
                    tags_json, notes, updated_at
             FROM backlog_entries
             WHERE profile_id = ?1 AND (?2 IS NULL OR play_status = ?2)
             ORDER BY priority DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id, play_status], row_to_backlog_entry)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_backlog_entry(
        &self,
        canonical_game_id: &str,
        profile_id: &str,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM backlog_entries WHERE canonical_game_id = ?1 AND profile_id = ?2",
            params![canonical_game_id, profile_id],
        )?;
        Ok(())
    }

    pub fn upsert_collection(&self, col: &CollectionRecord) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO collections (
                id, profile_id, name, description, is_smart_filter, filter_json, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                is_smart_filter = excluded.is_smart_filter,
                filter_json = excluded.filter_json",
            params![
                col.id,
                col.profile_id,
                col.name,
                col.description,
                i64::from(col.is_smart_filter),
                col.filter_json,
                col.created_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_collections(
        &self,
        profile_id: &str,
    ) -> Result<Vec<CollectionRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, profile_id, name, description, is_smart_filter, filter_json, created_at
             FROM collections WHERE profile_id = ?1 ORDER BY name ASC",
        )?;
        let rows = stmt.query_map(params![profile_id], |row| {
            let created_s: String = row.get(6)?;
            Ok(CollectionRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3)?,
                is_smart_filter: row.get::<_, i64>(4)? != 0,
                filter_json: row.get(5)?,
                created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn add_collection_item(
        &self,
        collection_id: &str,
        canonical_game_id: &str,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT OR IGNORE INTO collection_items (collection_id, canonical_game_id, added_at)
             VALUES (?1, ?2, ?3)",
            params![collection_id, canonical_game_id, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn remove_collection_item(
        &self,
        collection_id: &str,
        canonical_game_id: &str,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM collection_items WHERE collection_id = ?1 AND canonical_game_id = ?2",
            params![collection_id, canonical_game_id],
        )?;
        Ok(())
    }

    pub fn list_collection_items(&self, collection_id: &str) -> Result<Vec<String>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT canonical_game_id FROM collection_items
             WHERE collection_id = ?1 ORDER BY added_at ASC",
        )?;
        let rows = stmt.query_map(params![collection_id], |row| row.get(0))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn upsert_saved_filter(&self, filter: &SavedFilterRecord) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO saved_filters (id, profile_id, name, filter_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                filter_json = excluded.filter_json",
            params![
                filter.id,
                filter.profile_id,
                filter.name,
                filter.filter_json,
                filter.created_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_saved_filters(
        &self,
        profile_id: &str,
    ) -> Result<Vec<SavedFilterRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, profile_id, name, filter_json, created_at
             FROM saved_filters WHERE profile_id = ?1 ORDER BY name ASC",
        )?;
        let rows = stmt.query_map(params![profile_id], |row| {
            let created_s: String = row.get(4)?;
            Ok(SavedFilterRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                name: row.get(2)?,
                filter_json: row.get(3)?,
                created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_saved_filter(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM saved_filters WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn insert_journal_entry(&self, entry: &GameJournalEntryRecord) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO game_journal_entries (
                id, canonical_game_id, profile_id, entry_type, title, notes_md, started_on,
                completed_on, rating, screenshot_path, highlights_json, favorite_characters_json,
                goals_json, tags_json, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
             ON CONFLICT(id) DO UPDATE SET
                entry_type = excluded.entry_type,
                title = excluded.title,
                notes_md = excluded.notes_md,
                started_on = excluded.started_on,
                completed_on = excluded.completed_on,
                rating = excluded.rating,
                screenshot_path = excluded.screenshot_path,
                highlights_json = excluded.highlights_json,
                favorite_characters_json = excluded.favorite_characters_json,
                goals_json = excluded.goals_json,
                tags_json = excluded.tags_json",
            params![
                entry.id,
                entry.canonical_game_id,
                entry.profile_id,
                entry.entry_type,
                entry.title,
                entry.notes_md,
                entry.started_on,
                entry.completed_on,
                entry.rating,
                entry.screenshot_path,
                serde_json::to_string(&entry.highlights)?,
                serde_json::to_string(&entry.favorite_characters)?,
                serde_json::to_string(&entry.goals)?,
                serde_json::to_string(&entry.tags)?,
                entry.created_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_journal_entries(
        &self,
        profile_id: &str,
        canonical_game_id: Option<&str>,
    ) -> Result<Vec<GameJournalEntryRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, canonical_game_id, profile_id, entry_type, title, notes_md, started_on,
                    completed_on, rating, screenshot_path, highlights_json,
                    favorite_characters_json, goals_json, tags_json, created_at
             FROM game_journal_entries
             WHERE profile_id = ?1 AND (?2 IS NULL OR canonical_game_id = ?2)
             ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id, canonical_game_id], row_to_journal_entry)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_journal_entry(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM game_journal_entries WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    pub fn compute_year_in_gaming_summary(
        &self,
        profile_id: &str,
        year: i32,
    ) -> Result<YearInGamingSummary, StorageError> {
        let year_prefix = format!("{year:04}-");
        let entries = self.list_journal_entries(profile_id, None)?;
        let matching: Vec<&GameJournalEntryRecord> = entries
            .iter()
            .filter(|e| {
                e.created_at.year() == year
                    || e.completed_on
                        .as_deref()
                        .is_some_and(|d| d.starts_with(&year_prefix))
            })
            .collect();

        let distinct_games: BTreeSet<&str> = matching
            .iter()
            .map(|e| e.canonical_game_id.as_str())
            .collect();
        let completed_count = matching
            .iter()
            .filter(|e| {
                e.completed_on
                    .as_deref()
                    .is_some_and(|d| d.starts_with(&year_prefix))
            })
            .count();
        let ratings: Vec<i32> = matching.iter().filter_map(|e| e.rating).collect();
        let average_rating_tenths = if ratings.is_empty() {
            None
        } else {
            let sum: i64 = ratings.iter().map(|r| i64::from(*r)).sum();
            let avg_tenths = (sum * 10) / (ratings.len() as i64);
            i32::try_from(avg_tenths).ok()
        };
        let highlights_count: usize = matching.iter().map(|e| e.highlights.len()).sum();

        Ok(YearInGamingSummary {
            profile_id: profile_id.to_string(),
            year,
            journal_entry_count: matching.len(),
            distinct_games_count: distinct_games.len(),
            completed_count,
            rated_count: ratings.len(),
            average_rating_tenths,
            highlights_count,
        })
    }

    pub fn upsert_deal_agent_preferences(
        &self,
        prefs: &DealAgentPreferencesRecord,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO deal_agent_preferences (
                profile_id, favorite_genres_json, preferred_stores_json, hidden_publishers_json,
                max_budget_minor, budget_currency, permanent_free_only, allowed_license_types_json,
                weights_json, feedback_history_json, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(profile_id) DO UPDATE SET
                favorite_genres_json = excluded.favorite_genres_json,
                preferred_stores_json = excluded.preferred_stores_json,
                hidden_publishers_json = excluded.hidden_publishers_json,
                max_budget_minor = excluded.max_budget_minor,
                budget_currency = excluded.budget_currency,
                permanent_free_only = excluded.permanent_free_only,
                allowed_license_types_json = excluded.allowed_license_types_json,
                weights_json = excluded.weights_json,
                feedback_history_json = excluded.feedback_history_json,
                updated_at = excluded.updated_at",
            params![
                prefs.profile_id,
                serde_json::to_string(&prefs.favorite_genres)?,
                serde_json::to_string(&prefs.preferred_stores)?,
                serde_json::to_string(&prefs.hidden_publishers)?,
                opt_u64_to_i64(prefs.max_budget_minor),
                prefs.budget_currency,
                i64::from(prefs.permanent_free_only),
                serde_json::to_string(&prefs.allowed_license_types)?,
                prefs.weights_json,
                prefs.feedback_history_json,
                prefs.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_deal_agent_preferences(
        &self,
        profile_id: &str,
    ) -> Result<Option<DealAgentPreferencesRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT profile_id, favorite_genres_json, preferred_stores_json,
                        hidden_publishers_json, max_budget_minor, budget_currency,
                        permanent_free_only, allowed_license_types_json, weights_json,
                        feedback_history_json, updated_at
                 FROM deal_agent_preferences WHERE profile_id = ?1",
                params![profile_id],
                |row| {
                    let fav_s: String = row.get(1)?;
                    let stores_s: String = row.get(2)?;
                    let pub_s: String = row.get(3)?;
                    let lic_s: String = row.get(7)?;
                    let upd_s: String = row.get(10)?;
                    Ok(DealAgentPreferencesRecord {
                        profile_id: row.get(0)?,
                        favorite_genres: parse_string_vec(&fav_s),
                        preferred_stores: parse_string_vec(&stores_s),
                        hidden_publishers: parse_string_vec(&pub_s),
                        max_budget_minor: opt_i64_to_u64(row.get(4)?),
                        budget_currency: row.get(5)?,
                        permanent_free_only: row.get::<_, i64>(6)? != 0,
                        allowed_license_types: parse_string_vec(&lic_s),
                        weights_json: row.get(8)?,
                        feedback_history_json: row.get(9)?,
                        updated_at: parse_dt(&upd_s).unwrap_or_else(Utc::now),
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn insert_notification(
        &self,
        notif: &NotificationCenterRecord,
    ) -> Result<i64, StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO notification_center (
                category, priority, title, body, offer_id,
                is_read, is_starred, is_archived, muted_rule, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                notif.category,
                notif.priority,
                notif.title,
                notif.body,
                notif.offer_id,
                i64::from(notif.is_read),
                i64::from(notif.is_starred),
                i64::from(notif.is_archived),
                notif.muted_rule,
                notif.created_at.to_rfc3339(),
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_notifications(
        &self,
        include_archived: bool,
        limit: usize,
    ) -> Result<Vec<NotificationCenterRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let lim = i64::try_from(limit.max(1)).unwrap_or(50);
        let mut stmt = conn.prepare(
            "SELECT id, category, priority, title, body, offer_id,
                    is_read, is_starred, is_archived, muted_rule, created_at
             FROM notification_center
             WHERE (?1 = 1 OR is_archived = 0)
             ORDER BY priority DESC, id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![i64::from(include_archived), lim], |row| {
            let created_s: String = row.get(10)?;
            Ok(NotificationCenterRecord {
                id: row.get(0)?,
                category: row.get(1)?,
                priority: row.get(2)?,
                title: row.get(3)?,
                body: row.get(4)?,
                offer_id: row.get(5)?,
                is_read: row.get::<_, i64>(6)? != 0,
                is_starred: row.get::<_, i64>(7)? != 0,
                is_archived: row.get::<_, i64>(8)? != 0,
                muted_rule: row.get(9)?,
                created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn mark_notification_read(&self, id: i64, is_read: bool) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notification_center SET is_read = ?2 WHERE id = ?1",
            params![id, i64::from(is_read)],
        )?;
        Ok(())
    }

    pub fn set_notification_starred(&self, id: i64, is_starred: bool) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notification_center SET is_starred = ?2 WHERE id = ?1",
            params![id, i64::from(is_starred)],
        )?;
        Ok(())
    }

    pub fn archive_notification(&self, id: i64) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notification_center SET is_archived = 1 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    pub fn record_reversible_action(
        &self,
        action: &ReversibleActionRecord,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO reversible_actions (
                id, action_kind, payload_before_json, payload_after_json, created_at, undone_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                action.id,
                action.action_kind,
                action.payload_before_json,
                action.payload_after_json,
                action.created_at.to_rfc3339(),
                action.undone_at.map(|d| d.to_rfc3339()),
            ],
        )?;
        Ok(())
    }

    pub fn latest_pending_reversible_action(
        &self,
    ) -> Result<Option<ReversibleActionRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT id, action_kind, payload_before_json, payload_after_json, created_at, undone_at
                 FROM reversible_actions
                 WHERE undone_at IS NULL
                 ORDER BY created_at DESC, rowid DESC LIMIT 1",
                [],
                |row| {
                    let created_s: String = row.get(4)?;
                    let undone_s: Option<String> = row.get(5)?;
                    Ok(ReversibleActionRecord {
                        id: row.get(0)?,
                        action_kind: row.get(1)?,
                        payload_before_json: row.get(2)?,
                        payload_after_json: row.get(3)?,
                        created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
                        undone_at: undone_s.and_then(|s| parse_dt(&s)),
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn list_reversible_actions(
        &self,
        limit: usize,
    ) -> Result<Vec<ReversibleActionRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let lim = i64::try_from(limit.max(1)).unwrap_or(50);
        let mut stmt = conn.prepare(
            "SELECT id, action_kind, payload_before_json, payload_after_json, created_at, undone_at
             FROM reversible_actions ORDER BY created_at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![lim], |row| {
            let created_s: String = row.get(4)?;
            let undone_s: Option<String> = row.get(5)?;
            Ok(ReversibleActionRecord {
                id: row.get(0)?,
                action_kind: row.get(1)?,
                payload_before_json: row.get(2)?,
                payload_after_json: row.get(3)?,
                created_at: parse_dt(&created_s).unwrap_or_else(Utc::now),
                undone_at: undone_s.and_then(|s| parse_dt(&s)),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn mark_action_undone(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let changed = conn.execute(
            "UPDATE reversible_actions SET undone_at = ?2 WHERE id = ?1 AND undone_at IS NULL",
            params![id, Utc::now().to_rfc3339()],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(format!("pending action {id}")));
        }
        Ok(())
    }

    pub fn upsert_media_cache_entry(
        &self,
        entry: &MediaCacheIndexRecord,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO media_cache_index (
                cache_key, source_url, local_rel_path, mime_type, byte_size,
                width, height, sha256, last_accessed_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(cache_key) DO UPDATE SET
                source_url = excluded.source_url,
                local_rel_path = excluded.local_rel_path,
                mime_type = excluded.mime_type,
                byte_size = excluded.byte_size,
                width = excluded.width,
                height = excluded.height,
                sha256 = excluded.sha256,
                last_accessed_at = excluded.last_accessed_at",
            params![
                entry.cache_key,
                entry.source_url,
                entry.local_rel_path,
                entry.mime_type,
                i64::try_from(entry.byte_size).unwrap_or(i64::MAX),
                i64::from(entry.width),
                i64::from(entry.height),
                entry.sha256,
                entry.last_accessed_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_media_cache_entry(
        &self,
        cache_key: &str,
    ) -> Result<Option<MediaCacheIndexRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let row = conn
            .query_row(
                "SELECT cache_key, source_url, local_rel_path, mime_type, byte_size,
                        width, height, sha256, last_accessed_at
                 FROM media_cache_index WHERE cache_key = ?1",
                params![cache_key],
                |row| {
                    let accessed_s: String = row.get(8)?;
                    Ok(MediaCacheIndexRecord {
                        cache_key: row.get(0)?,
                        source_url: row.get(1)?,
                        local_rel_path: row.get(2)?,
                        mime_type: row.get(3)?,
                        byte_size: u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
                        width: u32::try_from(row.get::<_, i64>(5)?).unwrap_or(0),
                        height: u32::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
                        sha256: row.get(7)?,
                        last_accessed_at: parse_dt(&accessed_s).unwrap_or_else(Utc::now),
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn list_media_cache_entries(&self) -> Result<Vec<MediaCacheIndexRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT cache_key, source_url, local_rel_path, mime_type, byte_size,
                    width, height, sha256, last_accessed_at
             FROM media_cache_index ORDER BY last_accessed_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let accessed_s: String = row.get(8)?;
            Ok(MediaCacheIndexRecord {
                cache_key: row.get(0)?,
                source_url: row.get(1)?,
                local_rel_path: row.get(2)?,
                mime_type: row.get(3)?,
                byte_size: u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
                width: u32::try_from(row.get::<_, i64>(5)?).unwrap_or(0),
                height: u32::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
                sha256: row.get(7)?,
                last_accessed_at: parse_dt(&accessed_s).unwrap_or_else(Utc::now),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_media_cache_entry(&self, cache_key: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM media_cache_index WHERE cache_key = ?1",
            params![cache_key],
        )?;
        Ok(())
    }

    pub fn clear_media_cache_index(&self) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM media_cache_index", [])?;
        Ok(())
    }
}
