pub mod engine;
pub mod error;
pub mod safety;
pub mod sentinel;

pub use engine::{
    AssistedClaimProvider, ClaimAttemptResult, ClaimProvider, ClaimQueueManager,
    DryRunClaimProvider, MockClaimProvider, UrlOpenCallback,
};
pub use error::ClaimError;
pub use safety::{
    evaluate_claim_eligibility, evaluate_claim_eligibility_with_store, ClaimEligibilityContext,
    ClaimEligibilityDecision,
};
pub use sentinel::{
    ClaimCheckId, ClaimCheckOutcome, ClaimEvidenceRecord, ClaimSafetyCheck, ClaimSentinel,
    ClaimSentinelInput, ClaimSentinelReport, OwnershipCheckState,
};
