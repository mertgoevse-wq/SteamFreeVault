use sfv_core::StoreId;
use sfv_providers::{Capability, CapabilityStatus, StoreCapabilityRegistry};

#[test]
fn steam_auto_claim_remains_unsupported() {
    let registry = StoreCapabilityRegistry::new();
    let (status, note) = registry.get_capability(StoreId::Steam, Capability::AutoClaim);
    assert_eq!(status, CapabilityStatus::Unsupported);
    assert!(note.contains("AUTO_CLAIM_UNSUPPORTED"));
}

macro_rules! unsupported_store_test {
    ($name:ident, $store:expr) => {
        #[test]
        fn $name() {
            let registry = StoreCapabilityRegistry::new();
            let capabilities = registry.list_for_store(&$store);
            assert_eq!(capabilities.len(), 7);
            for info in capabilities {
                assert_eq!(info.store_id, $store);
                assert_eq!(
                    info.status,
                    CapabilityStatus::Unsupported,
                    "{:?}: {}",
                    info.capability,
                    info.note
                );
                assert!(!info.note.trim().is_empty());
            }
        }
    };
}

unsupported_store_test!(epic_has_no_implemented_integration, StoreId::Epic);
unsupported_store_test!(gog_has_no_implemented_integration, StoreId::Gog);
unsupported_store_test!(amazon_has_no_implemented_integration, StoreId::AmazonGaming);
unsupported_store_test!(itch_has_no_implemented_integration, StoreId::ItchIo);
unsupported_store_test!(indiegala_has_no_implemented_integration, StoreId::IndieGala);
