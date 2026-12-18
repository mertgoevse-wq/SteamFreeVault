use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sfv_core::{AppSettings, Offer, ProviderHealthStatus, ProviderStat, StoreId};
use sfv_storage::VaultStore;

use crate::amazon::AmazonGamingAdapter;
use crate::capabilities::{StoreCapabilityInfo, StoreCapabilityRegistry};
use crate::epic::EpicStoreAdapter;
use crate::error::ProviderError;
use crate::feeds::AuthorizedFeedProvider;
use crate::gamerpower::GamerPowerProvider;
use crate::gog::GogStoreAdapter;
use crate::indiegala::IndieGalaAdapter;
use crate::itad::ItadProvider;
use crate::itch::ItchIoAdapter;
use crate::steam_store::SteamStoreProvider;
use crate::traits::{OfferProvider, ProviderHealthReport};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub scanned_at: DateTime<Utc>,
    pub providers_succeeded: usize,
    pub providers_failed: usize,
    pub providers_skipped_unconfigured: usize,
    pub total_fetched: usize,
    pub inserted: usize,
    pub updated: usize,
    pub expired_marked: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreDoctorReport {
    pub provider_id: String,
    pub display_name: String,
    pub store_id: Option<StoreId>,
    pub enabled: bool,
    pub configured: bool,
    pub reachable: bool,
    pub health: ProviderHealthStatus,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub missing_permissions: Vec<String>,
    pub rate_limit_note: String,
    pub next_sync_at: Option<DateTime<Utc>>,
    pub freshness_label: String,
    pub capabilities: Vec<StoreCapabilityInfo>,
}

pub struct ProviderRegistry {
    providers: Vec<Arc<dyn OfferProvider>>,
    steam_verifier: Option<SteamStoreProvider>,
    capability_registry: StoreCapabilityRegistry,
}

impl std::fmt::Debug for ProviderRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderRegistry")
            .field("provider_count", &self.providers.len())
            .field("has_steam_verifier", &self.steam_verifier.is_some())
            .field("capability_registry", &self.capability_registry)
            .finish()
    }
}

impl ProviderRegistry {
    #[must_use]
    pub fn new(
        providers: Vec<Arc<dyn OfferProvider>>,
        steam_verifier: Option<SteamStoreProvider>,
    ) -> Self {
        Self {
            providers,
            steam_verifier,
            capability_registry: StoreCapabilityRegistry::new(),
        }
    }

    /// Builds the unified 9-provider registry shared across desktop, CLI, and scheduler.
    pub fn build_shared(
        settings: &AppSettings,
        itad_api_key: Option<String>,
    ) -> Result<Self, ProviderError> {
        let gp = Arc::new(
            GamerPowerProvider::new(None)?.with_platforms(settings.gamerpower_platforms.clone()),
        );
        let steam = Arc::new(SteamStoreProvider::new(None)?);
        let epic = Arc::new(EpicStoreAdapter::new()?);
        let gog = Arc::new(GogStoreAdapter::new()?);
        let amazon = Arc::new(AmazonGamingAdapter::new()?);
        let itch = Arc::new(ItchIoAdapter::new()?);
        let indiegala = Arc::new(IndieGalaAdapter::new()?);
        let itad = Arc::new(ItadProvider::new(itad_api_key, None)?);
        let feeds = Arc::new(AuthorizedFeedProvider::new(settings.feed_urls.clone())?);

        let providers: Vec<Arc<dyn OfferProvider>> =
            vec![gp, steam, epic, gog, amazon, itch, indiegala, itad, feeds];
        let verifier = SteamStoreProvider::new(None)?;
        Ok(Self::new(providers, Some(verifier)))
    }

    #[must_use]
    pub fn provider_ids(&self) -> Vec<&'static str> {
        self.providers.iter().map(|p| p.id()).collect()
    }

    #[must_use]
    pub fn capabilities_for(&self, store_id: &StoreId) -> Vec<StoreCapabilityInfo> {
        self.capability_registry.list_for_store(store_id)
    }

    #[must_use]
    pub fn store_doctor_report(&self, store: &VaultStore) -> Vec<StoreDoctorReport> {
        let states: HashMap<String, ProviderStat> = store
            .list_providers()
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.provider_id.clone(), s))
            .collect();
        let now = Utc::now();

        self.providers
            .iter()
            .map(|p| {
                let st = states.get(p.id());
                let configured = p.is_configured();
                let enabled = st.map_or(configured, |s| s.enabled);
                let health = st.map_or_else(
                    || {
                        if configured {
                            ProviderHealthStatus::Healthy
                        } else {
                            ProviderHealthStatus::NotConfigured
                        }
                    },
                    |s| s.health,
                );
                let last_success_at = st.and_then(|s| s.last_success_at);
                let last_error = st.and_then(|s| s.last_error.clone());
                let interval =
                    st.map_or_else(|| p.default_interval_minutes(), |s| s.interval_minutes);
                let next_sync_at =
                    last_success_at.map(|ts| ts + Duration::minutes(i64::from(interval)));
                let reachable =
                    configured && last_error.is_none() && health == ProviderHealthStatus::Healthy;
                let mut missing_permissions = Vec::new();
                if !configured {
                    if p.requires_api_key() {
                        missing_permissions
                            .push("API key or authorized session required".to_string());
                    } else {
                        missing_permissions.push(
                            "Authorized source endpoint or feed URL not configured".to_string(),
                        );
                    }
                }
                let freshness_label = match last_success_at {
                    None => "never_synced".to_string(),
                    Some(ts) if now - ts <= Duration::hours(3) => "fresh".to_string(),
                    Some(ts) if now - ts <= Duration::hours(24) => "aging".to_string(),
                    Some(_) => "stale".to_string(),
                };

                let store_id = map_provider_store_id(p.id());
                let capabilities = store_id
                    .as_ref()
                    .map(|id| self.capability_registry.list_for_store(id))
                    .unwrap_or_default();

                StoreDoctorReport {
                    provider_id: p.id().to_string(),
                    display_name: p.display_name().to_string(),
                    store_id,
                    enabled,
                    configured,
                    reachable,
                    health,
                    last_success_at,
                    last_error,
                    missing_permissions,
                    rate_limit_note: p.rate_limit_note().to_string(),
                    next_sync_at,
                    freshness_label,
                    capabilities,
                }
            })
            .collect()
    }

    pub fn sync_provider_metadata(&self, store: &VaultStore) -> Result<(), ProviderError> {
        for p in &self.providers {
            let configured = p.is_configured();
            let stat = ProviderStat {
                provider_id: p.id().to_string(),
                display_name: p.display_name().to_string(),
                enabled: configured,
                configured,
                requires_api_key: p.requires_api_key(),
                health: if configured {
                    ProviderHealthStatus::Healthy
                } else {
                    ProviderHealthStatus::NotConfigured
                },
                offers_found: 0,
                error_count: 0,
                success_count: 0,
                interval_minutes: p.default_interval_minutes(),
                last_success_at: None,
                last_error: None,
                rate_limit_note: p.rate_limit_note().to_string(),
            };
            store.ensure_provider_registered(&stat)?;
        }
        Ok(())
    }

    pub async fn run_scan(
        &self,
        store: &VaultStore,
        region: &str,
        verify_with_steam_store: bool,
        only_provider: Option<&str>,
    ) -> Result<ScanSummary, ProviderError> {
        self.sync_provider_metadata(store)?;
        let states: HashMap<String, ProviderStat> = store
            .list_providers()?
            .into_iter()
            .map(|s| (s.provider_id.clone(), s))
            .collect();

        let mut summary = ScanSummary {
            scanned_at: Utc::now(),
            providers_succeeded: 0,
            providers_failed: 0,
            providers_skipped_unconfigured: 0,
            total_fetched: 0,
            inserted: 0,
            updated: 0,
            expired_marked: 0,
            errors: Vec::new(),
        };

        let mut collected: Vec<Offer> = Vec::new();

        for provider in &self.providers {
            if let Some(target) = only_provider {
                if provider.id() != target {
                    continue;
                }
            }
            if !provider.is_configured() {
                summary.providers_skipped_unconfigured += 1;
                continue;
            }
            if let Some(st) = states.get(provider.id()) {
                if !st.enabled {
                    continue;
                }
            }

            match provider.fetch_offers(region).await {
                Ok(offers) => {
                    let count = offers.len();
                    summary.providers_succeeded += 1;
                    summary.total_fetched += count;
                    store.record_provider_success(provider.id(), count)?;
                    collected.extend(offers);
                }
                Err(ProviderError::NotConfigured) => {
                    summary.providers_skipped_unconfigured += 1;
                }
                Err(err) => {
                    let health = match &err {
                        ProviderError::RateLimited { .. } => ProviderHealthStatus::RateLimited,
                        ProviderError::Http(_) => ProviderHealthStatus::Unreachable,
                        _ => ProviderHealthStatus::Degraded,
                    };
                    let msg = format!("{}: {err}", provider.id());
                    store.record_provider_error(provider.id(), health, &err.to_string())?;
                    summary.providers_failed += 1;
                    summary.errors.push(msg);
                }
            }
        }

        if verify_with_steam_store {
            if let Some(verifier) = &self.steam_verifier {
                for offer in &mut collected {
                    if let Err(err) = verifier.enrich_offer(offer, region).await {
                        tracing::warn!(offer_id = %offer.id, "steam store enrichment skipped: {err}");
                    }
                }
            }
        }

        let (inserted, updated) = store.upsert_offers(&collected)?;
        summary.inserted = inserted;
        summary.updated = updated;
        summary.expired_marked = store.expire_elapsed_offers(Utc::now())?;

        Ok(summary)
    }

    pub async fn check_provider_health(
        &self,
        provider_id: &str,
        region: &str,
    ) -> Result<ProviderHealthReport, ProviderError> {
        let provider = self
            .providers
            .iter()
            .find(|p| p.id() == provider_id)
            .ok_or_else(|| ProviderError::Parse(format!("unknown provider: {provider_id}")))?;
        provider.health_check(region).await
    }
}

fn map_provider_store_id(provider_id: &str) -> Option<StoreId> {
    match provider_id {
        "steam_store" => Some(StoreId::Steam),
        "epic" => Some(StoreId::Epic),
        "gog" => Some(StoreId::Gog),
        "amazon_gaming" => Some(StoreId::AmazonGaming),
        "itch_io" => Some(StoreId::ItchIo),
        "indiegala" => Some(StoreId::IndieGala),
        _ => None,
    }
}
