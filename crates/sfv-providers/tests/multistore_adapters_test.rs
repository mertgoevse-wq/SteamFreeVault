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

macro_rules! unsupported_adapter_tests {
    ($module:ident, $adapter:ty, $store:expr) => {
        mod $module {
            use super::*;

            #[tokio::test]
            async fn discovery_refuses_to_invent_offers() {
                let result = <$adapter>::new().discover_offers("US").await;
                assert_unsupported(&result, $store, Capability::Discovery);
            }

            #[tokio::test]
            async fn library_import_refuses_to_invent_ownership_or_empty_success() {
                let result = <$adapter>::new()
                    .import_library(&AccountId::new("unverified-account"))
                    .await;
                assert_unsupported(&result, $store, Capability::LibraryImport);
            }

            #[tokio::test]
            async fn dry_run_does_not_report_acquisition() {
                let result = <$adapter>::new()
                    .execute_claim(&OfferId::new("unverified-offer"), ClaimMode::DryRun)
                    .await;
                assert_unsupported(&result, $store, Capability::AutoClaim);
            }

            #[tokio::test]
            async fn assisted_claim_does_not_report_an_unperformed_action() {
                let result = <$adapter>::new()
                    .execute_claim(&OfferId::new("unverified-offer"), ClaimMode::AssistedClaim)
                    .await;
                assert_unsupported(&result, $store, Capability::AssistedClaim);
            }

            #[tokio::test]
            async fn auto_claim_refuses_unsupported_acquisition() {
                let result = <$adapter>::new()
                    .execute_claim(&OfferId::new("unverified-offer"), ClaimMode::AutoClaim)
                    .await;
                assert_unsupported(&result, $store, Capability::AutoClaim);
            }

            #[test]
            fn unimplemented_capabilities_are_not_advertised() {
                let adapter = <$adapter>::new();
                for capability in [
                    Capability::Discovery,
                    Capability::LibraryImport,
                    Capability::Authentication,
                    Capability::AutoClaim,
                    Capability::AssistedClaim,
                    Capability::DrmFreeDownload,
                    Capability::KeyRedemption,
                ] {
                    assert_eq!(
                        adapter.capability_status(capability),
                        CapabilityStatus::Unsupported,
                        "{capability:?}"
                    );
                }
            }
        }
    };
}

unsupported_adapter_tests!(epic, EpicStoreAdapter, &StoreId::Epic);
unsupported_adapter_tests!(gog, GogStoreAdapter, &StoreId::Gog);
unsupported_adapter_tests!(amazon, AmazonGamingAdapter, &StoreId::AmazonGaming);
unsupported_adapter_tests!(itch, ItchIoAdapter, &StoreId::ItchIo);
unsupported_adapter_tests!(indiegala, IndieGalaAdapter, &StoreId::IndieGala);
