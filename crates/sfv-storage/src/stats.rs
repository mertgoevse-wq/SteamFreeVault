use std::collections::BTreeMap;

use rusqlite::params;
use sfv_core::{MonthlyStat, OfferCategory, OfferStatus, VaultStatistics, YearlyStat};

use crate::error::StorageError;
use crate::store::VaultStore;

impl VaultStore {
    pub fn compute_statistics(&self) -> Result<VaultStatistics, StorageError> {
        let conn = self.lock_conn()?;
        let available_json = serde_json::to_string(&OfferStatus::Available)?;
        let new_json = serde_json::to_string(&OfferStatus::New)?;
        let ftk_json = serde_json::to_string(&OfferCategory::FreeToKeep)?;
        let dlc_json = serde_json::to_string(&OfferCategory::FreeDlc)?;
        let exp_json = serde_json::to_string(&OfferCategory::FreeExpansion)?;
        let claimed_json = serde_json::to_string(&OfferStatus::Claimed)?;
        let expired_json = serde_json::to_string(&OfferStatus::Expired)?;

        let total_active_offers: i64 = conn.query_row(
            "SELECT COUNT(1) FROM offers WHERE status IN (?1, ?2)",
            params![available_json, new_json],
            |r| r.get(0),
        )?;

        let free_to_keep_count: i64 = conn.query_row(
            "SELECT COUNT(1) FROM offers WHERE category = ?1 AND status IN (?2, ?3)",
            params![ftk_json, available_json, new_json],
            |r| r.get(0),
        )?;

        let claimed_games: i64 = conn.query_row(
            "SELECT COUNT(1) FROM offers WHERE status = ?1 AND category NOT IN (?2, ?3)
             AND NOT EXISTS (SELECT 1 FROM claim_queue q WHERE q.offer_id = offers.id AND q.is_simulated = 1)",
            params![claimed_json, dlc_json, exp_json],
            |r| r.get(0),
        )?;

        let claimed_dlcs: i64 = conn.query_row(
            "SELECT COUNT(1) FROM offers WHERE status = ?1 AND category IN (?2, ?3)
             AND NOT EXISTS (SELECT 1 FROM claim_queue q WHERE q.offer_id = offers.id AND q.is_simulated = 1)",
            params![claimed_json, dlc_json, exp_json],
            |r| r.get(0),
        )?;

        let missed_expired: i64 = conn.query_row(
            "SELECT COUNT(1) FROM offers WHERE status = ?1",
            params![expired_json],
            |r| r.get(0),
        )?;

        let verified_savings_cents: i64 = conn.query_row(
            "SELECT COALESCE(SUM(COALESCE(original_price_cents, 0)), 0)
             FROM offers WHERE status = ?1
             AND NOT EXISTS (SELECT 1 FROM claim_queue q WHERE q.offer_id = offers.id AND q.is_simulated = 1)",
            params![claimed_json],
            |r| r.get(0),
        )?;

        let savings_currency: String = conn
            .query_row(
                "SELECT currency FROM offers WHERE status = ?1 AND currency IS NOT NULL LIMIT 1",
                params![claimed_json],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "USD".to_string());

        let (monthly, yearly) = load_monthly_and_yearly(&conn)?;

        Ok(VaultStatistics {
            total_active_offers: u64::try_from(total_active_offers).unwrap_or(0),
            free_to_keep_count: u64::try_from(free_to_keep_count).unwrap_or(0),
            claimed_games: u64::try_from(claimed_games).unwrap_or(0),
            claimed_dlcs: u64::try_from(claimed_dlcs).unwrap_or(0),
            missed_expired: u64::try_from(missed_expired).unwrap_or(0),
            verified_savings_cents: u64::try_from(verified_savings_cents).unwrap_or(0),
            savings_currency,
            monthly,
            yearly,
        })
    }
}

fn load_monthly_and_yearly(
    conn: &rusqlite::Connection,
) -> Result<(Vec<MonthlyStat>, Vec<YearlyStat>), StorageError> {
    let mut monthly_map: BTreeMap<String, MonthlyStat> = BTreeMap::new();
    let mut stmt = conn.prepare(
        "SELECT substr(recorded_at, 1, 7) AS ym, category, status, COALESCE(original_price_cents, 0)
         FROM claim_history WHERE is_simulated = 0",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
        ))
    })?;

    for row_res in rows {
        let (ym, cat_json, status_json, price) = row_res?;
        let entry = monthly_map
            .entry(ym.clone())
            .or_insert_with(|| MonthlyStat {
                month: ym,
                claimed_games: 0,
                claimed_dlcs: 0,
                expired_offers: 0,
                savings_cents: 0,
            });
        let cat: OfferCategory =
            serde_json::from_str(&cat_json).unwrap_or(OfferCategory::FreeToKeep);
        let st: OfferStatus = serde_json::from_str(&status_json).unwrap_or(OfferStatus::Unverified);

        if st == OfferStatus::Claimed {
            if matches!(cat, OfferCategory::FreeDlc | OfferCategory::FreeExpansion) {
                entry.claimed_dlcs += 1;
            } else {
                entry.claimed_games += 1;
            }
            entry.savings_cents += u64::try_from(price).unwrap_or(0);
        } else if st == OfferStatus::Expired {
            entry.expired_offers += 1;
        }
    }

    let monthly: Vec<MonthlyStat> = monthly_map.into_values().collect();
    let mut yearly_map: BTreeMap<i32, YearlyStat> = BTreeMap::new();
    for m in &monthly {
        if let Ok(year) = m.month.get(0..4).unwrap_or("2026").parse::<i32>() {
            let y = yearly_map.entry(year).or_insert_with(|| YearlyStat {
                year,
                claimed_games: 0,
                claimed_dlcs: 0,
                expired_offers: 0,
                savings_cents: 0,
            });
            y.claimed_games += m.claimed_games;
            y.claimed_dlcs += m.claimed_dlcs;
            y.expired_offers += m.expired_offers;
            y.savings_cents += m.savings_cents;
        }
    }

    Ok((monthly, yearly_map.into_values().collect()))
}
