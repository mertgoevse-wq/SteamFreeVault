use sfv_core::universal_ids::*;
use sfv_core::universal_offer::*;

#[test]
fn test_universal_offer_pricing() {
    let offer = UniversalOffer {
        id: OfferId::new("epic-free-game-1"),
        store_id: StoreId::Epic,
        license_type: LicenseType::FreeToKeep,
        original_price_cents: 1999,
        current_price_cents: 0,
        currency: "USD".to_string(),
        verified: true,
        ..Default::default()
    };
    assert!(offer.is_free_claimable());

    let paid_offer = UniversalOffer {
        id: OfferId::new("paid-game-1"),
        store_id: StoreId::Steam,
        license_type: LicenseType::Permanent,
        original_price_cents: 5999,
        current_price_cents: 1500,
        currency: "USD".to_string(),
        verified: true,
        ..Default::default()
    };
    assert!(!paid_offer.is_free_claimable());
}
