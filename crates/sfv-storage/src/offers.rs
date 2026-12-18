use chrono::{DateTime, Duration, Utc};
use rusqlite::{params, Row};
use serde::{Deserialize, Serialize};
use sfv_core::{
    classify_offer, sort_offers_by_priority, ClassificationInput, Offer, OfferCategory,
    OfferStatus, OwnershipStatus, RegionalAvailability, VerificationStatus,
};

use crate::error::StorageError;
use crate::store::VaultStore;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfferFilter {
    pub category: Option<OfferCategory>,
    pub status: Option<OfferStatus>,
    pub ownership: Option<OwnershipStatus>,
    pub verification: Option<VerificationStatus>,
    pub expiring_within_hours: Option<i64>,
    pub search: Option<String>,
    pub include_excluded_defaults: bool,
}

/// Computes canonical deduplication key across providers.
#[must_use]
pub fn dedup_key_for(offer: &Offer) -> String {
    if let Some(app_id) = offer.steam_app_id {
        return format!("app:{app_id}:{}", offer.category.as_str());
    }
    if let Some(sub_id) = offer.steam_package_id {
        return format!("sub:{sub_id}:{}", offer.category.as_str());
    }
    if let Some(bundle_id) = offer.steam_bundle_id {
        return format!("bundle:{bundle_id}:{}", offer.category.as_str());
    }
    let normalized_title: String = offer
        .title
        .to_ascii_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    format!("title:{normalized_title}:{}", offer.category.as_str())
}

impl VaultStore {
    pub fn upsert_offers(&self, offers: &[Offer]) -> Result<(usize, usize), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let mut inserted = 0usize;
        let mut updated = 0usize;
        let now_str = Utc::now().to_rfc3339();

        for offer in offers {
            let dedup_key = dedup_key_for(offer);
            let existing: Option<(String, String, String)> = tx
                .query_row(
                    "SELECT id, status, ownership_status FROM offers WHERE dedup_key = ?1",
                    params![dedup_key],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .ok();

            if let Some((existing_id, existing_status_json, existing_own_json)) = existing {
                update_existing_offer(
                    &tx,
                    offer,
                    &existing_id,
                    &existing_status_json,
                    &existing_own_json,
                    &now_str,
                )?;
                updated += 1;
            } else {
                insert_new_offer(&tx, offer, &dedup_key, &now_str)?;
                inserted += 1;
            }
        }

        tx.commit()?;
        Ok((inserted, updated))
    }

    pub fn list_offers(&self, filter: &OfferFilter) -> Result<Vec<Offer>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, steam_app_id, steam_package_id, steam_bundle_id,
                    title, description, publisher, developer, content_type, category,
                    original_price_cents, current_price_cents, currency, discount_percent,
                    starts_at, expires_at, store_url, image_url, source_provider,
                    regional_availability, ownership_status, required_base_app_id,
                    status, last_verified_at, verification_status, first_seen_at, updated_at
             FROM offers",
        )?;

        let mut rows = stmt.query_map([], map_offer_row)?;
        let mut results = Vec::new();
        let now = Utc::now();

        for item in &mut rows {
            let offer = item?;
            if let Some(cat) = filter.category {
                if offer.category != cat {
                    continue;
                }
            } else if !filter.include_excluded_defaults && offer.category.is_excluded_by_default() {
                continue;
            }

            if let Some(status) = filter.status {
                if offer.status != status {
                    continue;
                }
            }
            if let Some(ownership) = filter.ownership {
                if offer.ownership_status != ownership {
                    continue;
                }
            }
            if let Some(verif) = filter.verification {
                if offer.verification_status != verif {
                    continue;
                }
            }
            if let Some(hours) = filter.expiring_within_hours {
                let Some(exp) = offer.expires_at else {
                    continue;
                };
                if exp <= now || exp > now + Duration::hours(hours) {
                    continue;
                }
            }
            if let Some(search) = &filter.search {
                let needle = search.trim().to_ascii_lowercase();
                if !needle.is_empty()
                    && !offer.title.to_ascii_lowercase().contains(&needle)
                    && !offer.description.to_ascii_lowercase().contains(&needle)
                {
                    continue;
                }
            }
            results.push(offer);
        }

        sort_offers_by_priority(&mut results);
        Ok(results)
    }

    pub fn get_offer(&self, id: &str) -> Result<Offer, StorageError> {
        let conn = self.lock_conn()?;
        conn.query_row(
            "SELECT id, steam_app_id, steam_package_id, steam_bundle_id,
                    title, description, publisher, developer, content_type, category,
                    original_price_cents, current_price_cents, currency, discount_percent,
                    starts_at, expires_at, store_url, image_url, source_provider,
                    regional_availability, ownership_status, required_base_app_id,
                    status, last_verified_at, verification_status, first_seen_at, updated_at
             FROM offers WHERE id = ?1",
            params![id],
            map_offer_row,
        )
        .map_err(|err| match err {
            rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound(id.to_string()),
            other => StorageError::Sqlite(other),
        })
    }

    pub fn update_offer_status(&self, id: &str, status: OfferStatus) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let status_json = serde_json::to_string(&status)?;
        let rows = conn.execute(
            "UPDATE offers SET status = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, status_json, Utc::now().to_rfc3339()],
        )?;
        if rows == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn expire_elapsed_offers(&self, now: DateTime<Utc>) -> Result<usize, StorageError> {
        let conn = self.lock_conn()?;
        let expired_json = serde_json::to_string(&OfferStatus::Expired)?;
        let claimed_json = serde_json::to_string(&OfferStatus::Claimed)?;
        let owned_json = serde_json::to_string(&OfferStatus::AlreadyOwned)?;

        let mut stmt = conn.prepare(
            "SELECT id, expires_at FROM offers WHERE expires_at IS NOT NULL AND status NOT IN (?1, ?2, ?3)",
        )?;
        let candidates: Vec<(String, String)> = stmt
            .query_map(params![expired_json, claimed_json, owned_json], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);

        let mut count = 0usize;
        for (id, exp_str) in candidates {
            if let Ok(exp) = DateTime::parse_from_rfc3339(&exp_str) {
                if exp.with_timezone(&Utc) <= now {
                    conn.execute(
                        "UPDATE offers SET status = ?2, updated_at = ?3 WHERE id = ?1",
                        params![id, expired_json, now.to_rfc3339()],
                    )?;
                    count += 1;
                }
            }
        }
        Ok(count)
    }

    pub fn sync_owned_library(
        &self,
        owned_apps: &[(u32, Option<String>)],
    ) -> Result<usize, StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let now_str = Utc::now().to_rfc3339();
        let owned_status_json = serde_json::to_string(&OwnershipStatus::Owned)?;
        let already_owned_json = serde_json::to_string(&OfferStatus::AlreadyOwned)?;

        tx.execute("DELETE FROM owned_library_cache", [])?;
        for (app_id, title) in owned_apps {
            tx.execute(
                "INSERT INTO owned_library_cache (steam_app_id, title, synced_at) VALUES (?1, ?2, ?3)",
                params![i64::from(*app_id), title, now_str],
            )?;
            tx.execute(
                "UPDATE offers SET ownership_status = ?2,
                    status = CASE WHEN status IN ('\"NEW\"', '\"AVAILABLE\"', '\"PENDING\"') THEN ?3 ELSE status END,
                    updated_at = ?4
                 WHERE steam_app_id = ?1",
                params![i64::from(*app_id), owned_status_json, already_owned_json, now_str],
            )?;
        }
        tx.commit()?;
        Ok(owned_apps.len())
    }

    pub fn is_app_owned_cached(&self, app_id: u32) -> Result<bool, StorageError> {
        let conn = self.lock_conn()?;
        let exists: i64 = conn.query_row(
            "SELECT COUNT(1) FROM owned_library_cache WHERE steam_app_id = ?1",
            params![i64::from(app_id)],
            |row| row.get(0),
        )?;
        Ok(exists > 0)
    }

    pub fn reclassify_stored_offer(
        &self,
        id: &str,
        input: &ClassificationInput<'_>,
    ) -> Result<Offer, StorageError> {
        let outcome = classify_offer(input);
        let conn = self.lock_conn()?;
        let cat_json = serde_json::to_string(&outcome.category)?;
        let verif_json = serde_json::to_string(&outcome.verification)?;
        conn.execute(
            "UPDATE offers SET category = ?2, verification_status = ?3, updated_at = ?4 WHERE id = ?1",
            params![id, cat_json, verif_json, Utc::now().to_rfc3339()],
        )?;
        drop(conn);
        self.get_offer(id)
    }
}

pub(crate) fn map_offer_row(row: &Row<'_>) -> rusqlite::Result<Offer> {
    let category_str: String = row.get(9)?;
    let regional_str: String = row.get(19)?;
    let ownership_str: String = row.get(20)?;
    let status_str: String = row.get(22)?;
    let verif_str: String = row.get(24)?;

    let starts_str: Option<String> = row.get(14)?;
    let expires_str: Option<String> = row.get(15)?;
    let verified_str: Option<String> = row.get(23)?;
    let first_seen_str: String = row.get(25)?;
    let updated_str: String = row.get(26)?;

    Ok(Offer {
        id: row.get(0)?,
        steam_app_id: row
            .get::<_, Option<i64>>(1)?
            .and_then(|v| u32::try_from(v).ok()),
        steam_package_id: row
            .get::<_, Option<i64>>(2)?
            .and_then(|v| u32::try_from(v).ok()),
        steam_bundle_id: row
            .get::<_, Option<i64>>(3)?
            .and_then(|v| u32::try_from(v).ok()),
        title: row.get(4)?,
        description: row.get(5)?,
        publisher: row.get(6)?,
        developer: row.get(7)?,
        content_type: row.get(8)?,
        category: serde_json::from_str(&category_str).unwrap_or(OfferCategory::FreeToKeep),
        original_price_cents: row
            .get::<_, Option<i64>>(10)?
            .and_then(|v| u64::try_from(v).ok()),
        current_price_cents: row
            .get::<_, Option<i64>>(11)?
            .and_then(|v| u64::try_from(v).ok()),
        currency: row.get(12)?,
        discount_percent: row
            .get::<_, Option<i64>>(13)?
            .and_then(|v| u8::try_from(v).ok()),
        starts_at: starts_str.and_then(|s| parse_dt(&s)),
        expires_at: expires_str.and_then(|s| parse_dt(&s)),
        store_url: row.get(16)?,
        image_url: row.get(17)?,
        source_provider: row.get(18)?,
        regional_availability: serde_json::from_str(&regional_str)
            .unwrap_or(RegionalAvailability::Unknown),
        ownership_status: serde_json::from_str(&ownership_str).unwrap_or(OwnershipStatus::Unknown),
        required_base_app_id: row
            .get::<_, Option<i64>>(21)?
            .and_then(|v| u32::try_from(v).ok()),
        status: serde_json::from_str(&status_str).unwrap_or(OfferStatus::Unverified),
        last_verified_at: verified_str.and_then(|s| parse_dt(&s)),
        verification_status: serde_json::from_str(&verif_str)
            .unwrap_or(VerificationStatus::Unverified),
        first_seen_at: parse_dt(&first_seen_str).unwrap_or_else(Utc::now),
        updated_at: parse_dt(&updated_str).unwrap_or_else(Utc::now),
    })
}

pub(crate) fn parse_dt(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn update_existing_offer(
    tx: &rusqlite::Transaction<'_>,
    offer: &Offer,
    existing_id: &str,
    existing_status_json: &str,
    existing_own_json: &str,
    now_str: &str,
) -> Result<(), StorageError> {
    let existing_status: OfferStatus =
        serde_json::from_str(existing_status_json).unwrap_or(OfferStatus::Available);
    let existing_own: OwnershipStatus =
        serde_json::from_str(existing_own_json).unwrap_or(OwnershipStatus::Unknown);

    let preserved_status = match existing_status {
        OfferStatus::Claimed | OfferStatus::AlreadyOwned | OfferStatus::Skipped => existing_status,
        _ => offer.status,
    };
    let merged_ownership = match existing_own {
        OwnershipStatus::Owned => OwnershipStatus::Owned,
        _ => offer.ownership_status,
    };

    let region_json = serde_json::to_string(&offer.regional_availability)?;
    let preserved_status_json = serde_json::to_string(&preserved_status)?;
    let merged_own_json = serde_json::to_string(&merged_ownership)?;
    let verif_json = serde_json::to_string(&offer.verification_status)?;

    tx.execute(
        "UPDATE offers SET
            steam_app_id = COALESCE(?2, steam_app_id),
            steam_package_id = COALESCE(?3, steam_package_id),
            steam_bundle_id = COALESCE(?4, steam_bundle_id),
            title = ?5,
            description = CASE WHEN length(?6) > length(description) THEN ?6 ELSE description END,
            publisher = COALESCE(?7, publisher),
            developer = COALESCE(?8, developer),
            original_price_cents = COALESCE(?9, original_price_cents),
            current_price_cents = COALESCE(?10, current_price_cents),
            currency = COALESCE(?11, currency),
            discount_percent = COALESCE(?12, discount_percent),
            expires_at = COALESCE(?13, expires_at),
            image_url = COALESCE(?14, image_url),
            regional_availability = ?15,
            ownership_status = ?16,
            required_base_app_id = COALESCE(?17, required_base_app_id),
            status = ?18,
            last_verified_at = COALESCE(?19, last_verified_at),
            verification_status = ?20,
            updated_at = ?21
        WHERE id = ?1",
        params![
            existing_id,
            offer.steam_app_id.map(i64::from),
            offer.steam_package_id.map(i64::from),
            offer.steam_bundle_id.map(i64::from),
            offer.title,
            offer.description,
            offer.publisher,
            offer.developer,
            offer.original_price_cents.map(|v| v as i64),
            offer.current_price_cents.map(|v| v as i64),
            offer.currency,
            offer.discount_percent.map(i64::from),
            offer.expires_at.map(|dt| dt.to_rfc3339()),
            offer.image_url,
            region_json,
            merged_own_json,
            offer.required_base_app_id.map(i64::from),
            preserved_status_json,
            offer.last_verified_at.map(|dt| dt.to_rfc3339()),
            verif_json,
            now_str,
        ],
    )?;

    tx.execute(
        "INSERT INTO offer_sources (offer_id, source_provider, source_url, first_seen_at, last_seen_at)
         VALUES (?1, ?2, ?3, ?4, ?4)
         ON CONFLICT(offer_id, source_provider) DO UPDATE SET last_seen_at = excluded.last_seen_at, source_url = excluded.source_url",
        params![existing_id, offer.source_provider, offer.store_url, now_str],
    )?;
    Ok(())
}

fn insert_new_offer(
    tx: &rusqlite::Transaction<'_>,
    offer: &Offer,
    dedup_key: &str,
    now_str: &str,
) -> Result<(), StorageError> {
    let cat_json = serde_json::to_string(&offer.category)?;
    let region_json = serde_json::to_string(&offer.regional_availability)?;
    let own_json = serde_json::to_string(&offer.ownership_status)?;
    let status_json = serde_json::to_string(&offer.status)?;
    let verif_json = serde_json::to_string(&offer.verification_status)?;

    tx.execute(
        "INSERT INTO offers (
            id, dedup_key, steam_app_id, steam_package_id, steam_bundle_id,
            title, description, publisher, developer, content_type, category,
            original_price_cents, current_price_cents, currency, discount_percent,
            starts_at, expires_at, store_url, image_url, source_provider,
            regional_availability, ownership_status, required_base_app_id,
            status, last_verified_at, verification_status, first_seen_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28)",
        params![
            offer.id,
            dedup_key,
            offer.steam_app_id.map(i64::from),
            offer.steam_package_id.map(i64::from),
            offer.steam_bundle_id.map(i64::from),
            offer.title,
            offer.description,
            offer.publisher,
            offer.developer,
            offer.content_type,
            cat_json,
            offer.original_price_cents.map(|v| v as i64),
            offer.current_price_cents.map(|v| v as i64),
            offer.currency,
            offer.discount_percent.map(i64::from),
            offer.starts_at.map(|dt| dt.to_rfc3339()),
            offer.expires_at.map(|dt| dt.to_rfc3339()),
            offer.store_url,
            offer.image_url,
            offer.source_provider,
            region_json,
            own_json,
            offer.required_base_app_id.map(i64::from),
            status_json,
            offer.last_verified_at.map(|dt| dt.to_rfc3339()),
            verif_json,
            offer.first_seen_at.to_rfc3339(),
            offer.updated_at.to_rfc3339(),
        ],
    )?;

    tx.execute(
        "INSERT INTO offer_sources (offer_id, source_provider, source_url, first_seen_at, last_seen_at)
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![offer.id, offer.source_provider, offer.store_url, now_str],
    )?;
    Ok(())
}
