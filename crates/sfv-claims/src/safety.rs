use std::collections::HashSet;

use chrono::{DateTime, Utc};
use sfv_core::url_guard::validate_external_url;
use sfv_core::{
    ClaimMode, Offer, OfferCategory, OfferStatus, OwnershipStatus, RegionalAvailability,
    VerificationStatus,
};
use sfv_storage::VaultStore;

use crate::error::ClaimError;

#[derive(Debug, Clone)]
pub struct ClaimEligibilityContext {
    pub mode: ClaimMode,
    pub now: DateTime<Utc>,
    pub attempts: u32,
    pub max_retries: u32,
    pub owned_base_app_ids: HashSet<u32>,
}

impl Default for ClaimEligibilityContext {
    fn default() -> Self {
        Self {
            mode: ClaimMode::AssistedClaim,
            now: Utc::now(),
            attempts: 0,
            max_retries: 3,
            owned_base_app_ids: HashSet::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimEligibilityDecision {
    pub eligible: bool,
    pub blocking_status: Option<OfferStatus>,
    pub reason: Option<String>,
    pub validated_url: Option<String>,
}

impl ClaimEligibilityDecision {
    fn allow(validated_url: String) -> Self {
        Self {
            eligible: true,
            blocking_status: None,
            reason: None,
            validated_url: Some(validated_url),
        }
    }

    fn deny(status: OfferStatus, reason: impl Into<String>) -> Self {
        Self {
            eligible: false,
            blocking_status: Some(status),
            reason: Some(reason.into()),
            validated_url: None,
        }
    }

    pub fn into_result(self) -> Result<String, ClaimError> {
        if self.eligible {
            if let Some(url) = self.validated_url {
                return Ok(url);
            }
        }
        let status = self.blocking_status.unwrap_or(OfferStatus::Failed);
        if status == OfferStatus::AutoClaimUnsupported {
            return Err(ClaimError::AutoClaimUnsupported);
        }
        Err(ClaimError::Rejected {
            status,
            reason: self
                .reason
                .unwrap_or_else(|| "claim rejected by safety policy".to_string()),
        })
    }
}

/// Evaluates whether an offer satisfies every safety, price, license, ownership, and URL gate.
#[must_use]
pub fn evaluate_claim_eligibility(
    offer: &Offer,
    ctx: &ClaimEligibilityContext,
) -> ClaimEligibilityDecision {
    if ctx.mode == ClaimMode::AutoClaim {
        return ClaimEligibilityDecision::deny(
            OfferStatus::AutoClaimUnsupported,
            "AUTO_CLAIM_UNSUPPORTED: Valve provides no authorized public store claim API",
        );
    }

    if ctx.attempts >= ctx.max_retries {
        return ClaimEligibilityDecision::deny(
            OfferStatus::Failed,
            format!("retry limit reached ({}/{})", ctx.attempts, ctx.max_retries),
        );
    }

    if let Some(denied) = check_offer_state_and_expiry(offer, ctx.now) {
        return denied;
    }

    if let Some(denied) = check_category_and_verification(offer) {
        return denied;
    }

    if let Some(denied) = check_price_and_dlc_prerequisites(offer, &ctx.owned_base_app_ids) {
        return denied;
    }

    match validate_external_url(&offer.store_url) {
        Ok(validated_url) => ClaimEligibilityDecision::allow(validated_url),
        Err(err) => ClaimEligibilityDecision::deny(
            OfferStatus::Failed,
            format!("unsafe or disallowed store URL: {err}"),
        ),
    }
}

pub fn evaluate_claim_eligibility_with_store(
    store: &VaultStore,
    offer: &Offer,
    mode: ClaimMode,
    now: DateTime<Utc>,
    attempts: u32,
    max_retries: u32,
) -> Result<ClaimEligibilityDecision, ClaimError> {
    let mut owned_base_app_ids = HashSet::new();
    if let Some(base_id) = offer.required_base_app_id {
        if store.is_app_owned_cached(base_id)? {
            owned_base_app_ids.insert(base_id);
        }
    }
    let ctx = ClaimEligibilityContext {
        mode,
        now,
        attempts,
        max_retries,
        owned_base_app_ids,
    };
    Ok(evaluate_claim_eligibility(offer, &ctx))
}

fn check_offer_state_and_expiry(
    offer: &Offer,
    now: DateTime<Utc>,
) -> Option<ClaimEligibilityDecision> {
    match offer.status {
        OfferStatus::Claimed => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::Claimed,
                "offer already claimed",
            ));
        }
        OfferStatus::AlreadyOwned => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::AlreadyOwned,
                "offer already owned",
            ));
        }
        OfferStatus::AuthRequired => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::AuthRequired,
                "Steam authentication required",
            ));
        }
        OfferStatus::RateLimited => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::RateLimited,
                "provider or storefront rate-limited",
            ));
        }
        OfferStatus::RegionUnavailable => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::RegionUnavailable,
                "offer unavailable in configured region",
            ));
        }
        OfferStatus::BaseGameRequired => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::BaseGameRequired,
                "required base game is not owned",
            ));
        }
        OfferStatus::Expired => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::Expired,
                "offer promotion already expired",
            ));
        }
        OfferStatus::AutoClaimUnsupported => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::AutoClaimUnsupported,
                "AUTO_CLAIM_UNSUPPORTED",
            ));
        }
        _ => {}
    }

    if offer.ownership_status == OwnershipStatus::Owned {
        return Some(ClaimEligibilityDecision::deny(
            OfferStatus::AlreadyOwned,
            "Steam account already owns this app",
        ));
    }

    if matches!(
        offer.regional_availability,
        RegionalAvailability::UnavailableInRegion(_)
    ) {
        return Some(ClaimEligibilityDecision::deny(
            OfferStatus::RegionUnavailable,
            "offer unavailable in configured region",
        ));
    }

    if offer.expires_at.is_some_and(|exp| exp <= now) {
        return Some(ClaimEligibilityDecision::deny(
            OfferStatus::Expired,
            "offer promotion window has expired",
        ));
    }

    None
}

fn check_category_and_verification(offer: &Offer) -> Option<ClaimEligibilityDecision> {
    if offer.category.is_excluded_by_default() {
        return Some(ClaimEligibilityDecision::deny(
            OfferStatus::Skipped,
            format!(
                "temporary or excluded license category: {}",
                offer.category.as_str()
            ),
        ));
    }

    if !offer.category.is_permanent_license_candidate() {
        return Some(ClaimEligibilityDecision::deny(
            OfferStatus::Skipped,
            format!(
                "category {} is not a direct limited-time license candidate",
                offer.category.as_str()
            ),
        ));
    }

    match offer.verification_status {
        VerificationStatus::Verified => None,
        VerificationStatus::PriceMismatch => Some(ClaimEligibilityDecision::deny(
            OfferStatus::Failed,
            "price mismatch detected during storefront verification",
        )),
        VerificationStatus::RegionBlocked => Some(ClaimEligibilityDecision::deny(
            OfferStatus::RegionUnavailable,
            "region blocked during storefront verification",
        )),
        VerificationStatus::BaseGameMissing => Some(ClaimEligibilityDecision::deny(
            OfferStatus::BaseGameRequired,
            "required base game missing",
        )),
        VerificationStatus::AmbiguousLicense | VerificationStatus::Unverified => {
            Some(ClaimEligibilityDecision::deny(
                OfferStatus::Unverified,
                "ambiguous or unverified license type",
            ))
        }
    }
}

fn check_price_and_dlc_prerequisites(
    offer: &Offer,
    owned_base_app_ids: &HashSet<u32>,
) -> Option<ClaimEligibilityDecision> {
    match offer.current_price_cents {
        None => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::Unverified,
                "unknown current price; refusing unverified purchase risk",
            ));
        }
        Some(0) => {}
        Some(cents) => {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::Failed,
                format!("non-zero price detected ({cents} cents); only 0-price offers allowed"),
            ));
        }
    }

    if offer.category == OfferCategory::FreeDlc && offer.required_base_app_id.is_none() {
        return Some(ClaimEligibilityDecision::deny(
            OfferStatus::BaseGameRequired,
            "DLC is missing required_base_app_id",
        ));
    }

    if let Some(base_id) = offer.required_base_app_id {
        if !owned_base_app_ids.contains(&base_id) {
            return Some(ClaimEligibilityDecision::deny(
                OfferStatus::BaseGameRequired,
                format!("required base game app {base_id} is not in owned library"),
            ));
        }
    }

    None
}
