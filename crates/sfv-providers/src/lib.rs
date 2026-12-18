pub mod amazon;
pub mod capabilities;
pub mod epic;
pub mod error;
pub mod feeds;
pub mod gamerpower;
pub mod gog;
pub mod http;
pub mod indiegala;
pub mod itad;
pub mod itch;
pub mod registry;
pub mod steam_store;
pub mod traits;

pub use amazon::AmazonGamingAdapter;
pub use capabilities::{
    Capability, CapabilityStatus, StoreCapabilityInfo, StoreCapabilityRegistry,
};
pub use epic::EpicStoreAdapter;
pub use error::ProviderError;
pub use feeds::AuthorizedFeedProvider;
pub use gamerpower::GamerPowerProvider;
pub use gog::GogStoreAdapter;
pub use indiegala::IndieGalaAdapter;
pub use itad::ItadProvider;
pub use itch::ItchIoAdapter;
pub use registry::{ProviderRegistry, ScanSummary, StoreDoctorReport};
pub use steam_store::SteamStoreProvider;
pub use traits::{ClaimMode, ClaimResult, OfferProvider, ProviderHealthReport, StoreAdapter};
