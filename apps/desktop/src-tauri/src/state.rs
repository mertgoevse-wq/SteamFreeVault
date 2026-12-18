use std::sync::Arc;

use sfv_auth::{default_secret_store, AuthService, SecretKey};
use sfv_claims::{AssistedClaimProvider, ClaimQueueManager, UrlOpenCallback};
use sfv_core::paths::AppPaths;
use sfv_providers::{
    AmazonGamingAdapter, AuthorizedFeedProvider, EpicStoreAdapter, GamerPowerProvider, GogStoreAdapter,
    IndieGalaAdapter, ItadProvider, ItchIoAdapter, OfferProvider, ProviderRegistry, SteamStoreProvider,
};
use sfv_storage::VaultStore;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::watch;

pub struct AppState {
    pub paths: AppPaths,
    pub store: VaultStore,
    pub auth: AuthService,
    pub cancel_tx: watch::Sender<bool>,
}

impl AppState {
    pub fn initialize() -> Result<Self, String> {
        let paths = AppPaths::resolve().map_err(|e| e.to_string())?;
        sfv_core::logging::init_logging(&paths.logs_dir, "info,sfv=debug")
            .map_err(|e| e.to_string())?;
        let store = VaultStore::open(&paths.db_path).map_err(|e| e.to_string())?;
        let vault = default_secret_store();
        let auth = AuthService::new(vault).map_err(|e| e.to_string())?;
        let (cancel_tx, _) = watch::channel(false);

        let state = Self {
            paths,
            store,
            auth,
            cancel_tx,
        };
        let registry = state.build_registry()?;
        registry
            .sync_provider_metadata(&state.store)
            .map_err(|e| e.to_string())?;
        Ok(state)
    }

    pub fn build_registry(&self) -> Result<ProviderRegistry, String> {
        let settings = self.store.load_settings().map_err(|e| e.to_string())?;
        let itad_key = self
            .auth
            .vault()
            .get_secret(SecretKey::ItadApiKey)
            .unwrap_or(None);

        let gp = Arc::new(
            GamerPowerProvider::new(None)
                .map_err(|e| e.to_string())?
                .with_platforms(settings.gamerpower_platforms.clone()),
        );
        let steam = Arc::new(SteamStoreProvider::new(None).map_err(|e| e.to_string())?);
        let epic = Arc::new(EpicStoreAdapter::new().map_err(|e| e.to_string())?);
        let gog = Arc::new(GogStoreAdapter::new().map_err(|e| e.to_string())?);
        let amazon = Arc::new(AmazonGamingAdapter::new().map_err(|e| e.to_string())?);
        let itch = Arc::new(ItchIoAdapter::new().map_err(|e| e.to_string())?);
        let indiegala = Arc::new(IndieGalaAdapter::new().map_err(|e| e.to_string())?);
        let itad = Arc::new(ItadProvider::new(itad_key, None).map_err(|e| e.to_string())?);
        let feeds = Arc::new(
            AuthorizedFeedProvider::new(settings.feed_urls.clone()).map_err(|e| e.to_string())?,
        );

        let providers: Vec<Arc<dyn OfferProvider>> = vec![
            gp, steam, epic, gog, amazon, itch, indiegala, itad, feeds,
        ];
        let verifier = SteamStoreProvider::new(None).map_err(|e| e.to_string())?;
        Ok(ProviderRegistry::new(providers, Some(verifier)))
    }

    pub fn build_queue_manager(&self, app: &AppHandle) -> Result<ClaimQueueManager, String> {
        let verifier = SteamStoreProvider::new(None).map_err(|e| e.to_string())?;
        let app_handle = app.clone();
        let opener: UrlOpenCallback = Arc::new(move |validated_url: &str| {
            app_handle
                .opener()
                .open_url(validated_url, None::<&str>)
                .map_err(|e| e.to_string())
        });
        let provider = Arc::new(AssistedClaimProvider::new(Some(verifier), opener));
        Ok(ClaimQueueManager::new(self.store.clone(), provider, 3))
    }

    pub fn apply_autostart(app: &AppHandle, enabled: bool) {
        let manager = app.autolaunch();
        let res = if enabled {
            manager.enable()
        } else {
            manager.disable()
        };
        if let Err(err) = res {
            tracing::warn!(enabled, "autostart update failed: {err}");
        }
    }
}
