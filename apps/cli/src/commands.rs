use std::sync::Arc;

use chrono::{Local, Utc};
use sfv_auth::{default_secret_store, AuthError, AuthService, SecretKey, SecretStore};
use sfv_claims::{ClaimError, ClaimQueueManager, ClaimSentinel, DryRunClaimProvider};
use sfv_core::logging::init_logging;
use sfv_core::paths::AppPaths;
use sfv_core::{AppSettings, ClaimMode, CoreError, OfferCategory, OfferStatus};
use sfv_providers::{ProviderError, ProviderRegistry};
use sfv_scheduler::{
    parse_hh_mm, validate_interval_minutes, NotificationDispatcher, ScanLock, SchedulerConfig,
    SchedulerError, SchedulerRunner,
};
use sfv_storage::{OfferFilter, StorageError, VaultStore};
use thiserror::Error;
use tokio::sync::watch;

use crate::aurora_commands::{
    build_sentinel_input_for_offer, handle_accounts, handle_backlog, handle_bundles,
    handle_discover, handle_dlc, handle_duplicates, handle_hardware, handle_health, handle_library,
    handle_wishlist,
};
use crate::cli::{
    BackupArgs, ClaimArgs, Cli, Commands, ConfigAction, ConfigArgs, DaemonArgs, ExportArgs,
    ExportFormat, HistoryArgs, OfferTypeArg, OffersArgs, ProvidersAction, ProvidersArgs,
    RestoreArgs, ScanArgs,
};
use crate::output::{
    print_doctor_text, print_history_text, print_json, print_offers_text, print_providers_text,
    print_scan_cycle_report, print_settings_text, print_status_text, DoctorOutput, DryRunOutput,
    DryRunSkipped, FileActionOutput, PathsOutput, ProviderCheckEntry, ScanOutput, StatusOutput,
    VersionOutput,
};

#[derive(Debug, Error)]
pub enum CliError {
    #[error("{0}")]
    Usage(String),

    #[error("{0}")]
    StorageConfig(String),

    #[error("{0}")]
    ProviderNetwork(String),

    #[error("{0}")]
    ClaimAuthBlocked(String),

    #[error("{0}")]
    LockHeld(String),
}

impl CliError {
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => 2,
            Self::StorageConfig(_) => 3,
            Self::ProviderNetwork(_) => 4,
            Self::ClaimAuthBlocked(_) => 5,
            Self::LockHeld(_) => 6,
        }
    }
}

impl From<CoreError> for CliError {
    fn from(err: CoreError) -> Self {
        Self::StorageConfig(err.to_string())
    }
}

impl From<StorageError> for CliError {
    fn from(err: StorageError) -> Self {
        Self::StorageConfig(err.to_string())
    }
}

impl From<serde_json::Error> for CliError {
    fn from(err: serde_json::Error) -> Self {
        Self::StorageConfig(err.to_string())
    }
}

impl From<std::io::Error> for CliError {
    fn from(err: std::io::Error) -> Self {
        Self::StorageConfig(err.to_string())
    }
}

impl From<ProviderError> for CliError {
    fn from(err: ProviderError) -> Self {
        Self::ProviderNetwork(err.to_string())
    }
}

impl From<AuthError> for CliError {
    fn from(err: AuthError) -> Self {
        Self::ClaimAuthBlocked(err.to_string())
    }
}

impl From<ClaimError> for CliError {
    fn from(err: ClaimError) -> Self {
        match err {
            ClaimError::Storage(e) => Self::StorageConfig(e.to_string()),
            ClaimError::Core(e) => Self::StorageConfig(e.to_string()),
            ClaimError::Provider(e) => Self::ProviderNetwork(e.to_string()),
            other => Self::ClaimAuthBlocked(other.to_string()),
        }
    }
}

impl From<SchedulerError> for CliError {
    fn from(err: SchedulerError) -> Self {
        match err {
            SchedulerError::LockHeld(p) => Self::LockHeld(format!("scan lock held: {p}")),
            SchedulerError::Provider(e) => Self::ProviderNetwork(e.to_string()),
            other => Self::StorageConfig(other.to_string()),
        }
    }
}

pub async fn run(cli: Cli) -> Result<(), CliError> {
    if matches!(cli.command, Commands::Version) {
        return handle_version(cli.json);
    }

    let paths = AppPaths::resolve()?;
    init_logging(&paths.logs_dir, &cli.log_level)?;

    match cli.command {
        Commands::Version => handle_version(cli.json),
        Commands::Discover(args) => handle_discover(&paths, &args, cli.json).await,
        Commands::Library(args) => handle_library(&paths, &args, cli.json),
        Commands::Accounts(args) => handle_accounts(&paths, &args, cli.json),
        Commands::Scan(args) => handle_scan(&paths, &args, cli.json).await,
        Commands::Offers(args) => handle_offers(&paths, &args, cli.json),
        Commands::Wishlist(args) => handle_wishlist(&paths, &args, cli.json),
        Commands::Duplicates(args) => handle_duplicates(&paths, &args, cli.json),
        Commands::Dlc(args) => handle_dlc(&paths, &args, cli.json),
        Commands::Bundles => handle_bundles(&paths, cli.json),
        Commands::Hardware(args) => handle_hardware(&paths, &args, cli.json),
        Commands::Backlog(args) => handle_backlog(&paths, &args, cli.json),
        Commands::Health => handle_health(&paths, cli.json),
        Commands::Status => handle_status(&paths, cli.json),
        Commands::History(args) => handle_history(&paths, &args, cli.json),
        Commands::Providers(args) => handle_providers(&paths, &args, cli.json).await,
        Commands::Config(args) => handle_config(&paths, args, cli.json),
        Commands::Claim(args) => handle_claim(&paths, &args, cli.json).await,
        Commands::Daemon(args) => handle_daemon(&paths, &args).await,
        Commands::Export(args) => handle_export(&paths, &args, cli.json),
        Commands::Doctor => handle_doctor(&paths, cli.json),
        Commands::Backup(args) => handle_backup(&paths, &args, cli.json),
        Commands::Restore(args) => handle_restore(&paths, &args, cli.json),
    }
}

fn build_registry(
    vault: &Arc<dyn SecretStore>,
    settings: &AppSettings,
) -> Result<ProviderRegistry, CliError> {
    let itad_key = vault
        .get_secret(SecretKey::ItadApiKey)
        .map_err(|e| CliError::StorageConfig(e.to_string()))?;
    Ok(ProviderRegistry::build_shared(settings, itad_key)?)
}

fn handle_version(json: bool) -> Result<(), CliError> {
    let out = VersionOutput {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        auto_claim_supported: false,
    };
    if json {
        print_json(&out)?;
    } else {
        println!(
            "{} {} ({}/{}) auto_claim_supported={}",
            out.name, out.version, out.os, out.arch, out.auto_claim_supported
        );
    }
    Ok(())
}

pub(crate) async fn handle_scan(
    paths: &AppPaths,
    args: &ScanArgs,
    json: bool,
) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let vault = default_secret_store();
    let settings = store.load_settings()?;
    let registry = build_registry(&vault, &settings)?;
    if let Some(provider_id) = &args.provider {
        let known = registry.provider_ids();
        if !known.contains(&provider_id.as_str()) {
            return Err(CliError::Usage(format!(
                "unknown provider '{provider_id}' (expected one of: {})",
                known.join(", ")
            )));
        }
    }

    let _lock = ScanLock::try_acquire(&paths.scan_lock_path)?;

    let summary = registry
        .run_scan(
            &store,
            &settings.region_code,
            true,
            args.provider.as_deref(),
        )
        .await?;

    let mut sched = store.load_scheduler_state()?;
    sched.last_scan_at = Some(summary.scanned_at);
    sched.last_error = if summary.providers_failed > 0 && summary.providers_succeeded == 0 {
        Some(summary.errors.join("; "))
    } else {
        None
    };
    store.save_scheduler_state(&sched)?;

    let notifications = if args.notify {
        let active = store.list_offers(&OfferFilter::default())?;
        NotificationDispatcher::default().dispatch_offers(
            &store,
            &settings,
            &active,
            Utc::now(),
            Local::now().time(),
        )?
    } else {
        Vec::new()
    };

    let all_failed = summary.providers_failed > 0 && summary.providers_succeeded == 0;
    let out = ScanOutput {
        summary,
        notifications,
    };

    if json {
        print_json(&out)?;
    } else {
        println!(
            "Scan complete: succeeded={} failed={} fetched={} inserted={} updated={} expired={} notifications={}",
            out.summary.providers_succeeded,
            out.summary.providers_failed,
            out.summary.total_fetched,
            out.summary.inserted,
            out.summary.updated,
            out.summary.expired_marked,
            out.notifications.len()
        );
    }

    if all_failed {
        return Err(CliError::ProviderNetwork(out.summary.errors.join("; ")));
    }
    Ok(())
}

fn handle_offers(paths: &AppPaths, args: &OffersArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let (category, include_excluded_defaults) = match args.offer_type {
        OfferTypeArg::FreeToKeep => (Some(OfferCategory::FreeToKeep), false),
        OfferTypeArg::Dlc => (Some(OfferCategory::FreeDlc), false),
        OfferTypeArg::FreeToPlay => (Some(OfferCategory::FreeToPlay), false),
        OfferTypeArg::Bundle => (Some(OfferCategory::FreeBundle), false),
        OfferTypeArg::Soundtrack => (Some(OfferCategory::FreeSoundtrack), false),
        OfferTypeArg::All => (None, false),
    };

    let status = match &args.status {
        Some(raw) => Some(parse_offer_status(raw)?),
        None => None,
    };

    let offers = store.list_offers(&OfferFilter {
        category,
        status,
        include_excluded_defaults,
        ..OfferFilter::default()
    })?;

    if json {
        print_json(&offers)?;
    } else {
        print_offers_text(&offers);
    }
    Ok(())
}

fn handle_status(paths: &AppPaths, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let vault = default_secret_store();
    let auth = AuthService::new(vault)?;
    let settings = store.load_settings()?;
    let out = StatusOutput {
        data_dir: paths.data_dir.display().to_string(),
        is_portable: paths.is_portable,
        operating_mode: format!("{:?}", settings.operating_mode),
        scan_interval_minutes: settings.scan_interval_minutes,
        statistics: store.compute_statistics()?,
        auth: auth.current_capabilities(&store)?,
        scheduler: store.load_scheduler_state()?,
    };
    if json {
        print_json(&out)?;
    } else {
        print_status_text(&out);
    }
    Ok(())
}

fn handle_history(paths: &AppPaths, args: &HistoryArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let history = store.list_claim_history(args.limit, false)?;
    if json {
        print_json(&history)?;
    } else {
        print_history_text(&history);
    }
    Ok(())
}

async fn handle_providers(
    paths: &AppPaths,
    args: &ProvidersArgs,
    json: bool,
) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let vault = default_secret_store();
    let settings = store.load_settings()?;
    let registry = build_registry(&vault, &settings)?;
    registry.sync_provider_metadata(&store)?;
    let providers = store.list_providers()?;

    match args.action {
        ProvidersAction::List => {
            if json {
                print_json(&providers)?;
            } else {
                print_providers_text(&providers);
            }
            Ok(())
        }
        ProvidersAction::Check => {
            let mut results = Vec::with_capacity(providers.len());
            let mut any_failed = false;

            for p in providers {
                if !p.configured {
                    results.push(ProviderCheckEntry {
                        provider_id: p.provider_id,
                        display_name: p.display_name,
                        configured: false,
                        enabled: p.enabled,
                        report: None,
                        error: Some("Not configured".to_string()),
                    });
                    continue;
                }
                match registry
                    .check_provider_health(&p.provider_id, &settings.region_code)
                    .await
                {
                    Ok(report) => {
                        if !report.ok {
                            any_failed = true;
                        }
                        results.push(ProviderCheckEntry {
                            provider_id: p.provider_id,
                            display_name: p.display_name,
                            configured: true,
                            enabled: p.enabled,
                            report: Some(report.into()),
                            error: None,
                        });
                    }
                    Err(err) => {
                        any_failed = true;
                        results.push(ProviderCheckEntry {
                            provider_id: p.provider_id,
                            display_name: p.display_name,
                            configured: true,
                            enabled: p.enabled,
                            report: None,
                            error: Some(err.to_string()),
                        });
                    }
                }
            }

            if json {
                print_json(&results)?;
            } else {
                for r in &results {
                    match (&r.report, &r.error) {
                        (Some(rep), _) => {
                            println!(
                                "{}\tok={}\t{}ms\t{}",
                                r.provider_id, rep.ok, rep.latency_ms, rep.message
                            );
                        }
                        (None, Some(err)) => {
                            println!("{}\t{}", r.provider_id, err);
                        }
                        _ => {}
                    }
                }
            }

            if any_failed {
                return Err(CliError::ProviderNetwork(
                    "one or more provider checks failed".to_string(),
                ));
            }
            Ok(())
        }
    }
}

fn handle_config(paths: &AppPaths, args: ConfigArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    match args.action {
        ConfigAction::Show => {
            let settings = store.load_settings()?;
            if json {
                print_json(&settings)?;
            } else {
                print_settings_text(&settings);
            }
            Ok(())
        }
        ConfigAction::Path => {
            let out = PathsOutput::from(paths);
            if json {
                print_json(&out)?;
            } else {
                println!("data_dir={}", out.data_dir);
                println!("config_dir={}", out.config_dir);
                println!("logs_dir={}", out.logs_dir);
                println!("backups_dir={}", out.backups_dir);
                println!("db_path={}", out.db_path);
                println!("scan_lock_path={}", out.scan_lock_path);
                println!("is_portable={}", out.is_portable);
            }
            Ok(())
        }
        ConfigAction::Set { key, value } => {
            let mut settings = store.load_settings()?;
            apply_config_update(&mut settings, &key, &value)?;
            let settings = settings.sanitized()?;
            store.save_settings(&settings)?;
            if json {
                print_json(&settings)?;
            } else {
                println!("Updated {key}={value}");
            }
            Ok(())
        }
    }
}

fn apply_config_update(settings: &mut AppSettings, key: &str, value: &str) -> Result<(), CliError> {
    match key {
        "operating_mode" => match value.to_ascii_lowercase().as_str() {
            "monitoring" => settings.operating_mode = ClaimMode::Monitoring,
            "assisted_claim" | "assisted-claim" => {
                settings.operating_mode = ClaimMode::AssistedClaim;
            }
            "auto_claim" | "auto-claim" => {
                return Err(CliError::ClaimAuthBlocked(
                    "AUTO_CLAIM_UNSUPPORTED: Valve provides no authorized auto-claim API"
                        .to_string(),
                ));
            }
            other => {
                return Err(CliError::StorageConfig(format!(
                    "invalid operating_mode '{other}'"
                )));
            }
        },
        "scan_interval_minutes" => {
            let parsed: u32 = value
                .parse()
                .map_err(|_| CliError::StorageConfig(format!("invalid integer '{value}'")))?;
            settings.scan_interval_minutes = validate_interval_minutes(parsed)?;
        }
        "region_code" => {
            let code = value.trim().to_ascii_uppercase();
            if code.len() != 2 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
                return Err(CliError::StorageConfig(
                    "region_code must be a 2-letter ISO code".to_string(),
                ));
            }
            settings.region_code = code;
        }
        "language" => {
            let lang = value.trim().to_ascii_lowercase();
            if lang != "en" && lang != "de" {
                return Err(CliError::StorageConfig(
                    "language must be 'en' or 'de'".to_string(),
                ));
            }
            settings.language = lang;
        }
        "theme" => {
            let theme = value.trim().to_ascii_lowercase();
            if !sfv_core::SUPPORTED_THEMES.contains(&theme.as_str()) {
                return Err(CliError::StorageConfig(format!(
                    "theme must be one of: {}",
                    sfv_core::SUPPORTED_THEMES.join(", ")
                )));
            }
            settings.theme = theme;
        }
        "autostart_enabled" => settings.autostart_enabled = parse_bool(value)?,
        "background_mode_enabled" => settings.background_mode_enabled = parse_bool(value)?,
        "quiet_hours_enabled" => settings.quiet_hours_enabled = parse_bool(value)?,
        "notification_batching" => settings.notification_batching = parse_bool(value)?,
        "auto_check_updates" => settings.auto_check_updates = parse_bool(value)?,
        "onboarding_completed" => settings.onboarding_completed = parse_bool(value)?,
        "quiet_hours_start" => {
            let _ = parse_hh_mm(value)?;
            settings.quiet_hours_start = value.trim().to_string();
        }
        "quiet_hours_end" => {
            let _ = parse_hh_mm(value)?;
            settings.quiet_hours_end = value.trim().to_string();
        }
        "feed_urls" => {
            settings.feed_urls = split_list(value);
        }
        "gamerpower_platforms" => {
            settings.gamerpower_platforms = split_list(value);
        }
        other => {
            return Err(CliError::StorageConfig(format!(
                "unknown configuration key '{other}'"
            )));
        }
    }
    Ok(())
}

async fn handle_claim(paths: &AppPaths, args: &ClaimArgs, json: bool) -> Result<(), CliError> {
    if !args.dry_run {
        return Err(CliError::ClaimAuthBlocked(
            "AUTO_CLAIM_UNSUPPORTED: headless CLI supports --dry-run simulation only; use desktop Assisted Claim in browser".to_string(),
        ));
    }

    let store = VaultStore::open(&paths.db_path)?;
    let settings = store.load_settings()?;
    let manager = ClaimQueueManager::new(store.clone(), Arc::new(DryRunClaimProvider), 3);

    let mut results = Vec::new();
    let mut skipped = Vec::new();

    if let Some(offer_id) = &args.offer_id {
        let offer = store.get_offer(offer_id)?;
        let sentinel_in = build_sentinel_input_for_offer(
            &store,
            &offer,
            &settings.region_code,
            ClaimMode::AssistedClaim,
        )?;
        let report = ClaimSentinel::evaluate_and_persist(&store, &sentinel_in)?;
        if !report.passed {
            return Err(CliError::ClaimAuthBlocked(format!(
                "Claim Sentinel blocked offer '{}': {}",
                offer.id,
                report.blocking_reasons.join("; ")
            )));
        }
        manager.enqueue(&offer, ClaimMode::AssistedClaim)?;
        if let Some(res) = manager
            .step_next(ClaimMode::AssistedClaim, &settings.region_code)
            .await?
        {
            results.push(res);
        }
    } else {
        let active = store.list_offers(&OfferFilter::default())?;
        for offer in active {
            let sentinel_in = build_sentinel_input_for_offer(
                &store,
                &offer,
                &settings.region_code,
                ClaimMode::AssistedClaim,
            )?;
            let report = ClaimSentinel::evaluate_and_persist(&store, &sentinel_in)?;
            if !report.passed {
                skipped.push(DryRunSkipped {
                    offer_id: offer.id,
                    reason: format!("Claim Sentinel: {}", report.blocking_reasons.join("; ")),
                });
                continue;
            }
            match manager.enqueue(&offer, ClaimMode::AssistedClaim) {
                Ok(_) => {
                    if let Some(res) = manager
                        .step_next(ClaimMode::AssistedClaim, &settings.region_code)
                        .await?
                    {
                        results.push(res);
                    }
                }
                Err(err) => {
                    skipped.push(DryRunSkipped {
                        offer_id: offer.id,
                        reason: err.to_string(),
                    });
                }
            }
        }
    }

    let out = DryRunOutput {
        simulated: true,
        results,
        skipped,
    };
    if json {
        print_json(&out)?;
    } else {
        println!(
            "Dry-run simulation finished: simulated={} skipped={}",
            out.results.len(),
            out.skipped.len()
        );
        for res in &out.results {
            println!(
                "{}\t{:?}\tsimulated={}",
                res.offer_id, res.status, res.is_simulated
            );
        }
    }
    Ok(())
}

async fn handle_daemon(paths: &AppPaths, args: &DaemonArgs) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let settings = store.load_settings()?;
    let interval = validate_interval_minutes(
        args.interval_minutes
            .unwrap_or(settings.scan_interval_minutes),
    )?;
    let vault = default_secret_store();
    let registry = Arc::new(build_registry(&vault, &settings)?);

    let config = SchedulerConfig {
        interval_minutes: interval,
        ..SchedulerConfig::default()
    };
    let runner = SchedulerRunner::new(
        store,
        registry,
        paths.scan_lock_path.clone(),
        NotificationDispatcher::default(),
        config,
    );

    // Run one immediate check/report if due before entering the watch loop.
    let initial = runner.run_once().await?;
    print_scan_cycle_report(&initial);

    let (cancel_tx, cancel_rx) = watch::channel(false);
    let signal_task = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            // Best-effort cancellation notification when receiver already exited.
            let _ = cancel_tx.send(true);
        }
    });

    runner.run(cancel_rx).await?;
    signal_task.abort();
    Ok(())
}

fn handle_export(paths: &AppPaths, args: &ExportArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    match (&args.format, &args.output) {
        (ExportFormat::Json, Some(path)) => {
            let count = store.export_offers_json(path)?;
            print_file_action(path, Some(count), json)
        }
        (ExportFormat::Json, None) => {
            let (content, _) = store.export_offers_json_string()?;
            println!("{content}");
            Ok(())
        }
        (ExportFormat::Csv, Some(path)) => {
            let count = store.export_history_csv(path)?;
            print_file_action(path, Some(count), json)
        }
        (ExportFormat::Csv, None) => {
            let (content, _) = store.export_history_csv_string()?;
            print!("{content}");
            Ok(())
        }
    }
}

fn handle_doctor(paths: &AppPaths, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let db_integrity = store.check_integrity()?;
    let integrity_report = store.check_integrity_report()?;
    let schema_version = integrity_report.schema_version;
    let vault = default_secret_store();
    let settings = store.load_settings()?;
    let registry = build_registry(&vault, &settings)?;
    registry.sync_provider_metadata(&store)?;
    let provider_count = store.list_providers()?.len();

    let scan_lock_held = match ScanLock::try_acquire(&paths.scan_lock_path) {
        Ok(lock) => {
            drop(lock);
            false
        }
        Err(SchedulerError::LockHeld(_)) => true,
        Err(err) => return Err(err.into()),
    };

    let out = DoctorOutput {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        data_dir: paths.data_dir.display().to_string(),
        db_path: paths.db_path.display().to_string(),
        is_portable: paths.is_portable,
        db_integrity,
        foreign_key_violations: integrity_report.foreign_key_violations,
        schema_version,
        scan_lock_held,
        secret_backend: vault.backend_name(),
        secret_backend_persistent: vault.is_persistent(),
        auto_claim_supported: false,
        provider_count,
    };

    if json {
        print_json(&out)?;
    } else {
        print_doctor_text(&out);
    }
    Ok(())
}

fn handle_backup(paths: &AppPaths, args: &BackupArgs, json: bool) -> Result<(), CliError> {
    let store = VaultStore::open(&paths.db_path)?;
    let target = args.output.clone().unwrap_or_else(|| {
        paths.backups_dir.join(format!(
            "steamfreevault-backup-{}.db",
            Utc::now().format("%Y%m%dT%H%M%SZ")
        ))
    });
    store.create_backup(&target)?;
    print_file_action(&target, None, json)
}

fn handle_restore(paths: &AppPaths, args: &RestoreArgs, json: bool) -> Result<(), CliError> {
    for suffix in ["-wal", "-shm"] {
        let sidecar = std::path::PathBuf::from(format!("{}{}", paths.db_path.display(), suffix));
        if sidecar.exists() {
            // Remove stale WAL/SHM sidecar files before replacing the SQLite file.
            let _ = std::fs::remove_file(sidecar);
        }
    }
    VaultStore::restore_backup_into(&args.path, &paths.db_path)?;
    let reopened = VaultStore::open(&paths.db_path)?;
    let _integrity = reopened.check_integrity()?;
    print_file_action(&paths.db_path, None, json)
}

fn print_file_action(
    path: &std::path::Path,
    count: Option<usize>,
    json: bool,
) -> Result<(), CliError> {
    let out = FileActionOutput {
        ok: true,
        path: path.display().to_string(),
        count,
    };
    if json {
        print_json(&out)?;
    } else if let Some(n) = count {
        println!("Wrote {n} records to {}", out.path);
    } else {
        println!("Completed: {}", out.path);
    }
    Ok(())
}

fn parse_bool(raw: &str) -> Result<bool, CliError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        other => Err(CliError::StorageConfig(format!(
            "expected boolean true/false, got '{other}'"
        ))),
    }
}

/// Splits a comma-separated settings value into trimmed, non-empty entries.
///
/// Semantic validation (feed URL guard, platform whitelist) stays in
/// [`sfv_core::AppSettings::sanitized`], which both the CLI and the desktop app call
/// before persisting settings.
fn split_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_offer_status(raw: &str) -> Result<OfferStatus, CliError> {
    let norm = raw.trim().to_ascii_uppercase().replace('-', "_");
    match norm.as_str() {
        "NEW" => Ok(OfferStatus::New),
        "AVAILABLE" => Ok(OfferStatus::Available),
        "PENDING" => Ok(OfferStatus::Pending),
        "CLAIMED" => Ok(OfferStatus::Claimed),
        "ALREADY_OWNED" => Ok(OfferStatus::AlreadyOwned),
        "BASE_GAME_REQUIRED" => Ok(OfferStatus::BaseGameRequired),
        "REGION_UNAVAILABLE" => Ok(OfferStatus::RegionUnavailable),
        "AUTH_REQUIRED" => Ok(OfferStatus::AuthRequired),
        "RATE_LIMITED" => Ok(OfferStatus::RateLimited),
        "EXPIRED" => Ok(OfferStatus::Expired),
        "FAILED" => Ok(OfferStatus::Failed),
        "UNVERIFIED" => Ok(OfferStatus::Unverified),
        "SKIPPED" => Ok(OfferStatus::Skipped),
        "MANUAL_ACTION_REQUIRED" => Ok(OfferStatus::ManualActionRequired),
        "PROVIDER_UNAVAILABLE" => Ok(OfferStatus::ProviderUnavailable),
        "AUTO_CLAIM_UNSUPPORTED" => Ok(OfferStatus::AutoClaimUnsupported),
        _ => Err(CliError::Usage(format!("unknown offer status '{raw}'"))),
    }
}
