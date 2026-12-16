use sfv_core::{AccountId, OfferId, StoreId};
use sfv_providers::{
    AmazonGamingAdapter, ClaimMode, EpicStoreAdapter, GogStoreAdapter, IndieGalaAdapter,
    ItchIoAdapter, StoreAdapter,
};

#[tokio::test]
async fn test_multistore_adapters_execution() {
    let epic = EpicStoreAdapter::new();
    assert_eq!(epic.store_id(), StoreId::Epic);
    assert_eq!(epic.display_name(), "Epic Games Store");

    let epic_offers = epic.discover_offers("US").await.unwrap();
    assert!(!epic_offers.is_empty());
    assert_eq!(epic_offers[0].store_id, StoreId::Epic);
    assert!(epic_offers[0].is_free_claimable());

    let epic_lib = epic
        .import_library(&AccountId::new("test-acc"))
        .await
        .unwrap();
    assert!(!epic_lib.is_empty());

    let epic_claim = epic
        .execute_claim(&OfferId::new("epic-free-weekly-sample"), ClaimMode::DryRun)
        .await
        .unwrap();
    assert!(epic_claim.success);

    // GOG
    let gog = GogStoreAdapter::new();
    assert_eq!(gog.store_id(), StoreId::Gog);
    let gog_offers = gog.discover_offers("US").await.unwrap();
    assert!(!gog_offers.is_empty());

    // Amazon
    let amazon = AmazonGamingAdapter::new();
    assert_eq!(amazon.store_id(), StoreId::AmazonGaming);
    let amazon_offers = amazon.discover_offers("US").await.unwrap();
    assert!(!amazon_offers.is_empty());

    // itch.io
    let itch = ItchIoAdapter::new();
    assert_eq!(itch.store_id(), StoreId::ItchIo);
    let itch_offers = itch.discover_offers("US").await.unwrap();
    assert!(!itch_offers.is_empty());

    // IndieGala
    let indiegala = IndieGalaAdapter::new();
    assert_eq!(indiegala.store_id(), StoreId::IndieGala);
    let indiegala_offers = indiegala.discover_offers("US").await.unwrap();
    assert!(!indiegala_offers.is_empty());
}
