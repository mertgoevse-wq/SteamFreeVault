use sfv_core::OfferStatus;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClaimError {
    #[error("claim rejected ({status:?}): {reason}")]
    Rejected { status: OfferStatus, reason: String },

    #[error("auto-claim mode is unsupported (AUTO_CLAIM_UNSUPPORTED): Valve provides no authorized third-party store license API")]
    AutoClaimUnsupported,

    #[error("claim queue is paused")]
    QueuePaused,

    #[error("offer or queue item not found: {0}")]
    NotFound(String),

    #[error("failed to open store URL: {0}")]
    OpenActionFailed(String),

    #[error("core validation error: {0}")]
    Core(#[from] sfv_core::CoreError),

    #[error("storage error: {0}")]
    Storage(#[from] sfv_storage::StorageError),

    #[error("provider error: {0}")]
    Provider(#[from] sfv_providers::ProviderError),

    #[error("authentication error: {0}")]
    Auth(#[from] sfv_auth::AuthError),
}
