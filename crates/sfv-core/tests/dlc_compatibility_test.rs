use sfv_core::dlc::{evaluate_dlc_compatibility, DlcCompatibilityState};
use sfv_core::{LicenseType, StoreId, UniversalOffer};
use std::collections::HashSet;

#[test]
fn evaluates_base_game_required_when_base_unowned() {
    let offer = UniversalOffer {
        license_type: LicenseType::Dlc,
        store_id: StoreId::Steam,
        ..Default::default()
    };

    let owned_games = HashSet::new();
    let state = evaluate_dlc_compatibility(&offer, &owned_games, Some("730"));
    assert_eq!(state, DlcCompatibilityState::BaseGameRequired);
}
