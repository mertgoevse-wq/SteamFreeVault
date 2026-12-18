use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::error::AuthError;

const SERVICE_NAME: &str = "SteamFreeVault";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SecretKey {
    SteamWebApiKey,
    ItadApiKey,
    AccountToken {
        store_id: String,
        account_id: String,
    },
}

impl SecretKey {
    #[must_use]
    pub fn account_token(store_id: impl Into<String>, account_id: impl Into<String>) -> Self {
        Self::AccountToken {
            store_id: store_id.into().trim().to_ascii_lowercase(),
            account_id: account_id.into().trim().to_string(),
        }
    }

    #[must_use]
    pub fn entry_name(&self) -> String {
        match self {
            Self::SteamWebApiKey => "steam_web_api_key".to_string(),
            Self::ItadApiKey => "itad_api_key".to_string(),
            Self::AccountToken {
                store_id,
                account_id,
            } => format!("account_{store_id}_{account_id}"),
        }
    }

    #[must_use]
    pub fn env_var_name(&self) -> String {
        match self {
            Self::SteamWebApiKey => "SFV_STEAM_API_KEY".to_string(),
            Self::ItadApiKey => "SFV_ITAD_API_KEY".to_string(),
            Self::AccountToken {
                store_id,
                account_id,
            } => {
                let sanitize = |s: &str| -> String {
                    s.chars()
                        .map(|c| {
                            if c.is_ascii_alphanumeric() {
                                c.to_ascii_uppercase()
                            } else {
                                '_'
                            }
                        })
                        .collect()
                };
                format!(
                    "AURORA_TOKEN_{}_{}",
                    sanitize(store_id),
                    sanitize(account_id)
                )
            }
        }
    }
}

pub trait SecretStore: Send + Sync + std::fmt::Debug {
    fn backend_name(&self) -> &'static str;
    fn is_persistent(&self) -> bool;
    fn get_secret(&self, key: SecretKey) -> Result<Option<String>, AuthError>;
    fn set_secret(&self, key: SecretKey, value: &str) -> Result<(), AuthError>;
    fn delete_secret(&self, key: SecretKey) -> Result<(), AuthError>;
}

#[derive(Debug, Default)]
pub struct OsKeyringVault;

impl SecretStore for OsKeyringVault {
    fn backend_name(&self) -> &'static str {
        #[cfg(target_os = "windows")]
        {
            "WINDOWS_CREDENTIAL_MANAGER"
        }
        #[cfg(target_os = "macos")]
        {
            "MACOS_KEYCHAIN"
        }
        #[cfg(target_os = "linux")]
        {
            "LINUX_SECRET_SERVICE"
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            "OS_KEYRING"
        }
    }

    fn is_persistent(&self) -> bool {
        true
    }

    fn get_secret(&self, key: SecretKey) -> Result<Option<String>, AuthError> {
        let entry = keyring::Entry::new(SERVICE_NAME, &key.entry_name())
            .map_err(|e| AuthError::Vault(e.to_string()))?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(AuthError::Vault(err.to_string())),
        }
    }

    fn set_secret(&self, key: SecretKey, value: &str) -> Result<(), AuthError> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return self.delete_secret(key);
        }
        let entry = keyring::Entry::new(SERVICE_NAME, &key.entry_name())
            .map_err(|e| AuthError::Vault(e.to_string()))?;
        entry
            .set_password(trimmed)
            .map_err(|e| AuthError::Vault(e.to_string()))
    }

    fn delete_secret(&self, key: SecretKey) -> Result<(), AuthError> {
        let entry = keyring::Entry::new(SERVICE_NAME, &key.entry_name())
            .map_err(|e| AuthError::Vault(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(AuthError::Vault(err.to_string())),
        }
    }
}

/// Headless fallback reading explicit environment variables without writing plaintext disk secrets.
#[derive(Debug, Default)]
pub struct HeadlessEnvVault {
    ephemeral: Mutex<HashMap<SecretKey, String>>,
}

impl SecretStore for HeadlessEnvVault {
    fn backend_name(&self) -> &'static str {
        "HEADLESS_ENV_NO_PLAINTEXT_DISK"
    }

    fn is_persistent(&self) -> bool {
        false
    }

    fn get_secret(&self, key: SecretKey) -> Result<Option<String>, AuthError> {
        if let Ok(env_val) = std::env::var(key.env_var_name()) {
            let trimmed = env_val.trim().to_string();
            if !trimmed.is_empty() {
                return Ok(Some(trimmed));
            }
        }
        let guard = self
            .ephemeral
            .lock()
            .map_err(|_| AuthError::Vault("vault mutex poisoned".to_string()))?;
        Ok(guard.get(&key).cloned())
    }

    fn set_secret(&self, key: SecretKey, value: &str) -> Result<(), AuthError> {
        let mut guard = self
            .ephemeral
            .lock()
            .map_err(|_| AuthError::Vault("vault mutex poisoned".to_string()))?;
        guard.insert(key, value.trim().to_string());
        Ok(())
    }

    fn delete_secret(&self, key: SecretKey) -> Result<(), AuthError> {
        let mut guard = self
            .ephemeral
            .lock()
            .map_err(|_| AuthError::Vault("vault mutex poisoned".to_string()))?;
        guard.remove(&key);
        Ok(())
    }
}

/// In-memory store for deterministic automated tests.
#[derive(Debug, Default, Clone)]
pub struct InMemorySecretStore {
    inner: Arc<Mutex<HashMap<SecretKey, String>>>,
}

impl SecretStore for InMemorySecretStore {
    fn backend_name(&self) -> &'static str {
        "IN_MEMORY_TEST_VAULT"
    }

    fn is_persistent(&self) -> bool {
        false
    }

    fn get_secret(&self, key: SecretKey) -> Result<Option<String>, AuthError> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| AuthError::Vault("test vault mutex poisoned".to_string()))?;
        Ok(guard.get(&key).cloned())
    }

    fn set_secret(&self, key: SecretKey, value: &str) -> Result<(), AuthError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AuthError::Vault("test vault mutex poisoned".to_string()))?;
        if value.trim().is_empty() {
            guard.remove(&key);
        } else {
            guard.insert(key, value.trim().to_string());
        }
        Ok(())
    }

    fn delete_secret(&self, key: SecretKey) -> Result<(), AuthError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AuthError::Vault("test vault mutex poisoned".to_string()))?;
        guard.remove(&key);
        Ok(())
    }
}

/// Selects OS keyring when accessible, falling back to non-persistent env vault on headless systems.
#[must_use]
pub fn default_secret_store() -> Arc<dyn SecretStore> {
    let os_vault = OsKeyringVault;
    if os_vault.get_secret(SecretKey::SteamWebApiKey).is_ok() {
        Arc::new(os_vault)
    } else {
        Arc::new(HeadlessEnvVault::default())
    }
}
