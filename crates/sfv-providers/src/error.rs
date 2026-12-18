use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("http request error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("provider rate limited (retry after {retry_after_secs}s)")]
    RateLimited { retry_after_secs: u64 },

    #[error("unexpected response status {status}: {message}")]
    UnexpectedStatus { status: u16, message: String },

    #[error("response body exceeded {limit_bytes} byte limit")]
    ResponseTooLarge { limit_bytes: usize },

    #[error("failed to parse provider payload: {0}")]
    Parse(String),

    #[error("provider operation is unsupported: {store_id:?}/{capability:?}")]
    Unsupported {
        store_id: sfv_core::StoreId,
        capability: crate::Capability,
    },

    #[error("provider is not configured")]
    NotConfigured,

    #[error("core error: {0}")]
    Core(#[from] sfv_core::CoreError),

    #[error("storage error: {0}")]
    Storage(#[from] sfv_storage::StorageError),
}
