use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use rand::RngExt;
use sfv_providers::{ProviderRegistry, ScanSummary};
use sfv_storage::{OfferFilter, VaultStore};
use tokio::sync::watch;

use crate::lock::ScanLock;
use crate::notify::NotificationDispatcher;
use crate::SchedulerError;

/// Re-exported from `sfv-core` so settings validation and the scheduler cannot drift apart.
pub const SUPPORTED_INTERVAL_MINUTES: [u32; 8] = sfv_core::SUPPORTED_SCAN_INTERVAL_MINUTES;
pub const DEFAULT_INTERVAL_MINUTES: u32 = 120;

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub interval_minutes: u32,
    pub max_jitter_secs: u64,
    pub error_backoff_base_secs: u64,
    pub error_backoff_max_secs: u64,
    pub standby_poll_secs: u64,
    pub verify_with_steam_store: bool,
    pub notify_on_scan: bool,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            interval_minutes: DEFAULT_INTERVAL_MINUTES,
            max_jitter_secs: 120,
            error_backoff_base_secs: 30,
            error_backoff_max_secs: 1800,
            standby_poll_secs: 30,
            verify_with_steam_store: true,
            notify_on_scan: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScanCycleReport {
    pub acquired_lock: bool,
    pub scan_summary: Option<ScanSummary>,
    pub notifications_sent: usize,
    pub error: Option<String>,
}

pub fn validate_interval_minutes(minutes: u32) -> Result<u32, SchedulerError> {
    if SUPPORTED_INTERVAL_MINUTES.contains(&minutes) {
        Ok(minutes)
    } else {
        Err(SchedulerError::InvalidInterval(minutes))
    }
}

/// Checks wall-clock elapsed time since the last scan to catch up after system standby/resume.
#[must_use]
pub fn should_run_missed_interval(
    last_scan_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    interval_minutes: u32,
) -> bool {
    let Some(last) = last_scan_at else {
        return true;
    };
    now.signed_duration_since(last) >= chrono::Duration::minutes(i64::from(interval_minutes))
}

#[must_use]
pub fn compute_error_backoff(consecutive_errors: u32, base_secs: u64, max_secs: u64) -> Duration {
    if consecutive_errors == 0 {
        return Duration::from_secs(0);
    }
    let shift = consecutive_errors.saturating_sub(1).min(10);
    let secs = base_secs.saturating_mul(1u64 << shift).min(max_secs);
    Duration::from_secs(secs)
}

#[must_use]
pub fn compute_jitter_secs(max_jitter_secs: u64) -> u64 {
    if max_jitter_secs == 0 {
        return 0;
    }
    rand::rng().random_range(0..=max_jitter_secs)
}

#[derive(Debug, Clone)]
pub struct SchedulerRunner {
    store: VaultStore,
    registry: Arc<ProviderRegistry>,
    lock_path: PathBuf,
    dispatcher: NotificationDispatcher,
    config: SchedulerConfig,
}

impl SchedulerRunner {
    #[must_use]
    pub fn new(
        store: VaultStore,
        registry: Arc<ProviderRegistry>,
        lock_path: PathBuf,
        dispatcher: NotificationDispatcher,
        config: SchedulerConfig,
    ) -> Self {
        Self {
            store,
            registry,
            lock_path,
            dispatcher,
            config,
        }
    }

    pub async fn run_once(&self) -> Result<ScanCycleReport, SchedulerError> {
        let _lock = match ScanLock::try_acquire(&self.lock_path) {
            Ok(lock) => lock,
            Err(SchedulerError::LockHeld(path)) => {
                tracing::info!(lock_path = %path, "skipping scheduled scan because another process holds scan.lock");
                return Ok(ScanCycleReport {
                    acquired_lock: false,
                    scan_summary: None,
                    notifications_sent: 0,
                    error: Some("scan lock held by another process".to_string()),
                });
            }
            Err(err) => return Err(err),
        };

        let settings = self.store.load_settings()?;
        let summary = self
            .registry
            .run_scan(
                &self.store,
                &settings.region_code,
                self.config.verify_with_steam_store,
                None,
            )
            .await?;

        let now = Utc::now();
        let jitter_secs = compute_jitter_secs(self.config.max_jitter_secs);
        let next_at = now
            + chrono::Duration::minutes(i64::from(self.config.interval_minutes))
            + chrono::Duration::seconds(jitter_secs as i64);

        let all_failed = summary.providers_failed > 0 && summary.providers_succeeded == 0;
        let last_error = if all_failed {
            Some(summary.errors.join("; "))
        } else {
            None
        };

        let mut sched_state = self.store.load_scheduler_state()?;
        sched_state.last_scan_at = Some(now);
        sched_state.next_scan_at = Some(next_at);
        sched_state.last_error.clone_from(&last_error);
        self.store.save_scheduler_state(&sched_state)?;

        let mut notifications_sent = 0usize;
        if self.config.notify_on_scan {
            let offers = self.store.list_offers(&OfferFilter::default())?;
            let dispatched = self.dispatcher.dispatch_offers(
                &self.store,
                &settings,
                &offers,
                now,
                chrono::Local::now().time(),
            )?;
            notifications_sent = dispatched.len();
        }

        Ok(ScanCycleReport {
            acquired_lock: true,
            scan_summary: Some(summary),
            notifications_sent,
            error: last_error,
        })
    }

    /// Runs the sleep-driven interval loop with standby catch-up, jitter, error backoff, and cancellation.
    pub async fn run(&self, mut cancel_rx: watch::Receiver<bool>) -> Result<(), SchedulerError> {
        validate_interval_minutes(self.config.interval_minutes)?;
        let mut consecutive_errors: u32 = 0;
        let mut next_retry_at: Option<DateTime<Utc>> = None;

        loop {
            if *cancel_rx.borrow() {
                break;
            }

            let now = Utc::now();
            let state = self.store.load_scheduler_state()?;
            let due_for_retry = next_retry_at.is_some_and(|retry| now >= retry);
            let jitter_pending = state.next_scan_at.is_some_and(|next_at| {
                now < next_at && (next_at - now).num_seconds() <= self.config.max_jitter_secs as i64
            });
            let due_for_interval = consecutive_errors == 0
                && !state.is_paused
                && !jitter_pending
                && should_run_missed_interval(
                    state.last_scan_at,
                    now,
                    self.config.interval_minutes,
                );

            if due_for_retry || due_for_interval {
                match self.run_once().await {
                    Ok(report) if report.error.is_none() => {
                        consecutive_errors = 0;
                        next_retry_at = None;
                    }
                    Ok(report) => {
                        consecutive_errors = consecutive_errors.saturating_add(1);
                        let backoff = compute_error_backoff(
                            consecutive_errors,
                            self.config.error_backoff_base_secs,
                            self.config.error_backoff_max_secs,
                        );
                        next_retry_at =
                            Some(Utc::now() + chrono::Duration::seconds(backoff.as_secs() as i64));
                        tracing::warn!(
                            consecutive_errors,
                            error = ?report.error,
                            "scheduled scan completed with errors; backing off"
                        );
                    }
                    Err(err) => {
                        consecutive_errors = consecutive_errors.saturating_add(1);
                        let backoff = compute_error_backoff(
                            consecutive_errors,
                            self.config.error_backoff_base_secs,
                            self.config.error_backoff_max_secs,
                        );
                        next_retry_at =
                            Some(Utc::now() + chrono::Duration::seconds(backoff.as_secs() as i64));
                        tracing::warn!(consecutive_errors, "scheduled scan failed: {err}");
                    }
                }
            }

            let sleep_secs = self.config.standby_poll_secs.max(1);
            tokio::select! {
                changed = cancel_rx.changed() => {
                    if changed.is_err() || *cancel_rx.borrow() {
                        break;
                    }
                }
                () = tokio::time::sleep(Duration::from_secs(sleep_secs)) => {}
            }
        }

        Ok(())
    }
}
