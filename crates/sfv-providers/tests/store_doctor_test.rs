use std::sync::Arc;

use sfv_core::{AppSettings, StoreId};
use sfv_providers::{
    Capability, CapabilityStatus, EpicStoreAdapter, GamerPowerProvider, OfferProvider,
    ProviderRegistry, StoreCapabilityRegistry,
};
use sfv_storage::VaultStore;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn capability_registry_covers_all_eleven_capabilities_and_extension_stores() {
    let reg = StoreCapabilityRegistry::new();
    let steam_caps = reg.list_for_store(&StoreId::Steam);
    assert_eq!(steam_caps.len(), 11);

    for cap in [
        Capability::OfferDiscovery,
        Capability::LibraryImport,
        Capability::AccountAuthentication,
        Capability::Metadata,
        Capability::PriceHistory,
        Capability::Wishlist,
        Capability::AssistedClaim,
        Capability::AuthorizedAutoClaim,
        Capability::DlcInformation,
        Capability::BundleInformation,
        Capability::OwnershipVerification,
    ] {
        assert!(steam_caps.iter().any(|c| c.capability == cap));
    }

    let (auto_status, note) = reg.get_capability(StoreId::Steam, Capability::AuthorizedAutoClaim);
    assert_eq!(auto_status, CapabilityStatus::Unsupported);
    assert!(note.contains("AUTO_CLAIM_UNSUPPORTED"));

    for ext in [
        StoreId::HumbleBundle,
        StoreId::Fanatical,
        StoreId::Xbox,
        StoreId::MicrosoftStore,
        StoreId::Ubisoft,
        StoreId::Ea,
        StoreId::BattleNet,
    ] {
        let (status, _) = reg.get_capability(ext, Capability::OfferDiscovery);
        assert_eq!(status, CapabilityStatus::Unsupported);
    }

    assert_eq!(
        reg.get_capability(StoreId::AmazonGaming, Capability::OfferDiscovery)
            .0,
        CapabilityStatus::RequiresAuthorization
    );
    assert_eq!(
        reg.get_capability(StoreId::ItchIo, Capability::OfferDiscovery)
            .0,
        CapabilityStatus::Partial
    );
}

#[tokio::test]
async fn shared_registry_builds_nine_providers_and_isolates_outages() {
    let settings = AppSettings::default();
    let shared = ProviderRegistry::build_shared(&settings, None).unwrap();
    let store = VaultStore::open_in_memory().unwrap();
    shared.sync_provider_metadata(&store).unwrap();
    let registered = store.list_providers().unwrap();
    assert_eq!(registered.len(), 9);

    let ok_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string(include_str!(
            "../../../tests/fixtures/gamerpower_steam.json"
        )))
        .mount(&ok_server)
        .await;

    let broken_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).set_body_string("down"))
        .mount(&broken_server)
        .await;

    let gp = Arc::new(GamerPowerProvider::new(Some(ok_server.uri())).unwrap());
    let epic_broken = Arc::new(
        EpicStoreAdapter::new()
            .unwrap()
            .with_base_url(broken_server.uri()),
    );

    let isolated: Vec<Arc<dyn OfferProvider>> = vec![gp, epic_broken];
    let reg = ProviderRegistry::new(isolated, None);
    let summary = reg.run_scan(&store, "DE", false, None).await.unwrap();
    assert_eq!(summary.providers_succeeded, 1);
    assert_eq!(summary.providers_failed, 1);
    assert!(summary.inserted >= 1);

    let doctor = reg.store_doctor_report(&store);
    assert_eq!(doctor.len(), 2);
    let epic_doc = doctor.iter().find(|d| d.provider_id == "epic").unwrap();
    assert!(epic_doc.last_error.is_some());
}
