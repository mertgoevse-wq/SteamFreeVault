use thiserror::Error;

pub mod lock;
pub mod notify;
pub mod runner;

#[derive(Debug, Error)]
pub enum SchedulerError {
    #[error("scan lock is already held by another process: {0}")]
    LockHeld(String),

    #[error(
        "unsupported scan interval {0} minutes (allowed: 15, 30, 60, 120, 240, 360, 720, 1440)"
    )]
    InvalidInterval(u32),

    #[error("invalid quiet hours window '{start}' - '{end}'")]
    InvalidQuietHours { start: String, end: String },

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("storage error: {0}")]
    Storage(#[from] sfv_storage::StorageError),

    #[error("provider error: {0}")]
    Provider(#[from] sfv_providers::ProviderError),
}

pub use lock::ScanLock;
pub use notify::{
    is_in_quiet_hours, parse_hh_mm, DispatchedNotification, NotificationDispatcher,
    NotificationEvent, NotificationPriority, NotificationSink, ALL_NOTIFICATION_CATEGORIES,
};
pub use runner::{
    compute_error_backoff, compute_jitter_secs, should_run_missed_interval,
    validate_interval_minutes, ScanCycleReport, SchedulerConfig, SchedulerRunner,
    DEFAULT_INTERVAL_MINUTES, SUPPORTED_INTERVAL_MINUTES,
};
