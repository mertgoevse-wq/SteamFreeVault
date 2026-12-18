export type OfferCategory =
  | 'FREE_TO_KEEP'
  | 'FREE_TO_PLAY'
  | 'FREE_DLC'
  | 'FREE_BUNDLE'
  | 'FREE_SOUNDTRACK'
  | 'FREE_EXPANSION'
  | 'FREE_IN_GAME_CONTENT'
  | 'FREE_WEEKEND'
  | 'DEMO'
  | 'PLAYTEST'
  | 'TEMPORARY_LICENSE'
  | 'EXTERNAL_KEY_GIVEAWAY';

export type OfferStatus =
  | 'NEW'
  | 'AVAILABLE'
  | 'PENDING'
  | 'CLAIMED'
  | 'ALREADY_OWNED'
  | 'BASE_GAME_REQUIRED'
  | 'REGION_UNAVAILABLE'
  | 'AUTH_REQUIRED'
  | 'RATE_LIMITED'
  | 'EXPIRED'
  | 'FAILED'
  | 'UNVERIFIED'
  | 'SKIPPED'
  | 'MANUAL_ACTION_REQUIRED'
  | 'PROVIDER_UNAVAILABLE'
  | 'AUTO_CLAIM_UNSUPPORTED';

export type OwnershipStatus = 'OWNED' | 'NOT_OWNED' | 'UNKNOWN';

export type VerificationStatus =
  | 'VERIFIED'
  | 'UNVERIFIED'
  | 'AMBIGUOUS_LICENSE'
  | 'PRICE_MISMATCH'
  | 'REGION_BLOCKED'
  | 'BASE_GAME_MISSING';

export type RegionalAvailability =
  | { kind: 'GLOBAL' }
  | { kind: 'RESTRICTED'; regions: string[] }
  | { kind: 'UNAVAILABLE_IN_REGION'; regions: string }
  | { kind: 'UNKNOWN' };

export type ClaimMode = 'MONITORING' | 'ASSISTED_CLAIM' | 'AUTO_CLAIM';

export type ProviderHealthStatus =
  | 'HEALTHY'
  | 'DEGRADED'
  | 'RATE_LIMITED'
  | 'UNREACHABLE'
  | 'NOT_CONFIGURED';

export type NotificationCategory =
  | 'new_free_games'
  | 'new_free_dlcs'
  | 'new_free_to_keep'
  | 'expiring_soon'
  | 'claim_succeeded'
  | 'claim_failed'
  | 'session_expired'
  | 'base_game_missing'
  | 'manual_action_required'
  | 'provider_outage'
  | 'app_update_available';

export interface Offer {
  id: string;
  steam_app_id: number | null;
  steam_package_id: number | null;
  steam_bundle_id: number | null;
  title: string;
  description: string;
  publisher: string | null;
  developer: string | null;
  content_type: string;
  category: OfferCategory;
  original_price_cents: number | null;
  current_price_cents: number | null;
  currency: string | null;
  discount_percent: number | null;
  starts_at: string | null;
  expires_at: string | null;
  store_url: string;
  image_url: string | null;
  source_provider: string;
  regional_availability: RegionalAvailability;
  ownership_status: OwnershipStatus;
  required_base_app_id: number | null;
  status: OfferStatus;
  last_verified_at: string | null;
  verification_status: VerificationStatus;
  first_seen_at: string;
  updated_at: string;
}

export interface ClaimQueueItem {
  id: number;
  offer_id: string;
  title: string;
  category: OfferCategory;
  store_url: string;
  status: OfferStatus;
  attempts: number;
  last_error: string | null;
  is_paused: boolean;
  is_simulated: boolean;
  created_at: string;
  updated_at: string;
}

export interface ClaimHistoryEntry {
  id: number;
  offer_id: string;
  title: string;
  category: OfferCategory;
  status: OfferStatus;
  source_provider: string;
  original_price_cents: number | null;
  currency: string | null;
  reason: string | null;
  is_simulated: boolean;
  recorded_at: string;
}

export interface LibraryEntry {
  offer_id: string;
  steam_app_id: number | null;
  title: string;
  category: OfferCategory;
  claimed_at: string;
  original_price_cents: number | null;
  currency: string | null;
  source_provider: string;
  ownership_status: OwnershipStatus;
  verification_status: VerificationStatus;
  store_url: string;
}

export interface MonthlyStat {
  month: string;
  claimed_games: number;
  claimed_dlcs: number;
  expired_offers: number;
  savings_cents: number;
}

export interface YearlyStat {
  year: number;
  claimed_games: number;
  claimed_dlcs: number;
  expired_offers: number;
  savings_cents: number;
}

export interface ProviderStat {
  provider_id: string;
  display_name: string;
  enabled: boolean;
  configured: boolean;
  requires_api_key: boolean;
  health: ProviderHealthStatus;
  offers_found: number;
  error_count: number;
  success_count: number;
  interval_minutes: number;
  last_success_at: string | null;
  last_error: string | null;
  rate_limit_note: string;
}

export interface VaultStatistics {
  total_active_offers: number;
  free_to_keep_count: number;
  claimed_games: number;
  claimed_dlcs: number;
  missed_expired: number;
  verified_savings_cents: number;
  savings_currency: string;
  monthly: MonthlyStat[];
  yearly: YearlyStat[];
}

export interface AuthCapabilities {
  steam_id64: string | null;
  persona_name: string | null;
  identity_verified: boolean;
  library_sync_available: boolean;
  library_owned_count: number | null;
  store_session_mode: string;
  auto_claim_supported: boolean;
  auto_claim_blocker: string;
  storage_backend: string;
}

export type ThemePreference =
  | 'dark'
  | 'light'
  | 'system'
  | 'midnight'
  | 'forest'
  | 'ember'
  | 'slate'
  | 'sand'
  | 'nightshade';

export type LanguageCode = 'en' | 'de';

export interface AppSettings {
  operating_mode: ClaimMode;
  scan_interval_minutes: number;
  autostart_enabled: boolean;
  background_mode_enabled: boolean;
  region_code: string;
  language: string;
  theme: string;
  onboarding_completed: boolean;
  quiet_hours_enabled: boolean;
  quiet_hours_start: string;
  quiet_hours_end: string;
  notification_batching: boolean;
  enabled_categories: OfferCategory[];
  enabled_notifications: NotificationCategory[];
  auto_check_updates: boolean;
  feed_urls: string[];
  gamerpower_platforms: string[];
}

export interface OfferFilter {
  category?: OfferCategory | null;
  status?: OfferStatus | null;
  ownership?: OwnershipStatus | null;
  verification?: VerificationStatus | null;
  expiring_within_hours?: number | null;
  search?: string | null;
  include_excluded_defaults?: boolean;
}

export interface ScanSummary {
  scanned_at: string;
  providers_succeeded: number;
  providers_failed: number;
  providers_skipped_unconfigured: number;
  total_fetched: number;
  inserted: number;
  updated: number;
  expired_marked: number;
  errors: string[];
}

export interface DashboardSummary {
  statistics: VaultStatistics;
  capabilities: AuthCapabilities;
  settings: AppSettings;
  providers: ProviderStat[];
  expiring_soon: Offer[];
  recent_history: ClaimHistoryEntry[];
  queue_count: number;
  queue_paused: boolean;
  last_scan_at: string | null;
  next_scan_at: string | null;
  scheduler_error: string | null;
}

export interface ProviderTestResult {
  provider_id: string;
  ok: boolean;
  latency_ms: number;
  message: string;
}

export interface EnqueueClaimsResult {
  enqueued: number;
  blocked: number;
  items: ClaimQueueItem[];
}

export interface AssistedClaimStepResult {
  item: ClaimQueueItem;
  opened_url: string | null;
  message: string;
}

export interface ExportDataResult {
  format: 'json' | 'csv';
  record_count: number;
  file_path: string;
  content?: string;
}

export interface BackupResult {
  file_path: string;
  created_at: string;
}

export interface IntegrityCheckResult {
  ok: boolean;
  status: string;
  schema_version: number;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_url: string | null;
  checked_at: string;
}

import type { AuroraView } from './aurora';

export type AppView =
  | AuroraView
  | 'discover'
  | 'free-to-keep'
  | 'dlcs'
  | 'free-to-play'
  | 'claim-queue'
  | 'library'
  | 'history'
  | 'statistics'
  | 'providers';

export type RuntimeMode = 'tauri' | 'harness' | 'runtime-required';

export const ALL_OFFER_CATEGORIES: readonly OfferCategory[] = [
  'FREE_TO_KEEP',
  'FREE_TO_PLAY',
  'FREE_DLC',
  'FREE_BUNDLE',
  'FREE_SOUNDTRACK',
  'FREE_EXPANSION',
  'FREE_IN_GAME_CONTENT',
  'FREE_WEEKEND',
  'DEMO',
  'PLAYTEST',
  'TEMPORARY_LICENSE',
  'EXTERNAL_KEY_GIVEAWAY',
] as const;

export const ALL_NOTIFICATION_CATEGORIES: readonly NotificationCategory[] = [
  'new_free_games',
  'new_free_dlcs',
  'new_free_to_keep',
  'expiring_soon',
  'claim_succeeded',
  'claim_failed',
  'session_expired',
  'base_game_missing',
  'manual_action_required',
  'provider_outage',
  'app_update_available',
] as const;

export const SCAN_INTERVAL_OPTIONS: readonly number[] = [15, 30, 60, 120, 240, 360, 720, 1440] as const;

export const SUPPORTED_GAMERPOWER_PLATFORMS: readonly string[] = [
  'steam',
  'pc',
  'epic',
  'gog',
  'itch',
  'ps4',
  'ps5',
  'xbox-one',
  'xbox-series-xs',
  'switch',
  'android',
  'ios',
  'vr',
] as const;
