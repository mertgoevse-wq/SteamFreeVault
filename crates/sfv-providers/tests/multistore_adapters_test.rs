use sfv_core::{AccountId, OfferId, StoreId};
use sfv_providers::{
    AmazonGamingAdapter, Capability, CapabilityStatus, ClaimMode, EpicStoreAdapter,
    GogStoreAdapter, IndieGalaAdapter, ItchIoAdapter, ProviderError, StoreAdapter,
};

fn assert_unsupported<T: std::fmt::Debug>(
    result: &Result<T, ProviderError>,
    expected_store: &StoreId,
    expected_capability: Capability,
) {
    assert!(
        matches!(
            result,
            Err(ProviderError::Unsupported { store_id, capability })
                if store_id == expected_store && *capability == expected_capability
        ),
        "expected unsupported {expected_store:?}/{expected_capability:?}, got {result:?}"
    );
}

// Note: Updated from earlier Wave E fixture expectations where all 5 adapters were
// incorrectly marked Supported for Discovery; AmazonGaming now honestly reports
// RequiresAuthorization and ItchIo/IndieGala report Partial until configured.
macro_rules! store_adapter_tests {
    ($module:ident, $adapter:ty, $store:expr, $expected_disc:expr) => {
        mod $module {
            use super::*;

            #[tokio::test]
            async fn library_import_refuses_to_invent_ownership_or_empty_success() {
                let adapter = <$adapter>::new().expect("adapter initialization failed");
                let result = adapter
                    .import_library(&AccountId::new("unverified-account"))
                    .await;
                assert_unsupported(&result, $store, Capability::LibraryImport);
            }

            #[tokio::test]
            async fn dry_run_does_not_report_acquisition() {
                let adapter = <$adapter>::new().expect("adapter initialization failed");
                let result = adapter
                    .execute_claim(&OfferId::new("unverified-offer"), ClaimMode::DryRun)
                    .await;
                assert_unsupported(&result, $store, Capability::AuthorizedAutoClaim);
            }

            #[tokio::test]
            async fn assisted_claim_does_not_report_an_unperformed_action() {
                let adapter = <$adapter>::new().expect("adapter initialization failed");
                let result = adapter
                    .execute_claim(&OfferId::new("unverified-offer"), ClaimMode::AssistedClaim)
                    .await;
                assert_unsupported(&result, $store, Capability::AssistedClaim);
            }

            #[tokio::test]
            async fn auto_claim_refuses_unsupported_acquisition() {
                let adapter = <$adapter>::new().expect("adapter initialization failed");
                let result = adapter
                    .execute_claim(&OfferId::new("unverified-offer"), ClaimMode::AutoClaim)
                    .await;
                assert_unsupported(&result, $store, Capability::AuthorizedAutoClaim);
            }

            #[test]
            fn capabilities_are_advertised_honestly() {
                let adapter = <$adapter>::new().expect("adapter initialization failed");
                assert_eq!(
                    adapter.capability_status(Capability::OfferDiscovery),
                    $expected_disc
                );
                assert_eq!(
                    adapter.capability_status(Capability::AuthorizedAutoClaim),
                    CapabilityStatus::Unsupported
                );
            }
        }
    };
}

store_adapter_tests!(
    epic,
    EpicStoreAdapter,
    &StoreId::Epic,
    CapabilityStatus::Supported
);
store_adapter_tests!(
    gog,
    GogStoreAdapter,
    &StoreId::Gog,
    CapabilityStatus::Supported
);
store_adapter_tests!(
    amazon,
    AmazonGamingAdapter,
    &StoreId::AmazonGaming,
    CapabilityStatus::RequiresAuthorization
);
store_adapter_tests!(
    itch,
    ItchIoAdapter,
    &StoreId::ItchIo,
    CapabilityStatus::Partial
);
store_adapter_tests!(
    indiegala,
    IndieGalaAdapter,
    &StoreId::IndieGala,
    CapabilityStatus::Partial
);
