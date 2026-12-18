use serde::Serialize;
use sfv_claims::ClaimAttemptResult;
use sfv_core::paths::AppPaths;
use sfv_core::{
    AppSettings, AuthCapabilities, ClaimHistoryEntry, Offer, ProviderStat, VaultStatistics,
};
use sfv_providers::{ProviderHealthReport, ScanSummary};
use sfv_scheduler::{DispatchedNotification, ScanCycleReport};
use sfv_storage::settings::SchedulerState;

#[derive(Debug, Serialize)]
pub struct VersionOutput {
    pub name: &'static str,
    pub version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub auto_claim_supported: bool,
}

#[derive(Debug, Serialize)]
pub struct StatusOutput {
    pub data_dir: String,
    pub is_portable: bool,
    pub operating_mode: String,
    pub scan_interval_minutes: u32,
    pub statistics: VaultStatistics,
    pub auth: AuthCapabilities,
    pub scheduler: SchedulerState,
}

#[derive(Debug, Serialize)]
pub struct DoctorOutput {
    pub status: &'static str,
    pub version: &'static str,
    pub data_dir: String,
    pub db_path: String,
    pub is_portable: bool,
    pub db_integrity: String,
    pub foreign_key_violations: usize,
    pub schema_version: i64,
    pub scan_lock_held: bool,
    pub secret_backend: &'static str,
    pub secret_backend_persistent: bool,
    pub auto_claim_supported: bool,
    pub provider_count: usize,
}

#[derive(Debug, Serialize)]
pub struct ScanOutput {
    pub summary: ScanSummary,
    pub notifications: Vec<DispatchedNotification>,
}

#[derive(Debug, Serialize)]
pub struct ProviderCheckEntry {
    pub provider_id: String,
    pub display_name: String,
    pub configured: bool,
    pub enabled: bool,
    pub report: Option<ProviderHealthReportOut>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProviderHealthReportOut {
    pub ok: bool,
    pub latency_ms: u64,
    pub message: String,
}

impl From<ProviderHealthReport> for ProviderHealthReportOut {
    fn from(r: ProviderHealthReport) -> Self {
        Self {
            ok: r.ok,
            latency_ms: r.latency_ms,
            message: r.message,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PathsOutput {
    pub data_dir: String,
    pub config_dir: String,
    pub logs_dir: String,
    pub backups_dir: String,
    pub db_path: String,
    pub scan_lock_path: String,
    pub is_portable: bool,
}

impl From<&AppPaths> for PathsOutput {
    fn from(p: &AppPaths) -> Self {
        Self {
            data_dir: p.data_dir.display().to_string(),
            config_dir: p.config_dir.display().to_string(),
            logs_dir: p.logs_dir.display().to_string(),
            backups_dir: p.backups_dir.display().to_string(),
            db_path: p.db_path.display().to_string(),
            scan_lock_path: p.scan_lock_path.display().to_string(),
            is_portable: p.is_portable,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DryRunOutput {
    pub simulated: bool,
    pub results: Vec<ClaimAttemptResult>,
    pub skipped: Vec<DryRunSkipped>,
}

#[derive(Debug, Serialize)]
pub struct DryRunSkipped {
    pub offer_id: String,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct FileActionOutput {
    pub ok: bool,
    pub path: String,
    pub count: Option<usize>,
}

pub fn print_json<T: Serialize>(value: &T) -> Result<(), serde_json::Error> {
    let text = serde_json::to_string_pretty(value)?;
    println!("{text}");
    Ok(())
}

pub fn print_error(json: bool, exit_code: u8, message: &str) {
    if json {
        let payload = serde_json::json!({
            "ok": false,
            "exit_code": exit_code,
            "error": message,
        });
        eprintln!("{payload}");
    } else {
        eprintln!("error: {message}");
    }
}

pub fn print_offers_text(offers: &[Offer]) {
    if offers.is_empty() {
        println!("No matching offers found.");
        return;
    }
    for offer in offers {
        let price = offer.original_price_cents.map_or_else(
            || "N/A".to_string(),
            |c| format!("{}.{:02}", c / 100, c % 100),
        );
        let exp = offer
            .expires_at
            .map_or_else(|| "none".to_string(), |dt| dt.to_rfc3339());
        println!(
            "{}\t{}\t{}\t{}\twas={}\texpires={}\t{}",
            offer.id,
            offer.category.as_str(),
            offer.status.as_str(),
            offer.title,
            price,
            exp,
            offer.store_url
        );
    }
}

pub fn print_history_text(entries: &[ClaimHistoryEntry]) {
    if entries.is_empty() {
        println!("No claim history recorded.");
        return;
    }
    for row in entries {
        println!(
            "{}\t{}\t{}\t{}\t{}",
            row.recorded_at.to_rfc3339(),
            row.offer_id,
            row.status.as_str(),
            row.source_provider,
            row.title
        );
    }
}

pub fn print_providers_text(providers: &[ProviderStat]) {
    for p in providers {
        let config_state = if !p.configured {
            "Not configured".to_string()
        } else if !p.enabled {
            "Disabled".to_string()
        } else {
            format!("found={} errors={}", p.offers_found, p.error_count)
        };
        println!(
            "{}\t{}\t{:?}\t{}\t{}",
            p.provider_id, p.display_name, p.health, config_state, p.rate_limit_note
        );
    }
}

pub fn print_status_text(status: &StatusOutput) {
    println!("Data directory: {}", status.data_dir);
    println!("Portable mode: {}", status.is_portable);
    println!("Operating mode: {}", status.operating_mode);
    println!("Scan interval: {} minutes", status.scan_interval_minutes);
    println!("Active offers: {}", status.statistics.total_active_offers);
    println!("Free to Keep: {}", status.statistics.free_to_keep_count);
    println!("Claimed games: {}", status.statistics.claimed_games);
    println!("Claimed DLCs: {}", status.statistics.claimed_dlcs);
    println!(
        "Verified savings: {}.{:02} {}",
        status.statistics.verified_savings_cents / 100,
        status.statistics.verified_savings_cents % 100,
        status.statistics.savings_currency
    );
    println!(
        "Steam identity verified: {} (auto-claim supported: {})",
        status.auth.identity_verified, status.auth.auto_claim_supported
    );
}

pub fn print_doctor_text(doc: &DoctorOutput) {
    println!("Status: {}", doc.status);
    println!("Version: {}", doc.version);
    println!("Data dir: {}", doc.data_dir);
    println!(
        "Database: {} ({}, fk_violations={}, schema v{})",
        doc.db_path, doc.db_integrity, doc.foreign_key_violations, doc.schema_version
    );
    println!("Scan lock held: {}", doc.scan_lock_held);
    println!(
        "Secret backend: {} (persistent={})",
        doc.secret_backend, doc.secret_backend_persistent
    );
    println!("Auto-claim supported: {}", doc.auto_claim_supported);
    println!("Registered providers: {}", doc.provider_count);
}

pub fn print_settings_text(settings: &AppSettings) {
    println!("operating_mode={:?}", settings.operating_mode);
    println!("scan_interval_minutes={}", settings.scan_interval_minutes);
    println!("region_code={}", settings.region_code);
    println!("language={}", settings.language);
    println!("theme={}", settings.theme);
    println!("autostart_enabled={}", settings.autostart_enabled);
    println!(
        "background_mode_enabled={}",
        settings.background_mode_enabled
    );
    println!("quiet_hours_enabled={}", settings.quiet_hours_enabled);
    println!("quiet_hours_start={}", settings.quiet_hours_start);
    println!("quiet_hours_end={}", settings.quiet_hours_end);
    println!("notification_batching={}", settings.notification_batching);
    println!("auto_check_updates={}", settings.auto_check_updates);
    println!("onboarding_completed={}", settings.onboarding_completed);
}

pub fn print_scan_cycle_report(report: &ScanCycleReport) {
    if !report.acquired_lock {
        println!("Scan skipped: lock held by another process.");
        return;
    }
    if let Some(s) = &report.scan_summary {
        println!(
            "Scan complete: succeeded={} failed={} skipped_unconfigured={} fetched={} inserted={} updated={} expired={} notifications={}",
            s.providers_succeeded,
            s.providers_failed,
            s.providers_skipped_unconfigured,
            s.total_fetched,
            s.inserted,
            s.updated,
            s.expired_marked,
            report.notifications_sent
        );
    }
}
