pub mod classify;
pub mod dlc;
pub mod domain;
pub mod error;
pub mod gamedna;
pub mod logging;
pub mod offer_type;
pub mod paths;
pub mod price;
pub mod universal_ids;
pub mod universal_offer;
pub mod url_guard;

pub use classify::{
    classify_offer, sort_offers_by_priority, ClassificationInput, ClassificationOutcome,
};
pub use dlc::{evaluate_dlc_compatibility, DlcCompatibilityState};
pub use domain::*;
pub use error::CoreError;
pub use gamedna::{
    evaluate_game_match, normalize_title, GameDnaCandidate, GameDnaEdge, GameDnaMatchVerdict,
    GameDnaRelationType, ManualOverrideAction, MatchConfidence, MatchSignal, OverrideUndoToken,
};
pub use offer_type::{OfferEvidence, OfferKind, OfferTrustLevel, OfferType};
pub use price::{parse_price_minor_units, verifiable_savings_minor, PriceStatus};
pub use universal_ids::*;
pub use universal_offer::*;
