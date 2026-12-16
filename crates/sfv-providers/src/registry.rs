use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sfv_core::{Offer, ProviderHealthStatus, ProviderStat};
use sfv_storage::VaultStore;

use crate::error::ProviderError;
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

pub struct ProviderRegistry {
    providers: Vec<Arc<dyn OfferProvider>>,
    steam_verifier: Option<SteamStoreProvider>,
}

impl std::fmt::Debug for ProviderRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderRegistry")
            .field("provider_count", &self.providers.len())
            .field("has_steam_verifier", &self.steam_verifier.is_some())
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
        }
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
