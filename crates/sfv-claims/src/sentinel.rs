use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sfv_core::url_guard::validate_external_url;
use sfv_core::{ClaimMode, PriceStatus, StoreId};
use sfv_storage::{ClaimEvidenceHistoryRecord, VaultStore};

use crate::error::ClaimError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimCheckId {
    CorrectStore,
    CorrectAccountProfile,
    CorrectProductIdentity,
    CorrectEdition,
    LiveVerifiedZeroPrice,
    ValidRegion,
    OfferValidityAndExpiry,
    OwnershipCheck,
    DlcCompatibility,
    RequiredBaseGameOwned,
    ZeroHiddenCosts,
    NoUnheldPaidMembership,
    NoAutoInstallTrigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimCheckOutcome {
    Passed,
    Blocked,
    NotApplicable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OwnershipCheckState {
    NotOwned,
    AlreadyOwned,
    UnknownConfirmedByUser,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimSafetyCheck {
    pub id: ClaimCheckId,
    pub outcome: ClaimCheckOutcome,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimEvidenceRecord {
    pub offer_id: String,
    pub store_id: StoreId,
    pub account_id: Option<String>,
    pub source: String,
    pub validated_at: DateTime<Utc>,
    pub verified_price_minor: Option<u64>,
    pub currency: Option<String>,
    pub price_status: String,
    pub user_decision: String,
    pub claim_mode: String,
    pub action_result: String,
    /// Opening a store page or running Sentinel preflight MUST NEVER set this to `true`.
    pub ownership_confirmed: bool,
    pub error_reason: Option<String>,
    pub next_check_at: Option<DateTime<Utc>>,
}

impl ClaimEvidenceRecord {
    fn to_storage_record(&self) -> ClaimEvidenceHistoryRecord {
        ClaimEvidenceHistoryRecord {
            id: 0,
            offer_id: self.offer_id.clone(),
            store_id: self.store_id.to_string(),
            account_id: self.account_id.clone(),
            source_provider: self.source.clone(),
            validated_at: self.validated_at,
            verified_price_minor: self.verified_price_minor,
            currency: self.currency.clone(),
            price_status: self.price_status.clone(),
            user_decision: self.user_decision.clone(),
            claim_mode: self.claim_mode.clone(),
            action_result: self.action_result.clone(),
            ownership_confirmed: self.ownership_confirmed,
            error_reason: self.error_reason.clone(),
            next_check_at: self.next_check_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimSentinelInput {
    pub offer_id: String,
    pub store_id: StoreId,
    pub expected_store_id: StoreId,
    pub account_id: Option<String>,
    pub expected_account_id: Option<String>,
    pub product_id: String,
    pub expected_product_id: String,
    pub edition: Option<String>,
    pub expected_edition: Option<String>,
    pub claim_mode: ClaimMode,
    pub price_status: PriceStatus,
    pub offer_region: String,
    pub user_region: String,
    pub starts_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub now: DateTime<Utc>,
    pub ownership_state: OwnershipCheckState,
    pub is_dlc: bool,
    pub dlc_compatible: Option<bool>,
    pub required_base_game_owned: Option<bool>,
    pub has_hidden_costs: Option<bool>,
    pub required_membership: Option<String>,
    pub held_memberships: Vec<String>,
    pub store_url: String,
    pub source_provider: String,
    pub user_decision: String,
    pub next_check_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimSentinelReport {
    pub passed: bool,
    pub checks: Vec<ClaimSafetyCheck>,
    pub blocking_reasons: Vec<String>,
    pub validated_url: Option<String>,
    pub evidence: ClaimEvidenceRecord,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ClaimSentinel;

fn check_identity_and_price(input: &ClaimSentinelInput) -> Vec<ClaimSafetyCheck> {
    let store_ok = input.store_id == input.expected_store_id;
    let account_ok = match (&input.account_id, &input.expected_account_id) {
        (Some(actual), Some(expected)) => actual == expected && !actual.trim().is_empty(),
        (None, None) => true,
        _ => false,
    };
    let product_ok = !input.product_id.trim().is_empty()
        && input.product_id.trim() == input.expected_product_id.trim();
    let edition_ok = match (&input.edition, &input.expected_edition) {
        (Some(actual), Some(expected)) => actual.trim().eq_ignore_ascii_case(expected.trim()),
        (_, None) => true,
        (None, Some(_)) => false,
    };
    let price_ok = input.price_status.is_verified_free();

    vec![
        ClaimSafetyCheck {
            id: ClaimCheckId::CorrectStore,
            outcome: if store_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if store_ok {
                format!("Store matches '{}'", input.store_id)
            } else {
                format!(
                    "Store mismatch: offer is on '{}', expected '{}'",
                    input.store_id, input.expected_store_id
                )
            },
        },
        ClaimSafetyCheck {
            id: ClaimCheckId::CorrectAccountProfile,
            outcome: if account_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if account_ok {
                "Account profile matches target".to_string()
            } else {
                "Target account profile mismatch or missing".to_string()
            },
        },
        ClaimSafetyCheck {
            id: ClaimCheckId::CorrectProductIdentity,
            outcome: if product_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if product_ok {
                format!("Product identity '{}' confirmed", input.product_id)
            } else {
                format!(
                    "Product identity mismatch: got '{}', expected '{}'",
                    input.product_id, input.expected_product_id
                )
            },
        },
        ClaimSafetyCheck {
            id: ClaimCheckId::CorrectEdition,
            outcome: if edition_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if edition_ok {
                "Edition matches expectation".to_string()
            } else {
                "Edition mismatch or missing edition confirmation".to_string()
            },
        },
        ClaimSafetyCheck {
            id: ClaimCheckId::LiveVerifiedZeroPrice,
            outcome: if price_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if price_ok {
                "Live verified zero price confirmed".to_string()
            } else {
                "Price is not a live verified 0-price offer; refusing purchase risk".to_string()
            },
        },
    ]
}

fn check_region_validity_and_ownership(input: &ClaimSentinelInput) -> Vec<ClaimSafetyCheck> {
    let offer_reg = input.offer_region.trim().to_ascii_uppercase();
    let user_reg = input.user_region.trim().to_ascii_uppercase();
    let region_ok = !offer_reg.is_empty() && (offer_reg == "GLOBAL" || offer_reg == user_reg);

    let not_started = input.starts_at.is_some_and(|s| s > input.now);
    let expired = input.expires_at.is_some_and(|e| e <= input.now);
    let timing_ok = !not_started && !expired;

    let (own_outcome, own_msg) = match input.ownership_state {
        OwnershipCheckState::NotOwned => (
            ClaimCheckOutcome::Passed,
            "Product not owned on target account".to_string(),
        ),
        OwnershipCheckState::UnknownConfirmedByUser => (
            ClaimCheckOutcome::Passed,
            "Ownership sync unavailable; user explicitly confirmed manual check".to_string(),
        ),
        OwnershipCheckState::AlreadyOwned => (
            ClaimCheckOutcome::Blocked,
            "Product is already owned on target account".to_string(),
        ),
        OwnershipCheckState::Unknown => (
            ClaimCheckOutcome::Blocked,
            "Ownership status is unknown; sync account or confirm manually".to_string(),
        ),
    };

    vec![
        ClaimSafetyCheck {
            id: ClaimCheckId::ValidRegion,
            outcome: if region_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if region_ok {
                format!("Region '{offer_reg}' valid for '{user_reg}'")
            } else {
                format!("Region mismatch: offer '{offer_reg}' vs user '{user_reg}'")
            },
        },
        ClaimSafetyCheck {
            id: ClaimCheckId::OfferValidityAndExpiry,
            outcome: if timing_ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if not_started {
                "Offer promotion has not started yet".to_string()
            } else if expired {
                "Offer promotion window has expired".to_string()
            } else {
                "Offer is within its valid promotion window".to_string()
            },
        },
        ClaimSafetyCheck {
            id: ClaimCheckId::OwnershipCheck,
            outcome: own_outcome,
            message: own_msg,
        },
    ]
}

fn check_dlc_costs_and_url(input: &ClaimSentinelInput) -> (Vec<ClaimSafetyCheck>, Option<String>) {
    let dlc_check = if input.is_dlc {
        let ok = input.dlc_compatible == Some(true);
        ClaimSafetyCheck {
            id: ClaimCheckId::DlcCompatibility,
            outcome: if ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if ok {
                "DLC store/account/platform compatibility confirmed".to_string()
            } else {
                "DLC compatibility is unconfirmed or incompatible".to_string()
            },
        }
    } else {
        ClaimSafetyCheck {
            id: ClaimCheckId::DlcCompatibility,
            outcome: ClaimCheckOutcome::NotApplicable,
            message: "Offer is not a DLC".to_string(),
        }
    };

    let base_check = if input.is_dlc {
        let ok = input.required_base_game_owned == Some(true);
        ClaimSafetyCheck {
            id: ClaimCheckId::RequiredBaseGameOwned,
            outcome: if ok {
                ClaimCheckOutcome::Passed
            } else {
                ClaimCheckOutcome::Blocked
            },
            message: if ok {
                "Required base game is owned on the same store and account".to_string()
            } else {
                "Required base game is missing or unverified".to_string()
            },
        }
    } else {
        ClaimSafetyCheck {
            id: ClaimCheckId::RequiredBaseGameOwned,
            outcome: ClaimCheckOutcome::NotApplicable,
            message: "No base game prerequisite for non-DLC offer".to_string(),
        }
    };

    let hidden_ok = input.has_hidden_costs == Some(false);
    let hidden_check = ClaimSafetyCheck {
        id: ClaimCheckId::ZeroHiddenCosts,
        outcome: if hidden_ok {
            ClaimCheckOutcome::Passed
        } else {
            ClaimCheckOutcome::Blocked
        },
        message: if hidden_ok {
            "Verified zero hidden costs or mandatory add-on fees".to_string()
        } else {
            "Hidden costs detected or not cleared".to_string()
        },
    };

    let membership_ok = match input.required_membership.as_deref() {
        None => true,
        Some(req) => input
            .held_memberships
            .iter()
            .any(|held| held.trim().eq_ignore_ascii_case(req.trim())),
    };
    let membership_check = ClaimSafetyCheck {
        id: ClaimCheckId::NoUnheldPaidMembership,
        outcome: if membership_ok {
            ClaimCheckOutcome::Passed
        } else {
            ClaimCheckOutcome::Blocked
        },
        message: if membership_ok {
            "No unheld paid membership required".to_string()
        } else {
            format!(
                "Requires paid membership '{}' not held by user",
                input.required_membership.as_deref().unwrap_or("unknown")
            )
        },
    };

    let (url_check, validated_url) = evaluate_url_and_mode(input);

    (
        vec![
            dlc_check,
            base_check,
            hidden_check,
            membership_check,
            url_check,
        ],
        validated_url,
    )
}

fn evaluate_url_and_mode(input: &ClaimSentinelInput) -> (ClaimSafetyCheck, Option<String>) {
    if input.claim_mode == ClaimMode::AutoClaim {
        return (
            ClaimSafetyCheck {
                id: ClaimCheckId::NoAutoInstallTrigger,
                outcome: ClaimCheckOutcome::Blocked,
                message: "AUTO_CLAIM_UNSUPPORTED: automatic claiming is permanently disabled"
                    .to_string(),
            },
            None,
        );
    }

    match validate_external_url(&input.store_url) {
        Ok(safe_url) => (
            ClaimSafetyCheck {
                id: ClaimCheckId::NoAutoInstallTrigger,
                outcome: ClaimCheckOutcome::Passed,
                message: "URL passed url_guard with no auto-install or run trigger".to_string(),
            },
            Some(safe_url),
        ),
        Err(err) => (
            ClaimSafetyCheck {
                id: ClaimCheckId::NoAutoInstallTrigger,
                outcome: ClaimCheckOutcome::Blocked,
                message: format!("Blocked unsafe or auto-install URL: {err}"),
            },
            None,
        ),
    }
}

fn price_status_label(status: &PriceStatus) -> String {
    match status {
        PriceStatus::Known {
            amount_minor: 0,
            verified: true,
            ..
        } => "known_verified_free".to_string(),
        PriceStatus::Known { verified: true, .. } => "known_verified_paid".to_string(),
        PriceStatus::Known {
            verified: false, ..
        } => "known_unverified".to_string(),
        PriceStatus::Unknown => "unknown".to_string(),
        PriceStatus::Invalid { .. } => "invalid".to_string(),
        PriceStatus::NotApplicable => "not_applicable".to_string(),
    }
}

impl ClaimSentinel {
    /// Evaluates all 13 Claim Sentinel safety checks without mutating external state.
    #[must_use]
    pub fn evaluate(input: &ClaimSentinelInput) -> ClaimSentinelReport {
        let mut checks = Vec::with_capacity(13);
        checks.extend(check_identity_and_price(input));
        checks.extend(check_region_validity_and_ownership(input));
        let (tail_checks, validated_url) = check_dlc_costs_and_url(input);
        checks.extend(tail_checks);

        let blocking_reasons: Vec<String> = checks
            .iter()
            .filter(|c| c.outcome == ClaimCheckOutcome::Blocked)
            .map(|c| c.message.clone())
            .collect();
        let passed = blocking_reasons.is_empty();

        let claim_mode = match input.claim_mode {
            ClaimMode::Monitoring => "monitoring",
            ClaimMode::AssistedClaim => "assisted_claim",
            ClaimMode::AutoClaim => "auto_claim_unsupported",
        }
        .to_string();

        let action_result = if passed {
            "preflight_passed".to_string()
        } else {
            "preflight_blocked".to_string()
        };

        let error_reason = if passed {
            None
        } else {
            Some(blocking_reasons.join("; "))
        };

        let evidence = ClaimEvidenceRecord {
            offer_id: input.offer_id.clone(),
            store_id: input.store_id.clone(),
            account_id: input.account_id.clone(),
            source: input.source_provider.clone(),
            validated_at: input.now,
            verified_price_minor: input.price_status.minor_units(),
            currency: input.price_status.currency_code().map(str::to_string),
            price_status: price_status_label(&input.price_status),
            user_decision: input.user_decision.clone(),
            claim_mode,
            action_result,
            ownership_confirmed: false,
            error_reason,
            next_check_at: input.next_check_at,
        };

        ClaimSentinelReport {
            passed,
            checks,
            blocking_reasons,
            validated_url: if passed { validated_url } else { None },
            evidence,
        }
    }

    /// Evaluates all 13 checks and persists the structured evidence record into SQLite.
    pub fn evaluate_and_persist(
        store: &VaultStore,
        input: &ClaimSentinelInput,
    ) -> Result<ClaimSentinelReport, ClaimError> {
        let report = Self::evaluate(input);
        store.insert_claim_evidence(&report.evidence.to_storage_record())?;
        Ok(report)
    }

    /// Records that a validated store page was opened for manual user confirmation.
    /// Hard-enforces `ownership_confirmed = false`.
    pub fn record_store_page_opened(
        store: &VaultStore,
        report: &ClaimSentinelReport,
    ) -> Result<ClaimEvidenceRecord, ClaimError> {
        if !report.passed || report.validated_url.is_none() {
            return Err(ClaimError::Rejected {
                status: sfv_core::OfferStatus::Failed,
                reason: "cannot open store page for a blocked Claim Sentinel report".to_string(),
            });
        }

        let mut opened = report.evidence.clone();
        opened.validated_at = Utc::now();
        opened.action_result = "store_page_opened".to_string();
        opened.ownership_confirmed = false;
        opened.error_reason = None;

        store.insert_claim_evidence(&opened.to_storage_record())?;
        Ok(opened)
    }
}
