use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("invalid Steam OpenID callback: {0}")]
    InvalidOpenIdCallback(String),

    #[error("Steam OpenID server verification failed")]
    OpenIdVerificationFailed,

    #[error("CSRF nonce mismatch during OpenID callback")]
    CsrfNonceMismatch,

    #[error("credential vault error: {0}")]
    Vault(String),

    #[error("persistent credential storage is unavailable on this headless host without plaintext fallback")]
    VaultUnavailable,

    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("storage error: {0}")]
    Storage(#[from] sfv_storage::StorageError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("authentication timed out waiting for browser sign-in")]
    Timeout,
}
