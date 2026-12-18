use serde::{Deserialize, Serialize};
use sfv_core::StoreId;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    OfferDiscovery,
    LibraryImport,
    AccountAuthentication,
    Metadata,
    PriceHistory,
    Wishlist,
    AssistedClaim,
    AuthorizedAutoClaim,
    DlcInformation,
    BundleInformation,
    OwnershipVerification,
}

impl Capability {
    #[must_use]
    pub const fn all() -> [Self; 11] {
        [
            Self::OfferDiscovery,
            Self::LibraryImport,
            Self::AccountAuthentication,
            Self::Metadata,
            Self::PriceHistory,
            Self::Wishlist,
            Self::AssistedClaim,
            Self::AuthorizedAutoClaim,
            Self::DlcInformation,
            Self::BundleInformation,
            Self::OwnershipVerification,
        ]
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Supported,
    Partial,
    Experimental,
    Unsupported,
    RequiresAuthorization,
    TemporarilyUnavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreCapabilityInfo {
    pub store_id: StoreId,
    pub capability: Capability,
    pub status: CapabilityStatus,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct StoreCapabilityRegistry {
    capabilities: std::collections::HashMap<(StoreId, Capability), (CapabilityStatus, String)>,
}

impl Default for StoreCapabilityRegistry {
    fn default() -> Self {
        let mut reg = Self {
            capabilities: std::collections::HashMap::new(),
        };
        Self::register_steam_capabilities(&mut reg);
        Self::register_partner_capabilities(&mut reg);
        Self::register_extension_targets(&mut reg);
        reg
    }
}

impl StoreCapabilityRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn register_steam_capabilities(reg: &mut Self) {
        // Steam
        reg.set(
            StoreId::Steam,
            Capability::OfferDiscovery,
            CapabilityStatus::Supported,
            "Steam store featured specials and appdetails verification".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::LibraryImport,
            CapabilityStatus::RequiresAuthorization,
            "Requires Steam OpenID plus user Steam Web API key (GetOwnedGames)".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::AccountAuthentication,
            CapabilityStatus::Supported,
            "Official Steam OpenID 2.0 loopback verification".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::Metadata,
            CapabilityStatus::Supported,
            "Steam store appdetails JSON metadata".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::PriceHistory,
            CapabilityStatus::Partial,
            "Local price observations plus optional user ITAD API key".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::Wishlist,
            CapabilityStatus::Partial,
            "Local Aurora wishlist tracking; direct Steam wishlist sync requires public profile"
                .into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Guided browser claim with sfv_core::url_guard validation".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::AuthorizedAutoClaim,
            CapabilityStatus::Unsupported,
            "AUTO_CLAIM_UNSUPPORTED: Valve provides no authorized public claim API".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::DlcInformation,
            CapabilityStatus::Supported,
            "Fullgame base-app extraction via Steam appdetails".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::BundleInformation,
            CapabilityStatus::Partial,
            "Manual/authorized bundle analysis in Aurora Bundle Intelligence".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::OwnershipVerification,
            CapabilityStatus::RequiresAuthorization,
            "Verified via GetOwnedGames when Steam Web API key is configured".into(),
        );
    }

    fn register_partner_capabilities(reg: &mut Self) {
        // Epic Games Store
        reg.set(
            StoreId::Epic,
            Capability::OfferDiscovery,
            CapabilityStatus::Supported,
            "Official Epic freeGamesPromotions static JSON catalog".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::Metadata,
            CapabilityStatus::Partial,
            "Title, keyImages, price breakdown, and active promotion window".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Validated HTTPS store.epicgames.com page open for manual user claim".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::AuthorizedAutoClaim,
            CapabilityStatus::Unsupported,
            "AUTO_CLAIM_UNSUPPORTED: Epic provides no authorized third-party auto-claim API".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::LibraryImport,
            CapabilityStatus::Partial,
            "Manual or exported JSON library import via Vault Passport".into(),
        );

        // GOG
        reg.set(
            StoreId::Gog,
            Capability::OfferDiscovery,
            CapabilityStatus::Supported,
            "Official catalog.gog.com v1 catalog query with decimal price parsing".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::Metadata,
            CapabilityStatus::Partial,
            "Catalog title, cover, base/final decimal pricing, and OS tags".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Validated HTTPS gog.com page open for manual user claim".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::AuthorizedAutoClaim,
            CapabilityStatus::Unsupported,
            "AUTO_CLAIM_UNSUPPORTED: GOG provides no authorized third-party auto-claim API".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::LibraryImport,
            CapabilityStatus::Partial,
            "Manual or exported JSON library import via Vault Passport".into(),
        );

        // Amazon Prime Gaming
        reg.set(
            StoreId::AmazonGaming,
            Capability::OfferDiscovery,
            CapabilityStatus::RequiresAuthorization,
            "No public unauthenticated JSON catalog; configure an authorized feed or GamerPower PC scope".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::AuthorizedAutoClaim,
            CapabilityStatus::Unsupported,
            "AUTO_CLAIM_UNSUPPORTED: no authorized third-party claim API".into(),
        );

        // itch.io
        reg.set(
            StoreId::ItchIo,
            Capability::OfferDiscovery,
            CapabilityStatus::Partial,
            "Requires configured authorized JSON/RSS endpoint or GamerPower itch platform scope"
                .into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::AuthorizedAutoClaim,
            CapabilityStatus::Unsupported,
            "AUTO_CLAIM_UNSUPPORTED: no authorized third-party claim API".into(),
        );

        // IndieGala
        reg.set(
            StoreId::IndieGala,
            Capability::OfferDiscovery,
            CapabilityStatus::Partial,
            "Requires configured authorized JSON/RSS endpoint or GamerPower PC platform scope"
                .into(),
        );
        reg.set(
            StoreId::IndieGala,
            Capability::AuthorizedAutoClaim,
            CapabilityStatus::Unsupported,
            "AUTO_CLAIM_UNSUPPORTED: no authorized third-party claim API".into(),
        );
    }

    fn register_extension_targets(reg: &mut Self) {
        // Documented future extension targets remain honestly Unsupported.
        for store in [
            StoreId::HumbleBundle,
            StoreId::Fanatical,
            StoreId::Xbox,
            StoreId::MicrosoftStore,
            StoreId::Ubisoft,
            StoreId::Ea,
            StoreId::BattleNet,
        ] {
            reg.set(
                store,
                Capability::OfferDiscovery,
                CapabilityStatus::Unsupported,
                "Extension target: no direct connector shipped yet".into(),
            );
        }
    }

    pub fn set(
        &mut self,
        store_id: StoreId,
        capability: Capability,
        status: CapabilityStatus,
        note: String,
    ) {
        self.capabilities
            .insert((store_id, capability), (status, note));
    }

    #[must_use]
    pub fn get_capability(
        &self,
        store_id: StoreId,
        capability: Capability,
    ) -> (CapabilityStatus, String) {
        self.capabilities
            .get(&(store_id, capability))
            .cloned()
            .unwrap_or((
                CapabilityStatus::Unsupported,
                "Not implemented or unsupported".into(),
            ))
    }

    #[must_use]
    pub fn list_for_store(&self, store_id: &StoreId) -> Vec<StoreCapabilityInfo> {
        let mut result = Vec::with_capacity(Capability::all().len());
        for cap in Capability::all() {
            let (status, note) = self.get_capability(store_id.clone(), cap);
            result.push(StoreCapabilityInfo {
                store_id: store_id.clone(),
                capability: cap,
                status,
                note,
            });
        }
        result
    }
}
