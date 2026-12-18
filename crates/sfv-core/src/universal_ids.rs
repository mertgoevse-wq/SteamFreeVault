use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreId {
    Steam,
    Epic,
    Gog,
    AmazonGaming,
    ItchIo,
    IndieGala,
    Fanatical,
    HumbleBundle,
    Ubisoft,
    Ea,
    BattleNet,
    MicrosoftStore,
    Xbox,
    LegacyGames,
    ZoomPlatform,
    #[serde(untagged)]
    Other(String),
}

impl std::fmt::Display for StoreId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreId::Steam => write!(f, "steam"),
            StoreId::Epic => write!(f, "epic"),
            StoreId::Gog => write!(f, "gog"),
            StoreId::AmazonGaming => write!(f, "amazon_gaming"),
            StoreId::ItchIo => write!(f, "itch_io"),
            StoreId::IndieGala => write!(f, "indiegala"),
            StoreId::Fanatical => write!(f, "fanatical"),
            StoreId::HumbleBundle => write!(f, "humble_bundle"),
            StoreId::Ubisoft => write!(f, "ubisoft"),
            StoreId::Ea => write!(f, "ea"),
            StoreId::BattleNet => write!(f, "battlenet"),
            StoreId::MicrosoftStore => write!(f, "microsoft_store"),
            StoreId::Xbox => write!(f, "xbox"),
            StoreId::LegacyGames => write!(f, "legacy_games"),
            StoreId::ZoomPlatform => write!(f, "zoom_platform"),
            StoreId::Other(s) => write!(f, "{s}"),
        }
    }
}

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

define_id!(DiscoverySourceId);
define_id!(MetadataProviderId);
define_id!(RedemptionPlatformId);
define_id!(AccountId);
define_id!(ProductId);
define_id!(ExternalProductId);
define_id!(OfferId);
define_id!(EntitlementId);
define_id!(PromotionId);
define_id!(CanonicalGameId);
define_id!(EditionId);
define_id!(BundleId);
define_id!(FranchiseId);
define_id!(DeveloperId);
define_id!(PublisherId);
define_id!(ProfileId);
define_id!(HardwareProfileId);
