use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid or blocked external url: {0}")]
    InvalidExternalUrl(String),

    #[error("failed to resolve application directories: {0}")]
    DirectoryResolution(String),

    #[error("failed to initialize logging: {0}")]
    LoggingInit(String),

    #[error("invalid configuration value for {key}: {reason}")]
    InvalidConfig { key: String, reason: String },
}
