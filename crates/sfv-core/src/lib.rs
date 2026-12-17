pub mod classify;
pub mod dlc;
pub mod domain;
pub mod error;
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
pub use offer_type::OfferType;
pub use price::PriceStatus;
pub use universal_ids::*;
pub use universal_offer::*;
