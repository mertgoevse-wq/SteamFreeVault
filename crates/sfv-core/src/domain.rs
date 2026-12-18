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

impl Offer {
    /// Derives the typed [`crate::StoreId`] from `source_provider` and `store_url`.
    #[must_use]
    pub fn inferred_store_id(&self) -> crate::StoreId {
        let lower_url = self.store_url.to_ascii_lowercase();
        let lower_src = self.source_provider.to_ascii_lowercase();
        if lower_src == "epic" || lower_url.contains("epicgames.com") {
            crate::StoreId::Epic
        } else if lower_src == "gog" || lower_url.contains("gog.com") {
            crate::StoreId::Gog
        } else if lower_src == "amazon_gaming" || lower_url.contains("gaming.amazon.com") {
            crate::StoreId::AmazonGaming
        } else if lower_src == "itch_io" || lower_url.contains("itch.io") {
            crate::StoreId::ItchIo
        } else if lower_src == "indiegala" || lower_url.contains("indiegala.com") {
            crate::StoreId::IndieGala
        } else if lower_src == "steam_store"
            || self.steam_app_id.is_some()
            || lower_url.contains("steampowered.com")
        {
            crate::StoreId::Steam
        } else {
            crate::StoreId::Other(self.source_provider.clone())
        }
    }

    /// Returns the typed [`crate::PriceStatus`] for the current offer price without
    /// ever defaulting missing values to zero.
    #[must_use]
    pub fn price_status(&self) -> crate::PriceStatus {
        if self.category == OfferCategory::FreeToPlay {
            return crate::PriceStatus::NotApplicable;
        }
        match (self.current_price_cents, self.currency.as_deref()) {
            (Some(cents), Some(curr)) if !curr.trim().is_empty() => {
                let verified = self.verification_status == VerificationStatus::Verified;
                crate::PriceStatus::known_minor(cents, curr, verified)
            }
            (Some(0), None) if self.verification_status == VerificationStatus::Verified => {
                // Verified free storefront promotion where currency was omitted by aggregator.
                crate::PriceStatus::Unknown
            }
            _ => crate::PriceStatus::Unknown,
        }
    }

    /// Returns the typed [`crate::OfferKind`] matching this offer's category and price state.
    #[must_use]
    pub fn offer_kind(&self) -> crate::OfferKind {
        match self.category {
            OfferCategory::FreeToKeep => crate::OfferKind::FreeToKeep,
            OfferCategory::FreeToPlay => crate::OfferKind::FreeToPlay,
            OfferCategory::FreeWeekend => crate::OfferKind::FreeWeekend,
            OfferCategory::Demo | OfferCategory::Playtest | OfferCategory::TemporaryLicense => {
                crate::OfferKind::Trial
            }
            OfferCategory::FreeDlc | OfferCategory::FreeExpansion => crate::OfferKind::DlcGiveaway,
            OfferCategory::FreeBundle => crate::OfferKind::Bundle,
            OfferCategory::FreeSoundtrack | OfferCategory::FreeInGameContent => {
                crate::OfferKind::Giveaway
            }
            OfferCategory::ExternalKeyGiveaway => crate::OfferKind::ExternalKey,
        }
    }

    /// Builds an [`crate::OfferEvidence`] audit record summarizing source, validation time,
    /// trust level, and missing fields.
    #[must_use]
    pub fn evidence(&self) -> crate::OfferEvidence {
        let mut missing_fields = Vec::new();
        if self.current_price_cents.is_none() {
            missing_fields.push("current_price".to_string());
        }
        if self.original_price_cents.is_none() {
            missing_fields.push("original_price".to_string());
        }
        if self.currency.as_deref().is_none_or(|c| c.trim().is_empty()) {
            missing_fields.push("currency".to_string());
        }
        if self.expires_at.is_none() {
            missing_fields.push("ends_at".to_string());
        }
        let trust_level = match self.verification_status {
            VerificationStatus::Verified => match self.source_provider.as_str() {
                "steam_store" | "epic" | "gog" => crate::OfferTrustLevel::VerifiedStorefront,
                "authorized_feeds" => crate::OfferTrustLevel::CommunityFeed,
                _ => crate::OfferTrustLevel::AuthorizedAggregator,
            },
            _ => crate::OfferTrustLevel::Unverified,
        };
        crate::OfferEvidence {
            source: self.source_provider.clone(),
            checked_at: self.last_verified_at.unwrap_or(self.updated_at),
            starts_at: self.starts_at,
            ends_at: self.expires_at,
            trust_level,
            membership_required: if self.source_provider == "amazon_gaming" {
                Some("Amazon Prime".to_string())
            } else {
                None
            },
            tax_included: None,
            missing_fields,
        }
    }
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
    /// Additional authorized RSS/Atom feeds scanned by `AuthorizedFeedProvider`.
    /// Must be validated with `url_guard::validate_feed_url` before use.
    #[serde(default)]
    pub feed_urls: Vec<String>,
    /// `GamerPower` platform scope. Empty or `steam` keeps storefront-only offers.
    #[serde(default = "default_gamerpower_platforms")]
    pub gamerpower_platforms: Vec<String>,
}

/// Supported scan interval values in minutes.
pub const SUPPORTED_SCAN_INTERVAL_MINUTES: [u32; 8] = [15, 30, 60, 120, 240, 360, 720, 1440];

/// Selectable appearance themes. `system` follows the OS preference; the eight
/// concrete palettes map 1:1 to a `:root[data-theme='…']` block in the desktop
/// stylesheet.
pub const SUPPORTED_THEMES: [&str; 9] = [
    "dark",
    "light",
    "system",
    "midnight",
    "forest",
    "ember",
    "slate",
    "sand",
    "nightshade",
];

/// Theme used when the stored value is blank or cannot be resolved.
pub const DEFAULT_THEME: &str = "dark";

/// `GamerPower` platform slugs the settings UI may configure.
pub const SUPPORTED_GAMERPOWER_PLATFORMS: [&str; 13] = [
    "steam",
    "pc",
    "epic",
    "gog",
    "itch",
    "ps4",
    "ps5",
    "xbox-one",
    "xbox-series-xs",
    "switch",
    "android",
    "ios",
    "vr",
];

#[must_use]
pub fn default_gamerpower_platforms() -> Vec<String> {
    vec!["steam".to_string()]
}

impl AppSettings {
    /// Validates and normalizes user-supplied settings before they are persisted.
    ///
    /// Rejects unsupported scan intervals, downgrades [`ClaimMode::AutoClaim`] to
    /// [`ClaimMode::AssistedClaim`], filters blank feed entries through
    /// [`crate::url_guard::validate_feed_url`] while deduplicating them, and
    /// normalizes the `GamerPower` platform scope to known lowercase slugs.
    pub fn sanitized(self) -> Result<Self, crate::CoreError> {
        if !SUPPORTED_SCAN_INTERVAL_MINUTES.contains(&self.scan_interval_minutes) {
            return Err(crate::CoreError::InvalidConfig {
                key: "scan_interval_minutes".to_string(),
                reason: format!(
                    "unsupported scan interval {} minutes (allowed: 15, 30, 60, 120, 240, 360, \
                     720, 1440)",
                    self.scan_interval_minutes
                ),
            });
        }

        let mut feed_urls: Vec<String> = Vec::new();
        for entry in &self.feed_urls {
            let candidate = entry.trim();
            if candidate.is_empty() {
                continue;
            }
            let validated = crate::url_guard::validate_feed_url(candidate).map_err(|error| {
                crate::CoreError::InvalidConfig {
                    key: "feed_urls".to_string(),
                    reason: format!("invalid feed URL '{candidate}': {error}"),
                }
            })?;
            let normalized = validated.to_string();
            if !feed_urls.contains(&normalized) {
                feed_urls.push(normalized);
            }
        }

        let mut platforms: Vec<String> = Vec::new();
        for entry in &self.gamerpower_platforms {
            let slug = entry.trim().to_ascii_lowercase();
            if slug.is_empty() || platforms.contains(&slug) {
                continue;
            }
            platforms.push(slug);
        }
        for slug in &platforms {
            if !SUPPORTED_GAMERPOWER_PLATFORMS.contains(&slug.as_str()) {
                return Err(crate::CoreError::InvalidConfig {
                    key: "gamerpower_platforms".to_string(),
                    reason: format!(
                        "unknown gamerpower platform '{slug}' (expected one of: {})",
                        SUPPORTED_GAMERPOWER_PLATFORMS.join(", ")
                    ),
                });
            }
        }
        if platforms.is_empty() {
            platforms = default_gamerpower_platforms();
        }

        let theme = self.theme.trim().to_ascii_lowercase();
        let theme = if theme.is_empty() {
            DEFAULT_THEME.to_string()
        } else if SUPPORTED_THEMES.contains(&theme.as_str()) {
            theme
        } else {
            return Err(crate::CoreError::InvalidConfig {
                key: "theme".to_string(),
                reason: format!(
                    "unknown theme '{theme}' (expected one of: {})",
                    SUPPORTED_THEMES.join(", ")
                ),
            });
        };

        Ok(Self {
            operating_mode: if self.operating_mode == ClaimMode::AutoClaim {
                ClaimMode::AssistedClaim
            } else {
                self.operating_mode
            },
            scan_interval_minutes: self.scan_interval_minutes,
            autostart_enabled: self.autostart_enabled,
            background_mode_enabled: self.background_mode_enabled,
            region_code: self.region_code,
            language: self.language,
            theme,
            onboarding_completed: self.onboarding_completed,
            quiet_hours_enabled: self.quiet_hours_enabled,
            quiet_hours_start: self.quiet_hours_start,
            quiet_hours_end: self.quiet_hours_end,
            notification_batching: self.notification_batching,
            enabled_categories: self.enabled_categories,
            enabled_notifications: self.enabled_notifications,
            auto_check_updates: self.auto_check_updates,
            feed_urls,
            gamerpower_platforms: platforms,
        })
    }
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
            theme: DEFAULT_THEME.to_string(),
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
            feed_urls: Vec::new(),
            gamerpower_platforms: default_gamerpower_platforms(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_rejects_unsupported_scan_interval() {
        let settings = AppSettings {
            scan_interval_minutes: 90,
            ..AppSettings::default()
        };
        let err = settings.sanitized().unwrap_err();
        assert!(matches!(
            err,
            crate::CoreError::InvalidConfig { ref key, .. } if key == "scan_interval_minutes"
        ));
    }

    #[test]
    fn sanitize_accepts_every_supported_theme() {
        for theme in SUPPORTED_THEMES {
            let settings = AppSettings {
                theme: (*theme).to_string(),
                ..AppSettings::default()
            };
            let sanitized = settings.sanitized().unwrap();
            assert_eq!(sanitized.theme, *theme);
        }
    }

    #[test]
    fn sanitize_normalizes_theme_case_and_whitespace() {
        let settings = AppSettings {
            theme: "  Midnight ".to_string(),
            ..AppSettings::default()
        };
        let sanitized = settings.sanitized().unwrap();
        assert_eq!(sanitized.theme, "midnight");
    }

    #[test]
    fn sanitize_rejects_unknown_theme() {
        let settings = AppSettings {
            theme: "solarpunk".to_string(),
            ..AppSettings::default()
        };
        let err = settings.sanitized().unwrap_err();
        assert!(matches!(
            err,
            crate::CoreError::InvalidConfig { ref key, .. } if key == "theme"
        ));
    }

    #[test]
    fn sanitize_falls_back_to_dark_for_empty_theme() {
        let settings = AppSettings {
            theme: "   ".to_string(),
            ..AppSettings::default()
        };
        let sanitized = settings.sanitized().unwrap();
        assert_eq!(sanitized.theme, "dark");
    }

    #[test]
    fn sanitize_downgrades_auto_claim_to_assisted_claim() {
        let settings = AppSettings {
            operating_mode: ClaimMode::AutoClaim,
            ..AppSettings::default()
        };
        let sanitized = settings.sanitized().unwrap();
        assert_eq!(sanitized.operating_mode, ClaimMode::AssistedClaim);
    }

    #[test]
    fn sanitize_rejects_non_https_feed_urls() {
        let settings = AppSettings {
            feed_urls: vec!["http://example.com/feed.xml".to_string()],
            ..AppSettings::default()
        };
        let err = settings.sanitized().unwrap_err();
        assert!(matches!(
            err,
            crate::CoreError::InvalidConfig { ref key, .. } if key == "feed_urls"
        ));
    }

    #[test]
    fn sanitize_dedupes_feed_urls() {
        let settings = AppSettings {
            feed_urls: vec![
                "https://example.com/feed.xml".to_string(),
                "  https://example.com/feed.xml  ".to_string(),
                "https://feeds.example.org/rss".to_string(),
            ],
            ..AppSettings::default()
        };
        let sanitized = settings.sanitized().unwrap();
        assert_eq!(
            sanitized.feed_urls,
            vec![
                "https://example.com/feed.xml".to_string(),
                "https://feeds.example.org/rss".to_string(),
            ]
        );
    }

    #[test]
    fn sanitize_normalizes_platform_scope_and_rejects_unknown_slugs() {
        let settings = AppSettings {
            gamerpower_platforms: vec![
                " Steam ".to_string(),
                "GOG".to_string(),
                "steam".to_string(),
            ],
            ..AppSettings::default()
        };
        let sanitized = settings.sanitized().unwrap();
        assert_eq!(
            sanitized.gamerpower_platforms,
            vec!["steam".to_string(), "gog".to_string()]
        );

        let unknown = AppSettings {
            gamerpower_platforms: vec!["nintendo-64".to_string()],
            ..AppSettings::default()
        };
        let err = unknown.sanitized().unwrap_err();
        assert!(matches!(
            err,
            crate::CoreError::InvalidConfig { ref key, .. } if key == "gamerpower_platforms"
        ));
    }

    #[test]
    fn sanitize_empty_platform_scope_falls_back_to_steam() {
        let settings = AppSettings {
            gamerpower_platforms: vec!["   ".to_string()],
            ..AppSettings::default()
        };
        let sanitized = settings.sanitized().unwrap();
        assert_eq!(
            sanitized.gamerpower_platforms,
            default_gamerpower_platforms()
        );
    }

    #[test]
    fn legacy_settings_json_without_new_fields_uses_safe_defaults() {
        let legacy = r#"{
            "operating_mode": "ASSISTED_CLAIM",
            "scan_interval_minutes": 90,
            "autostart_enabled": false,
            "background_mode_enabled": true,
            "region_code": "DE",
            "language": "de",
            "theme": "dark",
            "onboarding_completed": true,
            "quiet_hours_enabled": false,
            "quiet_hours_start": "23:00",
            "quiet_hours_end": "08:00",
            "notification_batching": true,
            "enabled_categories": ["FREE_TO_KEEP"],
            "enabled_notifications": ["new_free_games"],
            "auto_check_updates": true
        }"#;

        let settings: AppSettings = serde_json::from_str(legacy).unwrap();
        assert_eq!(settings.scan_interval_minutes, 90);
        assert_eq!(settings.feed_urls, Vec::<String>::new());
        assert_eq!(settings.gamerpower_platforms, vec!["steam".to_string()]);
    }

    #[test]
    fn default_settings_keep_empty_feed_list_and_steam_platform_scope() {
        let settings = AppSettings::default();
        assert_eq!(settings.feed_urls, Vec::<String>::new());
        assert_eq!(settings.gamerpower_platforms, vec!["steam".to_string()]);
    }

    #[test]
    fn settings_roundtrip_preserves_feed_urls_and_platform_scope() {
        let settings = AppSettings {
            feed_urls: vec!["https://example.com/feed.xml".to_string()],
            gamerpower_platforms: vec!["steam".to_string(), "pc".to_string()],
            ..AppSettings::default()
        };

        let json = serde_json::to_string(&settings).unwrap();
        let parsed: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, settings);
    }
}
