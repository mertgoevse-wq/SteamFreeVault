use crate::UniversalOffer;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DlcCompatibilityState {
    Compatible,
    AlreadyOwned,
    BaseGameRequired,
    FreeDlcAvailable,
    UnknownCompatibility,
    VerificationRequired,
}

#[must_use]
pub fn evaluate_dlc_compatibility<S: std::hash::BuildHasher>(
    offer: &UniversalOffer,
    owned_product_ids: &HashSet<String, S>,
    required_base_product_id: Option<&str>,
) -> DlcCompatibilityState {
    if owned_product_ids.contains(&offer.product_id.to_string()) {
        return DlcCompatibilityState::AlreadyOwned;
    }

    if let Some(base_id) = required_base_product_id {
        if !owned_product_ids.contains(base_id) {
            return DlcCompatibilityState::BaseGameRequired;
        }
    }

    DlcCompatibilityState::Compatible
}
