pub mod classify;
pub mod domain;
pub mod error;
pub mod logging;
pub mod paths;
pub mod url_guard;

pub use classify::{
    classify_offer, sort_offers_by_priority, ClassificationInput, ClassificationOutcome,
};
pub use domain::*;
pub use error::CoreError;
