#![allow(clippy::unwrap_used)]

use chrono::{Duration, Utc};
use sfv_core::dlc::{evaluate_dlc_compatibility, DlcCompatibilityState};
use sfv_core::{
    Offer, OfferCategory, OfferStatus, OwnershipStatus, RegionalAvailability, StoreId,
    VerificationStatus,
};
use sfv_storage::{DlcGuardianStatusRecord, VaultStore};
use std::collections::HashSet;

fn sample_offer(id: &str, app_id: Option<u32>, cat: OfferCategory, provider: &str) -> Offer {
    let now = Utc::now();
    Offer {
        id: id.to_string(),
        steam_app_id: app_id,
        steam_package_id: None,
        steam_bundle_id: None,
        title: format!("Sample Title {id}"),
        description: "Free promotion on Steam.".to_string(),
        publisher: Some("Publisher".to_string()),
        developer: Some("Developer".to_string()),
        content_type: "dlc".to_string(),
        category: cat,
        original_price_cents: Some(499),
        current_price_cents: Some(0),
        currency: Some("EUR".to_string()),
        discount_percent: Some(100),
        starts_at: Some(now - Duration::hours(1)),
        expires_at: Some(now + Duration::hours(24)),
        store_url: format!(
            "https://store.steampowered.com/app/{}/",
            app_id.unwrap_or(100)
        ),
        image_url: None,
        source_provider: provider.to_string(),
        regional_availability: RegionalAvailability::Global,
        ownership_status: OwnershipStatus::NotOwned,
        required_base_app_id: Some(88888),
        status: OfferStatus::Available,
        last_verified_at: Some(now),
        verification_status: VerificationStatus::Verified,
        first_seen_at: now,
        updated_at: now,
    }
}

#[test]
fn test_dlc_storage_roundtrip() {
    let store = VaultStore::open_in_memory().unwrap();
    let now = Utc::now();

    let offer = sample_offer(
        "dlc-offer-1",
        Some(99999),
        OfferCategory::FreeDlc,
        "steam_store",
    );
    store.upsert_offers(std::slice::from_ref(&offer)).unwrap();

    let owned_games = HashSet::new();
    let state = evaluate_dlc_compatibility(
        &sfv_core::UniversalOffer {
            id: sfv_core::OfferId::new("dlc-offer-1"),
            store_id: StoreId::Steam,
            product_id: sfv_core::ProductId::new("99999"),
            title: offer.title.clone(),
            license_type: sfv_core::LicenseType::Dlc,
            original_price_cents: 499,
            current_price_cents: 0,
            currency: "EUR".to_string(),
            region: "GLOBAL".to_string(),
            verified: true,
            start_time: None,
            end_time: None,
            discovery_source: None,
            redemption_platform: None,
            ..Default::default()
        },
        &owned_games,
        Some("88888"),
    );
    assert_eq!(state, DlcCompatibilityState::BaseGameRequired);

    let record = DlcGuardianStatusRecord {
        offer_id: offer.id.clone(),
        store_id: StoreId::Steam,
        product_id: "99999".to_string(),
        compatibility_state: state,
        required_base_product_id: Some("88888".to_string()),
        base_game_owned: false,
        last_checked_at: now,
    };

    store.upsert_dlc_guardian_status(&record).unwrap();

    let fetched = store.get_dlc_guardian_status(&offer.id).unwrap().unwrap();
    assert_eq!(fetched.offer_id, offer.id);
    assert_eq!(
        fetched.compatibility_state,
        DlcCompatibilityState::BaseGameRequired
    );
    assert_eq!(fetched.required_base_product_id.as_deref(), Some("88888"));
    assert!(!fetched.base_game_owned);
}
