use sfv_core::StoreId;
use sfv_providers::{Capability, CapabilityStatus, StoreCapabilityRegistry};

#[test]
fn steam_auto_claim_remains_unsupported() {
    let registry = StoreCapabilityRegistry::new();
    let (status, note) = registry.get_capability(StoreId::Steam, Capability::AutoClaim);
    assert_eq!(status, CapabilityStatus::Unsupported);
    assert!(note.contains("AUTO_CLAIM_UNSUPPORTED"));
}

macro_rules! store_discovery_supported_test {
    ($name:ident, $store:expr) => {
        #[test]
        fn $name() {
            let registry = StoreCapabilityRegistry::new();
            let capabilities = registry.list_for_store(&$store);
            assert_eq!(capabilities.len(), 7);
            for info in capabilities {
                assert_eq!(info.store_id, $store);
                if info.capability == Capability::Discovery {
                    assert_eq!(info.status, CapabilityStatus::Supported);
                } else {
                    assert_eq!(info.status, CapabilityStatus::Unsupported);
                }
                assert!(!info.note.trim().is_empty());
            }
        }
    };
}

store_discovery_supported_test!(epic_discovery_supported, StoreId::Epic);
store_discovery_supported_test!(gog_discovery_supported, StoreId::Gog);
store_discovery_supported_test!(amazon_discovery_supported, StoreId::AmazonGaming);
store_discovery_supported_test!(itch_discovery_supported, StoreId::ItchIo);
store_discovery_supported_test!(indiegala_discovery_supported, StoreId::IndieGala);
