use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use sfv_core::AuthCapabilities;
use sfv_storage::VaultStore;

use crate::error::AuthError;
use crate::steam_api::{fetch_owned_games, fetch_persona_name};
use crate::vault::{SecretKey, SecretStore};

#[derive(Clone)]
pub struct AuthService {
    client: Client,
    vault: Arc<dyn SecretStore>,
}

impl std::fmt::Debug for AuthService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthService")
            .field("vault", &self.vault.backend_name())
            .finish_non_exhaustive()
    }
}

impl AuthService {
    pub fn new(vault: Arc<dyn SecretStore>) -> Result<Self, AuthError> {
        let client = Client::builder()
            .user_agent("SteamFreeVault/1.0.0")
            .timeout(Duration::from_secs(15))
            .build()?;
        Ok(Self { client, vault })
    }

    #[must_use]
    pub fn vault(&self) -> &Arc<dyn SecretStore> {
        &self.vault
    }

    #[must_use]
    pub fn http_client(&self) -> &Client {
        &self.client
    }

    pub fn current_capabilities(&self, store: &VaultStore) -> Result<AuthCapabilities, AuthError> {
        let mut caps = store.load_auth_capabilities()?;
        caps.storage_backend = self.vault.backend_name().to_string();
        let has_api_key = self.vault.get_secret(SecretKey::SteamWebApiKey)?.is_some();
        caps.library_sync_available = caps.identity_verified && has_api_key;
        caps.auto_claim_supported = false;
        Ok(caps)
    }

    pub async fn complete_openid_signin(
        &self,
        store: &VaultStore,
        steam_id64: String,
    ) -> Result<AuthCapabilities, AuthError> {
        let mut caps = store.load_auth_capabilities()?;
        caps.steam_id64 = Some(steam_id64.clone());
        caps.identity_verified = true;
        caps.storage_backend = self.vault.backend_name().to_string();

        if let Some(api_key) = self.vault.get_secret(SecretKey::SteamWebApiKey)? {
            caps.persona_name =
                fetch_persona_name(&self.client, None, &api_key, &steam_id64).await?;
            caps.library_sync_available = true;
            if let Ok(owned) = fetch_owned_games(&self.client, None, &api_key, &steam_id64).await {
                let count = store.sync_owned_library(&owned)?;
                caps.library_owned_count = Some(count as u64);
            }
        } else {
            caps.library_sync_available = false;
        }

        store.save_auth_capabilities(&caps)?;
        Ok(caps)
    }

    pub async fn sync_library(
        &self,
        store: &VaultStore,
        api_base_override: Option<&str>,
    ) -> Result<AuthCapabilities, AuthError> {
        let mut caps = store.load_auth_capabilities()?;
        let Some(steam_id64) = caps.steam_id64.clone() else {
            return Ok(caps);
        };
        let Some(api_key) = self.vault.get_secret(SecretKey::SteamWebApiKey)? else {
            caps.library_sync_available = false;
            store.save_auth_capabilities(&caps)?;
            return Ok(caps);
        };

        let owned =
            fetch_owned_games(&self.client, api_base_override, &api_key, &steam_id64).await?;
        let count = store.sync_owned_library(&owned)?;
        caps.library_sync_available = true;
        caps.library_owned_count = Some(count as u64);
        if caps.persona_name.is_none() {
            caps.persona_name =
                fetch_persona_name(&self.client, api_base_override, &api_key, &steam_id64).await?;
        }
        caps.storage_backend = self.vault.backend_name().to_string();
        store.save_auth_capabilities(&caps)?;
        Ok(caps)
    }

    pub fn disconnect_and_purge(&self, store: &VaultStore) -> Result<(), AuthError> {
        let _ = self.vault.delete_secret(SecretKey::SteamWebApiKey);
        let _ = self.vault.delete_secret(SecretKey::ItadApiKey);
        store.clear_auth_data()?;
        Ok(())
    }
}
