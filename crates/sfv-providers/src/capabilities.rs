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

        reg.set(
            StoreId::Epic,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Epic Games Store free promotions discovery".into(),
        );

        reg.set(
            StoreId::Gog,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "GOG free catalog discovery".into(),
        );

        reg.set(
            StoreId::ItchIo,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "itch.io free games discovery".into(),
        );

        reg.set(
            StoreId::AmazonGaming,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "Amazon Prime Gaming free games discovery".into(),
        );

        reg.set(
            StoreId::IndieGala,
            Capability::Discovery,
            CapabilityStatus::Supported,
            "IndieGala Freebies discovery".into(),
        );

        // Non-Steam integrations are not implemented. Missing entries resolve to Unsupported.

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
