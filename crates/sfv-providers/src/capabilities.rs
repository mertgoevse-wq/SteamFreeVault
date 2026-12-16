use serde::{Deserialize, Serialize};
use sfv_core::StoreId;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Discovery,
    LibraryImport,
    Authentication,
    AutoClaim,
    AssistedClaim,
    DrmFreeDownload,
    KeyRedemption,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Supported,
    Unsupported,
    NotConfigured,
    AuthRequired,
    UserActionRequired,
    SubscriptionRequired,
    TemporarilyUnavailable,
    VerificationRequired,
    Experimental,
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
    #[allow(clippy::too_many_lines)]
    fn default() -> Self {
        let mut reg = Self {
            capabilities: std::collections::HashMap::new(),
        };

        // Steam capabilities
        reg.set(
            StoreId::Steam,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Steam store featured & specials discovery".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::LibraryImport,
            CapabilityStatus::Supported,
            "Local and API owned games import".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::Authentication,
            CapabilityStatus::Supported,
            "Steam OpenID authentication".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::AutoClaim,
            CapabilityStatus::Unsupported,
            "Valve does not offer an authorized auto-claim API (AUTO_CLAIM_UNSUPPORTED)".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Assisted claim via browser / store protocol validation".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::DrmFreeDownload,
            CapabilityStatus::Unsupported,
            "Steam requires Steam client".into(),
        );
        reg.set(
            StoreId::Steam,
            Capability::KeyRedemption,
            CapabilityStatus::Supported,
            "Steam product key activation".into(),
        );

        // Epic Games capabilities
        reg.set(
            StoreId::Epic,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Epic free weekly games discovery".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::LibraryImport,
            CapabilityStatus::Supported,
            "Epic library import via token / session".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::Authentication,
            CapabilityStatus::Supported,
            "Epic OAuth / Auth session".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::AutoClaim,
            CapabilityStatus::Supported,
            "Automated claim for free weekly Epic games".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Assisted browser web claim".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::DrmFreeDownload,
            CapabilityStatus::Unsupported,
            "Epic requires Epic Launcher".into(),
        );
        reg.set(
            StoreId::Epic,
            Capability::KeyRedemption,
            CapabilityStatus::Unsupported,
            "Epic key redemption not supported via API".into(),
        );

        // GOG capabilities
        reg.set(
            StoreId::Gog,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "GOG store specials and freebies".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::LibraryImport,
            CapabilityStatus::Supported,
            "GOG library import".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::Authentication,
            CapabilityStatus::Supported,
            "GOG OAuth / login session".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::AutoClaim,
            CapabilityStatus::Supported,
            "Automated GOG freebie claim".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Assisted browser claim".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::DrmFreeDownload,
            CapabilityStatus::Supported,
            "GOG offline installer downloads".into(),
        );
        reg.set(
            StoreId::Gog,
            Capability::KeyRedemption,
            CapabilityStatus::Supported,
            "GOG key redemption".into(),
        );

        // Amazon Gaming capabilities
        reg.set(
            StoreId::AmazonGaming,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Prime Gaming free offers discovery".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::LibraryImport,
            CapabilityStatus::Supported,
            "Prime Gaming entitlement sync".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::Authentication,
            CapabilityStatus::Supported,
            "Amazon login session".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::AutoClaim,
            CapabilityStatus::Supported,
            "Prime Gaming auto claim".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Assisted Prime claim".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::DrmFreeDownload,
            CapabilityStatus::Supported,
            "Direct executable / installer downloads".into(),
        );
        reg.set(
            StoreId::AmazonGaming,
            Capability::KeyRedemption,
            CapabilityStatus::Supported,
            "Third-party key extraction".into(),
        );

        // itch.io capabilities
        reg.set(
            StoreId::ItchIo,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "itch.io free sales and bundles".into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::LibraryImport,
            CapabilityStatus::Supported,
            "itch.io library sync".into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::Authentication,
            CapabilityStatus::Supported,
            "itch.io API key".into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::AutoClaim,
            CapabilityStatus::Supported,
            "itch.io free claim".into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::AssistedClaim,
            CapabilityStatus::Supported,
            "Assisted web claim".into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::DrmFreeDownload,
            CapabilityStatus::Supported,
            "Direct DRM-free downloads".into(),
        );
        reg.set(
            StoreId::ItchIo,
            Capability::KeyRedemption,
            CapabilityStatus::Supported,
            "itch.io download key redemption".into(),
        );

        reg
    }
}

impl StoreCapabilityRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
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
        let mut result = Vec::new();
        let capabilities = vec![
            Capability::Discovery,
            Capability::LibraryImport,
            Capability::Authentication,
            Capability::AutoClaim,
            Capability::AssistedClaim,
            Capability::DrmFreeDownload,
            Capability::KeyRedemption,
        ];
        for cap in capabilities {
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
