use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),

    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),

    #[error("database integrity verification failed: {0}")]
    IntegrityFailed(String),

    #[error("record not found: {0}")]
    NotFound(String),

    #[error("invalid storage input: {0}")]
    InvalidInput(String),
}
