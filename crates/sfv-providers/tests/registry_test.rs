use sfv_core::StoreId;
use sfv_providers::{Capability, CapabilityStatus, StoreCapabilityRegistry};

#[test]
fn test_store_capabilities() {
    let registry = StoreCapabilityRegistry::new();

    // Check Steam auto claim capability (must be unsupported due to invariant AUTO_CLAIM_UNSUPPORTED)
    let (status, note) = registry.get_capability(StoreId::Steam, Capability::AutoClaim);
    assert_eq!(status, CapabilityStatus::Unsupported);
    assert!(note.contains("AUTO_CLAIM_UNSUPPORTED") || note.contains("Valve"));

    // Check Epic discovery
    let (status_epic, _) = registry.get_capability(StoreId::Epic, Capability::Discovery);
    assert_eq!(status_epic, CapabilityStatus::Supported);

    // List all capabilities for GOG
    let gog_caps = registry.list_for_store(&StoreId::Gog);
    assert!(!gog_caps.is_empty());
    assert!(gog_caps
        .iter()
        .any(|c| c.capability == Capability::DrmFreeDownload
            && c.status == CapabilityStatus::Supported));
}
