use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthCheckKind {
    OrphanedDlcs,
    PossibleDuplicates,
    ExpiredLicenses,
    EditionMismatches,
    FailedSyncs,
    IncompleteMetadata,
    StaleOffers,
    UnreachableMedia,
    UnknownOwnership,
    BrokenDbReferences,
    IncompleteSeries,
}

impl HealthCheckKind {
    #[must_use]
    pub const fn all() -> [Self; 11] {
        [
            Self::OrphanedDlcs,
            Self::PossibleDuplicates,
            Self::ExpiredLicenses,
            Self::EditionMismatches,
            Self::FailedSyncs,
            Self::IncompleteMetadata,
            Self::StaleOffers,
            Self::UnreachableMedia,
            Self::UnknownOwnership,
            Self::BrokenDbReferences,
            Self::IncompleteSeries,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthSeverity {
    Ok,
    Info,
    Warning,
    ActionRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReversibleRecommendation {
    pub action_id: String,
    pub summary: String,
    pub reversible: bool,
    pub undo_description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub kind: HealthCheckKind,
    pub severity: HealthSeverity,
    pub issue_count: usize,
    pub affected_ids: Vec<String>,
    pub summary: String,
    pub recommendations: Vec<ReversibleRecommendation>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultHealthSnapshot {
    pub orphaned_dlc_ids: Vec<String>,
    pub possible_duplicate_ids: Vec<String>,
    pub expired_license_ids: Vec<String>,
    pub edition_mismatch_ids: Vec<String>,
    pub failed_sync_sources: Vec<String>,
    pub incomplete_metadata_ids: Vec<String>,
    pub stale_offer_ids: Vec<String>,
    pub unreachable_media_keys: Vec<String>,
    pub unknown_ownership_ids: Vec<String>,
    pub broken_db_reference_ids: Vec<String>,
    pub incomplete_series_ids: Vec<String>,
}

/// Vault Doctor report across all 11 library health checks.
/// Intentionally omits arbitrary percentage health scores in favor of concrete counts and findings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultDoctorReport {
    pub checked_at: DateTime<Utc>,
    pub checks: Vec<HealthCheckResult>,
    pub total_issues: usize,
    pub checks_with_issues: usize,
}

struct CheckSpec<'a> {
    kind: HealthCheckKind,
    affected: &'a [String],
    issue_severity: HealthSeverity,
    ok_summary: &'a str,
    issue_noun: &'a str,
    action_id: &'a str,
    rec_summary: &'a str,
    undo_desc: &'a str,
}

fn build_check(spec: &CheckSpec<'_>) -> HealthCheckResult {
    if spec.affected.is_empty() {
        return HealthCheckResult {
            kind: spec.kind,
            severity: HealthSeverity::Ok,
            issue_count: 0,
            affected_ids: Vec::new(),
            summary: spec.ok_summary.to_string(),
            recommendations: Vec::new(),
        };
    }

    HealthCheckResult {
        kind: spec.kind,
        severity: spec.issue_severity,
        issue_count: spec.affected.len(),
        affected_ids: spec.affected.to_vec(),
        summary: format!("{} {}", spec.affected.len(), spec.issue_noun),
        recommendations: vec![ReversibleRecommendation {
            action_id: spec.action_id.to_string(),
            summary: spec.rec_summary.to_string(),
            reversible: true,
            undo_description: spec.undo_desc.to_string(),
        }],
    }
}

fn library_check_specs(snapshot: &VaultHealthSnapshot) -> [CheckSpec<'_>; 6] {
    [
        CheckSpec {
            kind: HealthCheckKind::OrphanedDlcs,
            affected: &snapshot.orphaned_dlc_ids,
            issue_severity: HealthSeverity::Warning,
            ok_summary: "No orphaned DLCs detected.",
            issue_noun: "DLC record(s) lack a matching owned base game on the same store/account.",
            action_id: "flag_orphaned_dlcs",
            rec_summary: "Review orphaned DLCs and link or hide unmatched items.",
            undo_desc: "Revert DLC review flags from reversible action history.",
        },
        CheckSpec {
            kind: HealthCheckKind::PossibleDuplicates,
            affected: &snapshot.possible_duplicate_ids,
            issue_severity: HealthSeverity::Info,
            ok_summary: "No unconfirmed duplicate candidates detected.",
            issue_noun: "possible cross-store duplicate pair(s) await confirmation.",
            action_id: "review_possible_duplicates",
            rec_summary: "Confirm or reject GameDNA duplicate links manually.",
            undo_desc: "Undo any manual GameDNA match confirmation or rejection.",
        },
        CheckSpec {
            kind: HealthCheckKind::ExpiredLicenses,
            affected: &snapshot.expired_license_ids,
            issue_severity: HealthSeverity::Warning,
            ok_summary: "No expired temporary or subscription licenses found.",
            issue_noun: "temporary or subscription license(s) have passed their expiry time.",
            action_id: "archive_expired_licenses",
            rec_summary: "Archive expired temporary licenses so they do not mask free offers.",
            undo_desc: "Restore archived license records to active view.",
        },
        CheckSpec {
            kind: HealthCheckKind::EditionMismatches,
            affected: &snapshot.edition_mismatch_ids,
            issue_severity: HealthSeverity::Warning,
            ok_summary: "No edition mismatches detected.",
            issue_noun: "item(s) have conflicting edition metadata across store records.",
            action_id: "reconcile_edition_tiers",
            rec_summary: "Inspect edition details and pin verified edition tiers.",
            undo_desc: "Restore previous edition tier mapping from undo stack.",
        },
        CheckSpec {
            kind: HealthCheckKind::FailedSyncs,
            affected: &snapshot.failed_sync_sources,
            issue_severity: HealthSeverity::ActionRequired,
            ok_summary: "All configured sync providers completed cleanly.",
            issue_noun: "provider or account sync source(s) reported errors.",
            action_id: "retry_failed_syncs",
            rec_summary: "Re-run provider checks and refresh credentials if expired.",
            undo_desc:
                "Sync retry only updates timestamps; previous library records remain intact.",
        },
        CheckSpec {
            kind: HealthCheckKind::IncompleteMetadata,
            affected: &snapshot.incomplete_metadata_ids,
            issue_severity: HealthSeverity::Info,
            ok_summary: "All canonical games have core metadata populated.",
            issue_noun: "canonical game(s) are missing developer, publisher, or genre fields.",
            action_id: "refresh_incomplete_metadata",
            rec_summary: "Refresh metadata from authorized providers without overwriting notes.",
            undo_desc: "Restore prior metadata snapshot from reversible action log.",
        },
    ]
}

fn infra_check_specs(snapshot: &VaultHealthSnapshot) -> [CheckSpec<'_>; 5] {
    [
        CheckSpec {
            kind: HealthCheckKind::StaleOffers,
            affected: &snapshot.stale_offer_ids,
            issue_severity: HealthSeverity::Info,
            ok_summary: "No stale active offers found.",
            issue_noun: "active offer(s) have not been re-verified recently or passed expiry.",
            action_id: "expire_stale_offers",
            rec_summary: "Mark stale or expired offers as Expired during the next check.",
            undo_desc: "Revert offer status changes via undo log.",
        },
        CheckSpec {
            kind: HealthCheckKind::UnreachableMedia,
            affected: &snapshot.unreachable_media_keys,
            issue_severity: HealthSeverity::Info,
            ok_summary: "All cached media assets are readable on disk.",
            issue_noun: "media cache index entry(ies) point to missing or unreadable files.",
            action_id: "prune_unreachable_media",
            rec_summary: "Remove broken media cache index entries so assets can be re-cached.",
            undo_desc: "Re-index or re-fetch pruned media entries from their source URLs.",
        },
        CheckSpec {
            kind: HealthCheckKind::UnknownOwnership,
            affected: &snapshot.unknown_ownership_ids,
            issue_severity: HealthSeverity::Info,
            ok_summary: "All checked library entries have known ownership states.",
            issue_noun: "store account(s) or product(s) have unknown ownership status.",
            action_id: "verify_unknown_ownership",
            rec_summary: "Sync store accounts or import official library exports.",
            undo_desc: "Clear imported ownership flags without deleting local notes.",
        },
        CheckSpec {
            kind: HealthCheckKind::BrokenDbReferences,
            affected: &snapshot.broken_db_reference_ids,
            issue_severity: HealthSeverity::ActionRequired,
            ok_summary:
                "Database integrity and foreign key references passed with zero violations.",
            issue_noun: "database foreign key or integrity violation(s) detected.",
            action_id: "create_backup_and_repair",
            rec_summary: "Create an atomic SQLite backup before repairing broken references.",
            undo_desc: "Restore the pre-repair atomic SQLite backup.",
        },
        CheckSpec {
            kind: HealthCheckKind::IncompleteSeries,
            affected: &snapshot.incomplete_series_ids,
            issue_severity: HealthSeverity::Info,
            ok_summary: "No tracked franchise series are missing linked entries.",
            issue_noun: "tracked franchise series have unowned entries.",
            action_id: "track_missing_series_entries",
            rec_summary: "Add missing franchise entries to your wishlist or Deal Agent.",
            undo_desc: "Remove added series wishlist entries at any time.",
        },
    ]
}

/// Runs all 11 Vault Doctor library health checks with actionable, reversible recommendations.
#[must_use]
pub fn run_vault_doctor(snapshot: &VaultHealthSnapshot, now: DateTime<Utc>) -> VaultDoctorReport {
    let lib_specs = library_check_specs(snapshot);
    let inf_specs = infra_check_specs(snapshot);
    let checks: Vec<HealthCheckResult> = lib_specs
        .iter()
        .chain(inf_specs.iter())
        .map(build_check)
        .collect();
    let total_issues = checks.iter().map(|c| c.issue_count).sum();
    let checks_with_issues = checks.iter().filter(|c| c.issue_count > 0).count();

    VaultDoctorReport {
        checked_at: now,
        checks,
        total_issues,
        checks_with_issues,
    }
}
