// Tauri command signatures require `State`, `AppHandle`, and deserialized payload
// types by value: the framework deserializes IPC arguments into owned values and
// hands them to the generated wrapper, so borrowed parameters are not expressible
// in `#[tauri::command]` signatures. Every firing of `needless_pass_by_value` in
// this module is therefore a false positive.
#![allow(clippy::needless_pass_by_value)]

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Duration as ChronoDuration, Utc};
use serde::Serialize;
use sfv_auth::openid::{await_loopback_callback, bind_loopback_listener};
use sfv_auth::SecretKey;
use sfv_claims::evaluate_claim_eligibility_with_store;
use sfv_core::url_guard::validate_external_url;
use sfv_core::{
    AppSettings, AuthCapabilities, ClaimHistoryEntry, ClaimMode, ClaimQueueItem, LibraryEntry,
    Offer, OfferStatus, ProviderStat, VaultStatistics,
};
use sfv_providers::ScanSummary;
use sfv_scheduler::validate_interval_minutes;
use sfv_storage::{OfferFilter, VaultStore};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::state::AppState;
use crate::updater::{check_github_release, is_linux_package_install, UpdateCheckResult};

#[derive(Debug, Serialize)]
pub struct DashboardSummary {
    pub statistics: VaultStatistics,
    pub capabilities: AuthCapabilities,
    pub settings: AppSettings,
    pub providers: Vec<ProviderStat>,
    pub expiring_soon: Vec<Offer>,
    pub recent_history: Vec<ClaimHistoryEntry>,
    pub queue_count: usize,
    pub queue_paused: bool,
    pub last_scan_at: Option<String>,
    pub next_scan_at: Option<String>,
    pub scheduler_error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProviderTestResult {
    pub provider_id: String,
    pub ok: bool,
    pub latency_ms: u64,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct EnqueueClaimsResult {
    pub enqueued: usize,
    pub blocked: usize,
    pub items: Vec<ClaimQueueItem>,
}

#[derive(Debug, Serialize)]
pub struct AssistedClaimStepResult {
    pub item: ClaimQueueItem,
    pub opened_url: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ExportDataResult {
    pub format: String,
    pub record_count: usize,
    pub file_path: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct BackupResult {
    pub file_path: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct IntegrityCheckResult {
    pub ok: bool,
    pub status: String,
    pub schema_version: i64,
}

#[tauri::command]
pub fn get_dashboard_summary(state: State<'_, AppState>) -> Result<DashboardSummary, String> {
    let statistics = state
        .store
        .compute_statistics()
        .map_err(|e| e.to_string())?;
    let capabilities = state
        .auth
        .current_capabilities(&state.store)
        .map_err(|e| e.to_string())?;
    let settings = state.store.load_settings().map_err(|e| e.to_string())?;
    let providers = state.store.list_providers().map_err(|e| e.to_string())?;
    let expiring_soon = state
        .store
        .list_offers(&OfferFilter {
            expiring_within_hours: Some(48),
            ..OfferFilter::default()
        })
        .map_err(|e| e.to_string())?;
    let recent_history = state
        .store
        .list_claim_history(12, false)
        .map_err(|e| e.to_string())?;
    let queue = state.store.list_claim_queue().map_err(|e| e.to_string())?;
    let sched = state
        .store
        .load_scheduler_state()
        .map_err(|e| e.to_string())?;

    Ok(DashboardSummary {
        statistics,
        capabilities,
        settings,
        providers,
        expiring_soon,
        recent_history,
        queue_count: queue
            .iter()
            .filter(|q| {
                matches!(
                    q.status,
                    OfferStatus::Pending | OfferStatus::ManualActionRequired
                )
            })
            .count(),
        queue_paused: queue.iter().any(|q| q.is_paused),
        last_scan_at: sched.last_scan_at.map(|d| d.to_rfc3339()),
        next_scan_at: sched.next_scan_at.map(|d| d.to_rfc3339()),
        scheduler_error: sched.last_error,
    })
}

#[tauri::command]
pub fn list_offers(
    state: State<'_, AppState>,
    filter: Option<OfferFilter>,
) -> Result<Vec<Offer>, String> {
    state
        .store
        .list_offers(&filter.unwrap_or_default())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn run_manual_scan(
    state: State<'_, AppState>,
    provider_id: Option<String>,
) -> Result<ScanSummary, String> {
    let _lock = sfv_scheduler::ScanLock::try_acquire(&state.paths.scan_lock_path)
        .map_err(|e| e.to_string())?;
    let settings = state.store.load_settings().map_err(|e| e.to_string())?;
    let registry = state.build_registry()?;
    let summary = registry
        .run_scan(
            &state.store,
            &settings.region_code,
            true,
            provider_id.as_deref(),
        )
        .await
        .map_err(|e| e.to_string())?;

    let mut sched = state
        .store
        .load_scheduler_state()
        .map_err(|e| e.to_string())?;
    let now = Utc::now();
    sched.last_scan_at = Some(now);
    sched.next_scan_at =
        Some(now + ChronoDuration::minutes(i64::from(settings.scan_interval_minutes)));
    sched.last_error = if summary.providers_failed > 0 && summary.providers_succeeded == 0 {
        Some(summary.errors.join("; "))
    } else {
        None
    };
    state
        .store
        .save_scheduler_state(&sched)
        .map_err(|e| e.to_string())?;

    Ok(summary)
}

#[tauri::command]
pub fn get_claim_queue(state: State<'_, AppState>) -> Result<Vec<ClaimQueueItem>, String> {
    state.store.list_claim_queue().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn enqueue_claims(
    app: AppHandle,
    state: State<'_, AppState>,
    offer_ids: Vec<String>,
) -> Result<EnqueueClaimsResult, String> {
    let settings = state.store.load_settings().map_err(|e| e.to_string())?;
    let queue_mgr = state.build_queue_manager(&app)?;
    let mut enqueued = 0usize;
    let mut blocked = 0usize;

    for offer_id in offer_ids {
        let offer = state
            .store
            .get_offer(&offer_id)
            .map_err(|e| e.to_string())?;
        let decision = evaluate_claim_eligibility_with_store(
            &state.store,
            &offer,
            settings.operating_mode,
            Utc::now(),
            0,
            3,
        )
        .map_err(|e| e.to_string())?;

        if decision.eligible && queue_mgr.enqueue(&offer, settings.operating_mode).is_ok() {
            enqueued += 1;
        } else {
            blocked += 1;
        }
    }

    let items = state.store.list_claim_queue().map_err(|e| e.to_string())?;
    Ok(EnqueueClaimsResult {
        enqueued,
        blocked,
        items,
    })
}

#[tauri::command]
pub fn pause_claim_queue(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<ClaimQueueItem>, String> {
    let queue_mgr = state.build_queue_manager(&app)?;
    queue_mgr.pause().map_err(|e| e.to_string())?;
    state.store.list_claim_queue().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn resume_claim_queue(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<ClaimQueueItem>, String> {
    let queue_mgr = state.build_queue_manager(&app)?;
    queue_mgr.resume().map_err(|e| e.to_string())?;
    state.store.list_claim_queue().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn advance_assisted_claim(
    app: AppHandle,
    state: State<'_, AppState>,
    offer_id: String,
) -> Result<AssistedClaimStepResult, String> {
    let settings = state.store.load_settings().map_err(|e| e.to_string())?;
    if settings.operating_mode == ClaimMode::AutoClaim {
        return Err("AUTO_CLAIM_UNSUPPORTED".to_string());
    }
    let queue_mgr = state.build_queue_manager(&app)?;
    if queue_mgr.is_paused().map_err(|e| e.to_string())? {
        return Err("claim queue is paused".to_string());
    }

    let offer = state
        .store
        .get_offer(&offer_id)
        .map_err(|e| e.to_string())?;
    if state
        .store
        .list_claim_queue()
        .map_err(|e| e.to_string())?
        .iter()
        .all(|item| item.offer_id != offer_id)
    {
        queue_mgr
            .enqueue(&offer, ClaimMode::AssistedClaim)
            .map_err(|e| e.to_string())?;
    }

    let result = queue_mgr
        .step_next(ClaimMode::AssistedClaim, &settings.region_code)
        .await
        .map_err(|e| e.to_string())?;

    let queue = state.store.list_claim_queue().map_err(|e| e.to_string())?;
    let item = queue
        .into_iter()
        .find(|q| q.offer_id == offer_id)
        .ok_or_else(|| format!("queue item not found for {offer_id}"))?;

    let opened_url = result.as_ref().and_then(|r| r.validated_url.clone());
    let message = result
        .and_then(|r| r.reason)
        .unwrap_or_else(|| "assisted claim step executed".to_string());

    Ok(AssistedClaimStepResult {
        item,
        opened_url,
        message,
    })
}

#[tauri::command]
pub async fn verify_assisted_claim(
    app: AppHandle,
    state: State<'_, AppState>,
    offer_id: String,
    confirmed_by_user: Option<bool>,
) -> Result<ClaimQueueItem, String> {
    let queue_mgr = state.build_queue_manager(&app)?;
    let result = queue_mgr
        .verify_assisted_claim(&offer_id, &state.auth, None)
        .await
        .map_err(|e| e.to_string())?;

    if result.status == OfferStatus::Unverified && confirmed_by_user == Some(true) {
        let offer = state
            .store
            .get_offer(&offer_id)
            .map_err(|e| e.to_string())?;
        state
            .store
            .record_claim_history(
                &offer,
                OfferStatus::Unverified,
                Some(
                    "user attested browser action; library ownership API verification unavailable",
                ),
                false,
            )
            .map_err(|e| e.to_string())?;
    }

    let queue = state.store.list_claim_queue().map_err(|e| e.to_string())?;
    queue
        .into_iter()
        .find(|q| q.offer_id == offer_id)
        .ok_or_else(|| format!("queue item not found for {offer_id}"))
}

#[tauri::command]
pub fn list_library(state: State<'_, AppState>) -> Result<Vec<LibraryEntry>, String> {
    state
        .store
        .list_claimed_library()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_history(
    state: State<'_, AppState>,
    limit: Option<usize>,
    include_simulated: Option<bool>,
) -> Result<Vec<ClaimHistoryEntry>, String> {
    state
        .store
        .list_claim_history(limit.unwrap_or(200), include_simulated.unwrap_or(false))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_statistics(state: State<'_, AppState>) -> Result<VaultStatistics, String> {
    state.store.compute_statistics().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_providers(state: State<'_, AppState>) -> Result<Vec<ProviderStat>, String> {
    state.store.list_providers().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_provider(
    state: State<'_, AppState>,
    provider_id: String,
    enabled: bool,
) -> Result<Vec<ProviderStat>, String> {
    state
        .store
        .set_provider_enabled(&provider_id, enabled)
        .map_err(|e| e.to_string())?;
    state.store.list_providers().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_provider(
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<ProviderTestResult, String> {
    let settings = state.store.load_settings().map_err(|e| e.to_string())?;
    let registry = state.build_registry()?;
    match registry
        .check_provider_health(&provider_id, &settings.region_code)
        .await
    {
        Ok(report) => Ok(ProviderTestResult {
            provider_id,
            ok: report.ok,
            latency_ms: report.latency_ms,
            message: report.message,
        }),
        Err(err) => Ok(ProviderTestResult {
            provider_id,
            ok: false,
            latency_ms: 0,
            message: err.to_string(),
        }),
    }
}

#[tauri::command]
pub fn save_provider_api_key(
    state: State<'_, AppState>,
    provider_id: String,
    api_key: String,
) -> Result<Vec<ProviderStat>, String> {
    let key = match provider_id.as_str() {
        "isthereanydeal" => SecretKey::ItadApiKey,
        "steam_store" | "steam_web_api" => SecretKey::SteamWebApiKey,
        other => return Err(format!("provider '{other}' does not take an API key")),
    };
    state
        .auth
        .vault()
        .set_secret(key, &api_key)
        .map_err(|e| e.to_string())?;

    let registry = state.build_registry()?;
    registry
        .sync_provider_metadata(&state.store)
        .map_err(|e| e.to_string())?;
    state.store.list_providers().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_auth_capabilities(state: State<'_, AppState>) -> Result<AuthCapabilities, String> {
    state
        .auth
        .current_capabilities(&state.store)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn start_steam_openid_login(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AuthCapabilities, String> {
    let (listener, pending) = bind_loopback_listener().await.map_err(|e| e.to_string())?;
    let auth_url = validate_external_url(&pending.auth_url).map_err(|e| e.to_string())?;
    app.opener()
        .open_url(auth_url, None::<&str>)
        .map_err(|e| e.to_string())?;

    let steam_id64 = await_loopback_callback(
        listener,
        state.auth.http_client(),
        &pending.nonce,
        Duration::from_secs(180),
    )
    .await
    .map_err(|e| e.to_string())?;

    state
        .auth
        .complete_openid_signin(&state.store, steam_id64)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn sync_steam_library(state: State<'_, AppState>) -> Result<AuthCapabilities, String> {
    state
        .auth
        .sync_library(&state.store, None)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn disconnect_steam(state: State<'_, AppState>) -> Result<AuthCapabilities, String> {
    state.store.clear_auth_data().map_err(|e| e.to_string())?;
    state
        .auth
        .current_capabilities(&state.store)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn purge_all_auth_data(state: State<'_, AppState>) -> Result<AuthCapabilities, String> {
    state
        .auth
        .disconnect_and_purge(&state.store)
        .map_err(|e| e.to_string())?;
    state
        .auth
        .current_capabilities(&state.store)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.store.load_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    validate_interval_minutes(settings.scan_interval_minutes).map_err(|e| e.to_string())?;
    let mut sanitized = settings;
    if sanitized.operating_mode == ClaimMode::AutoClaim {
        sanitized.operating_mode = ClaimMode::AssistedClaim;
    }
    state
        .store
        .save_settings(&sanitized)
        .map_err(|e| e.to_string())?;
    AppState::apply_autostart(&app, sanitized.autostart_enabled);
    state.store.load_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_data(state: State<'_, AppState>, format: String) -> Result<ExportDataResult, String> {
    let export_dir = state.paths.data_dir.join("exports");
    std::fs::create_dir_all(&export_dir).map_err(|e| e.to_string())?;
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let (file_path, record_count) = match format.to_ascii_lowercase().as_str() {
        "json" => {
            let target = export_dir.join(format!("steamfreevault-offers-{stamp}.json"));
            let count = state
                .store
                .export_offers_json(&target)
                .map_err(|e| e.to_string())?;
            (target, count)
        }
        "csv" => {
            let target = export_dir.join(format!("steamfreevault-history-{stamp}.csv"));
            let count = state
                .store
                .export_history_csv(&target)
                .map_err(|e| e.to_string())?;
            (target, count)
        }
        other => return Err(format!("unsupported export format: {other}")),
    };

    let content = std::fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
    Ok(ExportDataResult {
        format,
        record_count,
        file_path: file_path.display().to_string(),
        content,
    })
}

#[tauri::command]
pub fn create_backup(state: State<'_, AppState>) -> Result<BackupResult, String> {
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let target = state
        .paths
        .backups_dir
        .join(format!("steamfreevault-backup-{stamp}.db"));
    state
        .store
        .create_backup(&target)
        .map_err(|e| e.to_string())?;
    Ok(BackupResult {
        file_path: target.display().to_string(),
        created_at: Utc::now().to_rfc3339(),
    })
}

#[tauri::command]
pub fn restore_backup(
    state: State<'_, AppState>,
    backup_path: String,
) -> Result<IntegrityCheckResult, String> {
    let trimmed = backup_path.trim();
    if trimmed.is_empty() || trimmed.contains("..") {
        return Err("invalid backup file path".to_string());
    }
    let src = PathBuf::from(trimmed);
    VaultStore::restore_backup_into(&src, &state.paths.db_path).map_err(|e| e.to_string())?;
    check_db_integrity(state)
}

#[tauri::command]
pub fn check_db_integrity(state: State<'_, AppState>) -> Result<IntegrityCheckResult, String> {
    let status = state.store.check_integrity().map_err(|e| e.to_string())?;
    let schema_version = state.store.schema_version().map_err(|e| e.to_string())?;
    Ok(IntegrityCheckResult {
        ok: status.eq_ignore_ascii_case("ok"),
        status,
        schema_version,
    })
}

#[tauri::command]
pub fn open_verified_url(app: AppHandle, url: String) -> Result<String, String> {
    let validated = validate_external_url(&url).map_err(|e| e.to_string())?;
    app.opener()
        .open_url(&validated, None::<&str>)
        .map_err(|e| e.to_string())?;
    Ok(validated)
}

#[tauri::command]
pub async fn check_for_updates(state: State<'_, AppState>) -> Result<UpdateCheckResult, String> {
    if is_linux_package_install() {
        let mut res =
            check_github_release(state.auth.http_client(), None, env!("CARGO_PKG_VERSION")).await?;
        if res.update_available {
            res.release_url =
                Some("https://github.com/mertgoevse-wq/SteamFreeVault/releases".to_string());
        }
        return Ok(res);
    }

    check_github_release(state.auth.http_client(), None, env!("CARGO_PKG_VERSION")).await
}

#[tauri::command]
pub fn reset_application(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    state
        .auth
        .disconnect_and_purge(&state.store)
        .map_err(|e| e.to_string())?;
    state.store.reset_all_data().map_err(|e| e.to_string())?;
    AppState::apply_autostart(&app, false);
    let registry = state.build_registry()?;
    registry
        .sync_provider_metadata(&state.store)
        .map_err(|e| e.to_string())?;
    state.store.load_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn complete_onboarding(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let mut settings = state.store.load_settings().map_err(|e| e.to_string())?;
    settings.onboarding_completed = true;
    state
        .store
        .save_settings(&settings)
        .map_err(|e| e.to_string())?;
    Ok(settings)
}
