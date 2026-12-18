use sfv_core::StoreId;
use sfv_providers::{Capability, CapabilityStatus, StoreCapabilityRegistry};

#[test]
fn steam_auto_claim_remains_unsupported() {
    let registry = StoreCapabilityRegistry::new();
    let (status, note) = registry.get_capability(StoreId::Steam, Capability::AuthorizedAutoClaim);
    assert_eq!(status, CapabilityStatus::Unsupported);
    assert!(note.contains("AUTO_CLAIM_UNSUPPORTED"));
}

// Note: Expanded from the earlier 7-capability check to the full 11-capability
// Aurora Store Capability Matrix (OfferDiscovery, LibraryImport, AccountAuthentication,
// Metadata, PriceHistory, Wishlist, AssistedClaim, AuthorizedAutoClaim, DlcInformation,
// BundleInformation, OwnershipVerification).
#[test]
fn all_five_additional_stores_report_truthful_eleven_capability_matrix() {
    let registry = StoreCapabilityRegistry::new();

    for (store, expected_disc) in [
        (StoreId::Epic, CapabilityStatus::Supported),
        (StoreId::Gog, CapabilityStatus::Supported),
        (
            StoreId::AmazonGaming,
            CapabilityStatus::RequiresAuthorization,
        ),
        (StoreId::ItchIo, CapabilityStatus::Partial),
        (StoreId::IndieGala, CapabilityStatus::Partial),
    ] {
        let capabilities = registry.list_for_store(&store);
        assert_eq!(capabilities.len(), 11);
        let disc = capabilities
            .iter()
            .find(|c| c.capability == Capability::OfferDiscovery)
            .unwrap();
        assert_eq!(disc.status, expected_disc);
        let auto = capabilities
            .iter()
            .find(|c| c.capability == Capability::AuthorizedAutoClaim)
            .unwrap();
        assert_eq!(auto.status, CapabilityStatus::Unsupported);
        for info in capabilities {
            assert_ne!(info.note.trim(), "");
        }
    }
}
