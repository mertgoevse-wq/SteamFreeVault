use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sfv_auth::AuthService;
use sfv_core::url_guard::validate_external_url;
use sfv_core::{ClaimMode, ClaimQueueItem, Offer, OfferCategory, OfferStatus};
use sfv_providers::SteamStoreProvider;
use sfv_storage::VaultStore;

use crate::error::ClaimError;
use crate::safety::{evaluate_claim_eligibility_with_store, ClaimEligibilityDecision};

pub type UrlOpenCallback = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimAttemptResult {
    pub offer_id: String,
    pub status: OfferStatus,
    pub validated_url: Option<String>,
    pub is_simulated: bool,
    pub reason: Option<String>,
}

#[async_trait]
pub trait ClaimProvider: Send + Sync + std::fmt::Debug {
    fn id(&self) -> &'static str;
    fn is_simulated(&self) -> bool;
    async fn execute_claim(
        &self,
        offer: &Offer,
        region: &str,
    ) -> Result<ClaimAttemptResult, ClaimError>;
}

/// Guided Assisted Claim provider that re-verifies 0 price, validates the URL, and opens it for user confirmation.
pub struct AssistedClaimProvider {
    steam_verifier: Option<SteamStoreProvider>,
    opener: UrlOpenCallback,
}

impl std::fmt::Debug for AssistedClaimProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AssistedClaimProvider")
            .field("has_steam_verifier", &self.steam_verifier.is_some())
            .finish_non_exhaustive()
    }
}

impl AssistedClaimProvider {
    #[must_use]
    pub fn new(steam_verifier: Option<SteamStoreProvider>, opener: UrlOpenCallback) -> Self {
        Self {
            steam_verifier,
            opener,
        }
    }

    /// Creates a provider that validates URLs and live pricing without spawning a browser process.
    #[must_use]
    pub fn descriptor_only(steam_verifier: Option<SteamStoreProvider>) -> Self {
        Self {
            steam_verifier,
            opener: Arc::new(|_url| Ok(())),
        }
    }
}

#[async_trait]
impl ClaimProvider for AssistedClaimProvider {
    fn id(&self) -> &'static str {
        "assisted_claim"
    }

    fn is_simulated(&self) -> bool {
        false
    }

    async fn execute_claim(
        &self,
        offer: &Offer,
        region: &str,
    ) -> Result<ClaimAttemptResult, ClaimError> {
        let validated_url = validate_external_url(&offer.store_url)?;

        if let (Some(verifier), Some(app_id)) = (&self.steam_verifier, offer.steam_app_id) {
            let Some(details) = verifier.verify_app_details(app_id, region).await? else {
                return Ok(ClaimAttemptResult {
                    offer_id: offer.id.clone(),
                    status: OfferStatus::Unverified,
                    validated_url: None,
                    is_simulated: false,
                    reason: Some("live Steam storefront metadata unavailable".to_string()),
                });
            };
            match details.current_price_cents {
                Some(0) => {}
                Some(cents) => {
                    return Ok(ClaimAttemptResult {
                        offer_id: offer.id.clone(),
                        status: OfferStatus::Failed,
                        validated_url: None,
                        is_simulated: false,
                        reason: Some(format!(
                            "live Steam price is {cents} cents; refusing paid purchase"
                        )),
                    });
                }
                None => {
                    return Ok(ClaimAttemptResult {
                        offer_id: offer.id.clone(),
                        status: OfferStatus::Unverified,
                        validated_url: None,
                        is_simulated: false,
                        reason: Some("live Steam price is unknown".to_string()),
                    });
                }
            }
            if offer.category == OfferCategory::FreeDlc
                && offer.required_base_app_id.is_none()
                && details.required_base_app_id.is_none()
            {
                return Ok(ClaimAttemptResult {
                    offer_id: offer.id.clone(),
                    status: OfferStatus::BaseGameRequired,
                    validated_url: None,
                    is_simulated: false,
                    reason: Some("DLC base game requirement could not be verified".to_string()),
                });
            }
        }

        (self.opener)(&validated_url).map_err(ClaimError::OpenActionFailed)?;

        Ok(ClaimAttemptResult {
            offer_id: offer.id.clone(),
            status: OfferStatus::ManualActionRequired,
            validated_url: Some(validated_url),
            is_simulated: false,
            reason: Some("opened Steam store URL for manual browser confirmation".to_string()),
        })
    }
}

/// Offline dry-run claim provider strictly tagged `is_simulated = true`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DryRunClaimProvider;

#[async_trait]
impl ClaimProvider for DryRunClaimProvider {
    fn id(&self) -> &'static str {
        "dry_run"
    }

    fn is_simulated(&self) -> bool {
        true
    }

    async fn execute_claim(
        &self,
        offer: &Offer,
        _region: &str,
    ) -> Result<ClaimAttemptResult, ClaimError> {
        let validated_url = validate_external_url(&offer.store_url)?;
        Ok(ClaimAttemptResult {
            offer_id: offer.id.clone(),
            status: OfferStatus::Claimed,
            validated_url: Some(validated_url),
            is_simulated: true,
            reason: Some("simulated dry-run claim (no real Steam license modified)".to_string()),
        })
    }
}

/// Deterministic mock claim provider strictly tagged `is_simulated = true` for automated tests.
#[derive(Debug, Clone)]
pub struct MockClaimProvider {
    default_outcome: OfferStatus,
    reason: Option<String>,
    per_offer: HashMap<String, OfferStatus>,
}

impl MockClaimProvider {
    #[must_use]
    pub fn with_outcome(default_outcome: OfferStatus, reason: Option<String>) -> Self {
        Self {
            default_outcome,
            reason,
            per_offer: HashMap::new(),
        }
    }

    #[must_use]
    pub fn with_offer_override(mut self, offer_id: impl Into<String>, status: OfferStatus) -> Self {
        self.per_offer.insert(offer_id.into(), status);
        self
    }
}

#[async_trait]
impl ClaimProvider for MockClaimProvider {
    fn id(&self) -> &'static str {
        "mock_claim"
    }

    fn is_simulated(&self) -> bool {
        true
    }

    async fn execute_claim(
        &self,
        offer: &Offer,
        _region: &str,
    ) -> Result<ClaimAttemptResult, ClaimError> {
        let validated_url = validate_external_url(&offer.store_url)?;
        let status = self
            .per_offer
            .get(&offer.id)
            .copied()
            .unwrap_or(self.default_outcome);
        Ok(ClaimAttemptResult {
            offer_id: offer.id.clone(),
            status,
            validated_url: Some(validated_url),
            is_simulated: true,
            reason: self.reason.clone(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ClaimQueueManager {
    store: VaultStore,
    provider: Arc<dyn ClaimProvider>,
    max_retries: u32,
    paused: Arc<AtomicBool>,
}

impl ClaimQueueManager {
    #[must_use]
    pub fn new(store: VaultStore, provider: Arc<dyn ClaimProvider>, max_retries: u32) -> Self {
        let initial_paused = store
            .list_claim_queue()
            .is_ok_and(|items| items.iter().any(|item| item.is_paused));
        Self {
            store,
            provider,
            max_retries: max_retries.max(1),
            paused: Arc::new(AtomicBool::new(initial_paused)),
        }
    }

    pub fn enqueue(
        &self,
        offer: &Offer,
        mode: ClaimMode,
    ) -> Result<ClaimEligibilityDecision, ClaimError> {
        let decision = evaluate_claim_eligibility_with_store(
            &self.store,
            offer,
            mode,
            chrono::Utc::now(),
            0,
            self.max_retries,
        )?;
        if !decision.eligible {
            let _validated = decision.into_result()?;
            return Err(ClaimError::Rejected {
                status: OfferStatus::Failed,
                reason: "claim rejected".to_string(),
            });
        }
        self.store.enqueue_claim(
            &offer.id,
            OfferStatus::Pending,
            self.provider.is_simulated(),
        )?;
        if self.paused.load(Ordering::SeqCst) {
            self.store.set_claim_queue_paused(true)?;
        }
        Ok(decision)
    }

    pub fn pause(&self) -> Result<(), ClaimError> {
        self.paused.store(true, Ordering::SeqCst);
        self.store.set_claim_queue_paused(true)?;
        Ok(())
    }

    pub fn resume(&self) -> Result<(), ClaimError> {
        self.paused.store(false, Ordering::SeqCst);
        self.store.set_claim_queue_paused(false)?;
        Ok(())
    }

    pub fn is_paused(&self) -> Result<bool, ClaimError> {
        if self.paused.load(Ordering::SeqCst) {
            return Ok(true);
        }
        Ok(self.store.list_claim_queue()?.iter().any(|i| i.is_paused))
    }

    pub fn list(&self) -> Result<Vec<ClaimQueueItem>, ClaimError> {
        Ok(self.store.list_claim_queue()?)
    }

    pub async fn step_next(
        &self,
        mode: ClaimMode,
        region: &str,
    ) -> Result<Option<ClaimAttemptResult>, ClaimError> {
        if self.is_paused()? {
            return Err(ClaimError::QueuePaused);
        }
        if mode == ClaimMode::AutoClaim {
            return Err(ClaimError::AutoClaimUnsupported);
        }
        if mode == ClaimMode::Monitoring && !self.provider.is_simulated() {
            return Err(ClaimError::Rejected {
                status: OfferStatus::Skipped,
                reason: "monitoring mode only discovers offers; switch to AssistedClaim"
                    .to_string(),
            });
        }

        let queue = self.store.list_claim_queue()?;
        let Some(next_item) = queue.into_iter().find(|i| i.status == OfferStatus::Pending) else {
            return Ok(None);
        };

        let offer = self.store.get_offer(&next_item.offer_id)?;
        let decision = evaluate_claim_eligibility_with_store(
            &self.store,
            &offer,
            mode,
            chrono::Utc::now(),
            next_item.attempts,
            self.max_retries,
        )?;

        if !decision.eligible {
            let status = decision.blocking_status.unwrap_or(OfferStatus::Failed);
            let reason = decision.reason.clone();
            self.store
                .update_claim_queue_item(&offer.id, status, false, reason.as_deref())?;
            self.store.record_claim_history(
                &offer,
                status,
                reason.as_deref(),
                self.provider.is_simulated(),
            )?;
            if !self.provider.is_simulated() {
                self.store.update_offer_status(&offer.id, status)?;
            }
            return Ok(Some(ClaimAttemptResult {
                offer_id: offer.id,
                status,
                validated_url: None,
                is_simulated: self.provider.is_simulated(),
                reason,
            }));
        }

        let result = self.provider.execute_claim(&offer, region).await?;
        self.store.update_claim_queue_item(
            &offer.id,
            result.status,
            true,
            result.reason.as_deref(),
        )?;
        self.store.record_claim_history(
            &offer,
            result.status,
            result.reason.as_deref(),
            result.is_simulated,
        )?;
        if !result.is_simulated {
            self.store.update_offer_status(&offer.id, result.status)?;
        }

        Ok(Some(result))
    }

    pub async fn verify_assisted_claim(
        &self,
        offer_id: &str,
        auth: &AuthService,
        api_base_override: Option<&str>,
    ) -> Result<ClaimAttemptResult, ClaimError> {
        let offer = self.store.get_offer(offer_id)?;
        let queue_item = self
            .store
            .list_claim_queue()?
            .into_iter()
            .find(|i| i.offer_id == offer_id);

        if queue_item.as_ref().is_some_and(|item| item.is_simulated) {
            return Err(ClaimError::Rejected {
                status: OfferStatus::Unverified,
                reason: "simulated queue items cannot verify into real library".to_string(),
            });
        }

        let caps = auth.current_capabilities(&self.store)?;
        let (final_status, reason) = if caps.library_sync_available {
            if let Some(app_id) = offer.steam_app_id {
                auth.sync_library(&self.store, api_base_override).await?;
                if self.store.is_app_owned_cached(app_id)? {
                    (
                        OfferStatus::Claimed,
                        Some("verified in Steam GetOwnedGames".to_string()),
                    )
                } else {
                    (
                        OfferStatus::Unverified,
                        Some("app not yet reported in Steam GetOwnedGames".to_string()),
                    )
                }
            } else {
                (
                    OfferStatus::Unverified,
                    Some("offer has no Steam AppID for library verification".to_string()),
                )
            }
        } else {
            (
                OfferStatus::Unverified,
                Some("Steam Web API library sync unavailable; cannot verify ownership".to_string()),
            )
        };

        if queue_item.is_some() {
            self.store.update_claim_queue_item(
                &offer.id,
                final_status,
                false,
                reason.as_deref(),
            )?;
        }
        self.store.update_offer_status(&offer.id, final_status)?;
        self.store
            .record_claim_history(&offer, final_status, reason.as_deref(), false)?;

        Ok(ClaimAttemptResult {
            offer_id: offer.id,
            status: final_status,
            validated_url: Some(offer.store_url),
            is_simulated: false,
            reason,
        })
    }
}
