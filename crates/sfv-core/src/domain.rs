use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OfferCategory {
    FreeToKeep,
    FreeToPlay,
    FreeDlc,
    FreeBundle,
    FreeSoundtrack,
    FreeExpansion,
    FreeInGameContent,
    FreeWeekend,
    Demo,
    Playtest,
    TemporaryLicense,
    ExternalKeyGiveaway,
}

impl OfferCategory {
    /// Returns lower priority number for higher urgency categories.
    #[must_use]
    pub const fn priority_rank(self) -> u8 {
        match self {
            Self::FreeToKeep => 1,
            Self::FreeBundle => 2,
            Self::FreeExpansion => 3,
            Self::FreeDlc => 4,
            Self::FreeSoundtrack => 5,
            Self::FreeInGameContent => 6,
            Self::ExternalKeyGiveaway => 7,
            Self::FreeToPlay => 8,
            Self::FreeWeekend | Self::Demo | Self::Playtest | Self::TemporaryLicense => 99,
        }
    }

    #[must_use]
    pub const fn is_excluded_by_default(self) -> bool {
        matches!(
            self,
            Self::FreeWeekend | Self::Demo | Self::Playtest | Self::TemporaryLicense
        )
    }

    #[must_use]
    pub const fn is_permanent_license_candidate(self) -> bool {
        matches!(
            self,
            Self::FreeToKeep
                | Self::FreeDlc
                | Self::FreeBundle
                | Self::FreeSoundtrack
                | Self::FreeExpansion
                | Self::FreeInGameContent
        )
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FreeToKeep => "FREE_TO_KEEP",
            Self::FreeToPlay => "FREE_TO_PLAY",
            Self::FreeDlc => "FREE_DLC",
            Self::FreeBundle => "FREE_BUNDLE",
            Self::FreeSoundtrack => "FREE_SOUNDTRACK",
            Self::FreeExpansion => "FREE_EXPANSION",
            Self::FreeInGameContent => "FREE_IN_GAME_CONTENT",
            Self::FreeWeekend => "FREE_WEEKEND",
            Self::Demo => "DEMO",
            Self::Playtest => "PLAYTEST",
            Self::TemporaryLicense => "TEMPORARY_LICENSE",
            Self::ExternalKeyGiveaway => "EXTERNAL_KEY_GIVEAWAY",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OfferStatus {
    New,
    Available,
    Pending,
    Claimed,
    AlreadyOwned,
    BaseGameRequired,
    RegionUnavailable,
    AuthRequired,
    RateLimited,
    Expired,
    Failed,
    Unverified,
    Skipped,
    ManualActionRequired,
    ProviderUnavailable,
    AutoClaimUnsupported,
}

impl OfferStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "NEW",
            Self::Available => "AVAILABLE",
            Self::Pending => "PENDING",
            Self::Claimed => "CLAIMED",
            Self::AlreadyOwned => "ALREADY_OWNED",
            Self::BaseGameRequired => "BASE_GAME_REQUIRED",
            Self::RegionUnavailable => "REGION_UNAVAILABLE",
            Self::AuthRequired => "AUTH_REQUIRED",
            Self::RateLimited => "RATE_LIMITED",
            Self::Expired => "EXPIRED",
            Self::Failed => "FAILED",
            Self::Unverified => "UNVERIFIED",
            Self::Skipped => "SKIPPED",
            Self::ManualActionRequired => "MANUAL_ACTION_REQUIRED",
            Self::ProviderUnavailable => "PROVIDER_UNAVAILABLE",
            Self::AutoClaimUnsupported => "AUTO_CLAIM_UNSUPPORTED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OwnershipStatus {
    Owned,
    NotOwned,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Verified,
    Unverified,
    AmbiguousLicense,
    PriceMismatch,
    RegionBlocked,
    BaseGameMissing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "regions", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RegionalAvailability {
    Global,
    Restricted(Vec<String>),
    UnavailableInRegion(String),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClaimMode {
    Monitoring,
    AssistedClaim,
    AutoClaim,
}

impl ClaimMode {
    #[must_use]
    pub const fn is_supported(self) -> bool {
        !matches!(self, Self::AutoClaim)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProviderHealthStatus {
    Healthy,
    Degraded,
    RateLimited,
    Unreachable,
    NotConfigured,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationCategory {
    NewFreeGames,
    NewFreeDlcs,
    NewFreeToKeep,
    ExpiringSoon,
    ClaimSucceeded,
    ClaimFailed,
    SessionExpired,
    BaseGameMissing,
    ManualActionRequired,
    ProviderOutage,
    AppUpdateAvailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub id: String,
    pub steam_app_id: Option<u32>,
    pub steam_package_id: Option<u32>,
    pub steam_bundle_id: Option<u32>,
    pub title: String,
    pub description: String,
    pub publisher: Option<String>,
    pub developer: Option<String>,
    pub content_type: String,
    pub category: OfferCategory,
    pub original_price_cents: Option<u64>,
    pub current_price_cents: Option<u64>,
    pub currency: Option<String>,
    pub discount_percent: Option<u8>,
    pub starts_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub store_url: String,
    pub image_url: Option<String>,
    pub source_provider: String,
    pub regional_availability: RegionalAvailability,
    pub ownership_status: OwnershipStatus,
    pub required_base_app_id: Option<u32>,
    pub status: OfferStatus,
    pub last_verified_at: Option<DateTime<Utc>>,
    pub verification_status: VerificationStatus,
    pub first_seen_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimQueueItem {
    pub id: i64,
    pub offer_id: String,
    pub title: String,
    pub category: OfferCategory,
    pub store_url: String,
    pub status: OfferStatus,
    pub attempts: u32,
    pub last_error: Option<String>,
    pub is_paused: bool,
    pub is_simulated: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimHistoryEntry {
    pub id: i64,
    pub offer_id: String,
    pub title: String,
    pub category: OfferCategory,
    pub status: OfferStatus,
    pub source_provider: String,
    pub original_price_cents: Option<u64>,
    pub currency: Option<String>,
    pub reason: Option<String>,
    pub is_simulated: bool,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub offer_id: String,
    pub steam_app_id: Option<u32>,
    pub title: String,
    pub category: OfferCategory,
    pub claimed_at: DateTime<Utc>,
    pub original_price_cents: Option<u64>,
    pub currency: Option<String>,
    pub source_provider: String,
    pub ownership_status: OwnershipStatus,
    pub verification_status: VerificationStatus,
    pub store_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthlyStat {
    pub month: String,
    pub claimed_games: u64,
    pub claimed_dlcs: u64,
    pub expired_offers: u64,
    pub savings_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearlyStat {
    pub year: i32,
    pub claimed_games: u64,
    pub claimed_dlcs: u64,
    pub expired_offers: u64,
    pub savings_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderStat {
    pub provider_id: String,
    pub display_name: String,
    pub enabled: bool,
    pub configured: bool,
    pub requires_api_key: bool,
    pub health: ProviderHealthStatus,
    pub offers_found: u64,
    pub error_count: u64,
    pub success_count: u64,
    pub interval_minutes: u32,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub rate_limit_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultStatistics {
    pub total_active_offers: u64,
    pub free_to_keep_count: u64,
    pub claimed_games: u64,
    pub claimed_dlcs: u64,
    pub missed_expired: u64,
    pub verified_savings_cents: u64,
    pub savings_currency: String,
    pub monthly: Vec<MonthlyStat>,
    pub yearly: Vec<YearlyStat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthCapabilities {
    pub steam_id64: Option<String>,
    pub persona_name: Option<String>,
    pub identity_verified: bool,
    pub library_sync_available: bool,
    pub library_owned_count: Option<u64>,
    pub store_session_mode: String,
    pub auto_claim_supported: bool,
    pub auto_claim_blocker: String,
    pub storage_backend: String,
}

impl Default for AuthCapabilities {
    fn default() -> Self {
        Self {
            steam_id64: None,
            persona_name: None,
            identity_verified: false,
            library_sync_available: false,
            library_owned_count: None,
            store_session_mode: "EXTERNAL_BROWSER_ONLY".to_string(),
            auto_claim_supported: false,
            auto_claim_blocker: "Valve provides no authorized public third-party API for automatic store license claiming."
                .to_string(),
            storage_backend: "UNINITIALIZED".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub operating_mode: ClaimMode,
    pub scan_interval_minutes: u32,
    pub autostart_enabled: bool,
    pub background_mode_enabled: bool,
    pub region_code: String,
    pub language: String,
    pub theme: String,
    pub onboarding_completed: bool,
    pub quiet_hours_enabled: bool,
    pub quiet_hours_start: String,
    pub quiet_hours_end: String,
    pub notification_batching: bool,
    pub enabled_categories: Vec<OfferCategory>,
    pub enabled_notifications: Vec<NotificationCategory>,
    pub auto_check_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            operating_mode: ClaimMode::AssistedClaim,
            scan_interval_minutes: 120,
            autostart_enabled: false,
            background_mode_enabled: true,
            region_code: "DE".to_string(),
            language: "en".to_string(),
            theme: "dark".to_string(),
            onboarding_completed: false,
            quiet_hours_enabled: false,
            quiet_hours_start: "23:00".to_string(),
            quiet_hours_end: "08:00".to_string(),
            notification_batching: true,
            enabled_categories: vec![
                OfferCategory::FreeToKeep,
                OfferCategory::FreeDlc,
                OfferCategory::FreeBundle,
                OfferCategory::FreeSoundtrack,
                OfferCategory::FreeExpansion,
                OfferCategory::FreeInGameContent,
            ],
            enabled_notifications: vec![
                NotificationCategory::NewFreeGames,
                NotificationCategory::NewFreeDlcs,
                NotificationCategory::NewFreeToKeep,
                NotificationCategory::ExpiringSoon,
                NotificationCategory::ClaimSucceeded,
                NotificationCategory::ClaimFailed,
                NotificationCategory::SessionExpired,
                NotificationCategory::BaseGameMissing,
                NotificationCategory::ManualActionRequired,
                NotificationCategory::ProviderOutage,
                NotificationCategory::AppUpdateAvailable,
            ],
            auto_check_updates: true,
        }
    }
}
