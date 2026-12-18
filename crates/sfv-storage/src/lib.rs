pub mod aurora_accounts;
pub mod aurora_intelligence;
pub mod backup;
pub mod claims;
pub mod dlc_storage;
pub mod error;
pub mod migrations;
pub mod offers;
pub mod providers;
pub mod settings;
pub mod stats;
pub mod store;

pub use aurora_accounts::{AuroraProfile, NewStoreAccount, StoreAccountRecord};
pub use aurora_intelligence::{
    BacklogEntryRecord, BundleItemRecord, BundleRecord, CanonicalGameRecord,
    ClaimEvidenceHistoryRecord, CollectionRecord, DbIntegrityReport, DealAgentPreferencesRecord,
    GameDnaRelationRecord, GameJournalEntryRecord, MediaCacheIndexRecord, NotificationCenterRecord,
    PriceObservationRecord, ReversibleActionRecord, SavedFilterRecord, YearInGamingSummary,
};
pub use dlc_storage::DlcGuardianStatusRecord;
pub use error::StorageError;
pub use offers::{dedup_key_for, OfferFilter};
pub use store::VaultStore;
