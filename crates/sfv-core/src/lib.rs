pub mod bundles;
pub mod classify;
pub mod concierge;
pub mod deal_agent;
pub mod dlc;
pub mod domain;
pub mod duplicates;
pub mod error;
pub mod gamedna;
pub mod hardware;
pub mod logging;
pub mod media_cache;
pub mod offer_type;
pub mod paths;
pub mod playnext;
pub mod price;
pub mod price_history;
pub mod universal_ids;
pub mod universal_offer;
pub mod url_guard;
pub mod value_tracker;
pub mod vault_doctor;

pub use bundles::{
    analyze_bundle, compare_bundles, BundleAnalysis, BundleComparison, BundleInput, BundleItemInput,
};
pub use classify::{
    classify_offer, sort_offers_by_priority, ClassificationInput, ClassificationOutcome,
};
pub use concierge::{
    answer_concierge_query, classify_concierge_query, sanitize_untrusted_game_text,
    ConciergeAnswer, ConciergeContext, ConciergeIntent, ConciergeLanguage, SanitizedText,
};
pub use deal_agent::{
    evaluate_game_fit, rank_deals, DealAgentPreferences, DealCandidate, GameFitFactor, GameFitScore,
};
pub use dlc::{
    compare_editions, detect_orphan_dlcs, evaluate_dlc_compatibility, evaluate_dlc_guardian,
    prioritize_base_and_dlc_claims, ClaimPriorityItem, DlcCheckStatus, DlcCompatibilityState,
    DlcGuardianVerdict, DlcOfferContext, EditionComparison, EditionDelta, EditionInfo, EditionTier,
    OrphanDlcFinding, OwnedBaseGame, OwnedDlcEntry,
};
pub use domain::*;
pub use duplicates::{
    detect_duplicates, CandidateOfferCheck, DuplicateMatchDetail, DuplicateReport,
    DuplicateWarningState, OwnedGameRecord,
};
pub use error::CoreError;
pub use gamedna::{
    evaluate_game_match, normalize_title, GameDnaCandidate, GameDnaEdge, GameDnaMatchVerdict,
    GameDnaRelationType, ManualOverrideAction, MatchConfidence, MatchSignal, OverrideUndoToken,
};
pub use hardware::{
    evaluate_hardware_compatibility, GameRequirements, HardwareCompatibilityReport,
    HardwareCompatibilityState, HardwareProfile, LinuxSupportMode, OperatingSystemKind,
    RequirementTier,
};
pub use media_cache::{
    sha256_hex, validate_media_bytes, MediaCacheConfig, MediaCacheEntry, MediaCacheError,
    MediaCacheStats, MediaImageFormat, SafeMediaCache, ValidatedImageMeta, DEFAULT_MAX_DIMENSION,
    DEFAULT_MAX_DOWNLOAD_BYTES, DEFAULT_MEDIA_CACHE_BUDGET_BYTES,
};
pub use offer_type::{OfferEvidence, OfferKind, OfferTrustLevel, OfferType};
pub use playnext::{
    pick_random_playnext, recommend_playnext, BacklogCandidate, BacklogStatus, PlayMood,
    PlayNextQuery, PlayNextRecommendation, SessionLength,
};
pub use price::{parse_price_minor_units, verifiable_savings_minor, PriceStatus};
pub use price_history::{
    summarize_price_history, HeuristicForecast, PriceHistorySummary, PriceObservation,
};
pub use universal_ids::*;
pub use universal_offer::*;
pub use value_tracker::{
    compute_value_summary, ValueEntry, ValueTrackerSummary, NON_RESALE_DISCLAIMER,
};
pub use vault_doctor::{
    run_vault_doctor, HealthCheckKind, HealthCheckResult, HealthSeverity, ReversibleRecommendation,
    VaultDoctorReport, VaultHealthSnapshot,
};
