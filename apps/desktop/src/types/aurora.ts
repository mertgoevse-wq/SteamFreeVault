import type { Offer, OfferCategory, OfferStatus, OwnershipStatus, VerificationStatus } from './vault';

export type AuroraStoreId =
  | 'steam'
  | 'epic'
  | 'gog'
  | 'amazon_gaming'
  | 'itch_io'
  | 'indiegala'
  | 'humble_bundle'
  | 'fanatical'
  | 'xbox'
  | 'microsoft_store'
  | 'ubisoft'
  | 'ea'
  | 'battlenet';

export type AuroraView =
  | 'overview'
  | 'vault-radar'
  | 'game-wall'
  | 'game-cinema'
  | 'deals'
  | 'bundles'
  | 'wishlist'
  | 'duplicates'
  | 'dlc-guardian'
  | 'hardware-lab'
  | 'play-next'
  | 'collection-atlas'
  | 'vault-doctor'
  | 'backlog-studio'
  | 'game-journal'
  | 'collections'
  | 'vault-passport'
  | 'claim-sentinel'
  | 'activity'
  | 'notifications'
  | 'store-doctor'
  | 'settings';

export type ViewBoundaryState =
  | 'ready'
  | 'loading'
  | 'empty'
  | 'error'
  | 'offline'
  | 'partial'
  | 'permission-required';

export type LicenseType =
  | 'permanent'
  | 'subscription'
  | 'free_to_play'
  | 'temporary'
  | 'drm_free';

export type OsPlatform = 'windows' | 'linux' | 'macos' | 'steam_deck';

export type HardwareCompatState =
  | 'recommended'
  | 'minimum'
  | 'low_spec_tuned'
  | 'below_minimum'
  | 'unknown';

export type LinuxCompatMode = 'native' | 'proton_layer' | 'unsupported' | 'unknown';

export type InstallStatus = 'installed' | 'not_installed' | 'external';

export type PlayStatus =
  | 'unplayed'
  | 'playing'
  | 'on_hold'
  | 'completed'
  | '100_percent'
  | 'dropped'
  | 'replay';

export type GameWallViewMode =
  | 'cinematic'
  | 'compact'
  | 'list'
  | 'cover'
  | 'poster'
  | 'timeline'
  | 'collections';

export interface GameSpecRequirements {
  os: string;
  cpu: string;
  ramMb: number;
  gpu: string;
  storageGb: number;
}

export interface CinemaTrailer {
  id: string;
  title: string;
  durationSec: number;
  official: boolean;
  externalUrl: string;
  embedPosterUrl: string;
  hasCaptions: boolean;
  captionSummary: string;
}

export interface GameEditionInfo {
  id: string;
  tier: 'Standard' | 'Deluxe' | 'Complete' | 'Ultimate';
  name: string;
  includedItems: string[];
  priceMinor: number | null;
  currency: string;
  verified: boolean;
}

export interface GameDlcSummary {
  id: string;
  title: string;
  owned: boolean;
  freeNow: boolean;
  priceMinor: number | null;
  currency: string;
}

export interface GameWallEntry {
  id: string;
  canonicalGameId: string;
  title: string;
  store: AuroraStoreId;
  accountId: string;
  accountLabel: string;
  licenseType: LicenseType;
  ownershipStatus: OwnershipStatus;
  edition: string;
  genres: string[];
  osCompatibility: OsPlatform[];
  hardwareFit: HardwareCompatState;
  linuxCompat: LinuxCompatMode;
  installStatus: InstallStatus;
  hasDlc: boolean;
  dlcCount: number;
  franchise: string | null;
  subscriptionService: string | null;
  drmFree: boolean;
  playStatus: PlayStatus;
  personalRating: number | null;
  priority: number;
  estimatedMinutes: number;
  tags: string[];
  favorite: boolean;
  collectionIds: string[];
  metadataSource: string;
  releaseYear: number;
  releaseDate: string;
  addedAt: string;
  coverUrl: string | null;
  heroUrl: string | null;
  developer: string;
  publisher: string;
  description: string;
  languages: string[];
  storeUrl: string;
  notes: string;
  screenshots: string[];
  trailers: CinemaTrailer[];
  minSpecs: GameSpecRequirements;
  recSpecs: GameSpecRequirements;
  editions: GameEditionInfo[];
  dlcs: GameDlcSummary[];
  similarGameIds: string[];
}

export interface GameWallFilterState {
  search: string;
  store: AuroraStoreId | 'all';
  accountId: string;
  genre: string;
  os: OsPlatform | 'all';
  hardwareFit: HardwareCompatState | 'all';
  installStatus: InstallStatus | 'all';
  ownership: OwnershipStatus | 'all';
  dlcFilter: 'all' | 'has_dlc' | 'no_dlc';
  edition: string;
  franchise: string;
  subscriptionOnly: boolean;
  drmFreeOnly: boolean;
  playStatus: PlayStatus | 'all';
  favoritesOnly: boolean;
  collectionId: string;
}

export interface GameCollection {
  id: string;
  name: string;
  description: string;
  isSmartFilter: boolean;
  gameIds: string[];
  createdAt: string;
}

export interface SavedFilter {
  id: string;
  name: string;
  filter: Partial<GameWallFilterState>;
  createdAt: string;
}

export interface ReversibleEdit {
  id: string;
  label: string;
  entryId: string;
  before: Partial<GameWallEntry>;
  after: Partial<GameWallEntry>;
  createdAt: string;
}

export interface MediaCacheStats {
  usedBytes: number;
  capBytes: number;
  itemCount: number;
  lastClearedAt: string | null;
}

export type RadarLens =
  | 'today'
  | 'expiring_soon'
  | 'newly_discovered'
  | 'upcoming'
  | 'for_me'
  | 'free_full_games'
  | 'free_dlcs'
  | 'bundles'
  | 'free_weekends'
  | 'wishlist_deals';

export interface OfferEvidence {
  offerId: string;
  sourceProvider: string;
  checkedAt: string | null;
  verifiedPriceMinor: number | null;
  currency: string | null;
  priceStatus: VerificationStatus;
  missingFields: string[];
  storeUrl: string;
}

export interface DeadlineReminder {
  offerId: string;
  title: string;
  remindBeforeHours: number;
  enabled: boolean;
}

export type AccountAuthState =
  | 'connected'
  | 'expired'
  | 'unconfigured'
  | 'import_only'
  | 'error';

export interface AuroraProfile {
  id: string;
  name: string;
  shareCollectionsReadonly: boolean;
  createdAt: string;
}

export interface StoreAccountProfile {
  id: string;
  profileId: string;
  store: AuroraStoreId;
  displayLabel: string;
  accountGroup: string;
  authState: AccountAuthState;
  ownedCount: number;
  lastSyncedAt: string | null;
  importSource: string;
  missingPermissions: string[];
}

export type DuplicateWarningState =
  | 'exact_multi_store'
  | 'same_store_multi_account'
  | 'base_plus_deluxe'
  | 'subscription_vs_owned'
  | 'free_promo_already_owned'
  | 'dlc_overlap'
  | 'edition_upgrade_available';

export interface DuplicateFinding {
  id: string;
  canonicalTitle: string;
  state: DuplicateWarningState;
  stores: AuroraStoreId[];
  accounts: string[];
  editions: string[];
  recommendation: string;
  dismissed: boolean;
}

export interface DlcGuardianItem {
  id: string;
  title: string;
  baseGameTitle: string;
  baseGameId: string;
  baseGameOwned: boolean;
  sameStoreMatch: boolean;
  sameAccountMatch: boolean;
  orphanAlert: boolean;
  store: AuroraStoreId;
  accountLabel: string;
  priceMinor: number | null;
  currency: string;
  editions: GameEditionInfo[];
}

export interface BundleItemAnalysis {
  id: string;
  title: string;
  itemKind: 'game' | 'dlc' | 'soundtrack';
  owned: boolean;
  individualPriceMinor: number;
  currency: string;
}

export interface BundleAnalysis {
  id: string;
  title: string;
  store: AuroraStoreId;
  bundlePriceMinor: number;
  currency: string;
  expiresAt: string | null;
  url: string;
  items: BundleItemAnalysis[];
  ownedCount: number;
  missingCount: number;
  effectivePricePerMissingMinor: number | null;
  verifiableSavingsMinor: number;
}

export interface PriceObservationPoint {
  observedAt: string;
  priceMinor: number;
  basePriceMinor: number;
  store: AuroraStoreId;
}

export interface GameFitFactor {
  label: string;
  weight: number;
  reason: string;
}

export interface DealOffer {
  id: string;
  title: string;
  store: AuroraStoreId;
  publisher: string;
  genres: string[];
  licenseType: LicenseType;
  currentPriceMinor: number;
  basePriceMinor: number;
  historicalLowMinor: number | null;
  currency: string;
  discountPct: number;
  fitScore: number;
  fitFactors: GameFitFactor[];
  isWishlist: boolean;
  targetPriceMinor: number | null;
  storeUrl: string;
  expiresAt: string | null;
  priceHistory: PriceObservationPoint[];
  coverageGaps: string[];
}

export interface DealAgentPreferences {
  favoriteGenres: string[];
  preferredStores: AuroraStoreId[];
  hiddenPublishers: string[];
  maxBudgetMinor: number | null;
  permanentFreeOnly: boolean;
  genreBoosts: Record<string, number>;
  feedbackLog: Array<{
    dealId: string;
    title: string;
    action: 'more_like_this' | 'less_like_this' | 'hide_publisher' | 'boost_genre';
    recordedAt: string;
  }>;
}

export interface ValueTrackerSummary {
  paidMinor: number;
  verifiedReferenceMinor: number;
  verifiableSavingsMinor: number;
  currency: string;
  entryCount: number;
  nonResaleNotice: string;
}

export interface HardwareProfile {
  id: string;
  name: string;
  isDetectedHost: boolean;
  isPreset: boolean;
  os: string;
  arch: string;
  cpuModel: string;
  cpuCores: number;
  gpuModel: string;
  dedicatedVramMb: number;
  sharedMemoryMb: number;
  ramMb: number;
  graphicsApis: string[];
  freeStorageGb: number;
}

export interface HardwareAssessment {
  gameId: string;
  title: string;
  store: AuroraStoreId;
  state: HardwareCompatState;
  linuxCompat: LinuxCompatMode;
  requiredRamMb: number;
  requiredStorageGb: number;
  gpuNote: string;
  reason: string;
}

export type SessionDurationBucket = '15m' | '30m' | '1h' | '2h' | 'more';

export type PlayNextMood = 'cozy' | 'story' | 'action' | 'strategy' | 'short_burst' | 'co_op';

export interface PlayNextRecommendation {
  gameId: string;
  title: string;
  store: AuroraStoreId;
  estimatedMinutes: number;
  mood: PlayNextMood;
  reasons: string[];
  score: number;
}

export interface VaultDoctorCheck {
  id: string;
  title: string;
  category: 'library' | 'metadata' | 'storage' | 'accounts' | 'security';
  status: 'healthy' | 'attention' | 'action_needed';
  findingCount: number;
  summary: string;
  actionableFixLabel: string | null;
  reversible: boolean;
  fixed: boolean;
}

export interface JournalEntry {
  id: string;
  gameId: string;
  gameTitle: string;
  entryType: 'note' | 'milestone' | 'memory' | 'review';
  title: string;
  notesMd: string;
  startedOn: string | null;
  completedOn: string | null;
  rating: number | null;
  highlights: string[];
  goals: string[];
  tags: string[];
  createdAt: string;
}

export interface SentinelSafetyCheck {
  id: string;
  index: number;
  name: string;
  passed: boolean;
  detail: string;
}

export interface ClaimEvidenceRecord {
  id: number;
  offerId: string;
  title: string;
  storeId: AuroraStoreId;
  accountLabel: string;
  sourceProvider: string;
  validatedAt: string;
  verifiedPriceMinor: number | null;
  currency: string | null;
  priceStatus: VerificationStatus;
  userDecision: 'confirmed' | 'dry_run' | 'deferred' | 'blocked';
  claimMode: 'ASSISTED_CLAIM' | 'MONITORING' | 'DRY_RUN';
  actionResult: OfferStatus;
  ownershipConfirmed: boolean;
  errorReason: string | null;
}

export type StoreCapabilityKey =
  | 'offer_discovery'
  | 'library_import'
  | 'account_authentication'
  | 'metadata'
  | 'price_history'
  | 'wishlist'
  | 'assisted_claim'
  | 'authorized_auto_claim'
  | 'dlc_information'
  | 'bundle_information'
  | 'ownership_verification';

export type StoreCapabilityState =
  | 'supported'
  | 'partial'
  | 'experimental'
  | 'unsupported'
  | 'requires_authorization'
  | 'temporarily_unavailable';

export interface StoreDoctorProvider {
  id: string;
  displayName: string;
  kind: 'store' | 'aggregator' | 'feed';
  health: 'HEALTHY' | 'DEGRADED' | 'RATE_LIMITED' | 'UNREACHABLE' | 'NOT_CONFIGURED';
  outageIsolated: boolean;
  lastCheckedAt: string | null;
  latencyMs: number | null;
  capabilities: Record<StoreCapabilityKey, { state: StoreCapabilityState; note: string }>;
}

export interface NotificationItem {
  id: number;
  category: string;
  priority: 'high' | 'normal' | 'low';
  title: string;
  body: string;
  offerId: string | null;
  isRead: boolean;
  isArchived: boolean;
  muted: boolean;
  createdAt: string;
}

export type HomeSectionId =
  | 'hero'
  | 'free_offers'
  | 'expiring_soon'
  | 'recently_added'
  | 'play_next'
  | 'sync_health'
  | 'library_summary';

export type AmbientIntensity = 'off' | 'low' | 'standard' | 'high';
export type PerformanceMode = 'eco' | 'balanced' | 'immersive';
export type DensityMode = 'compact' | 'comfortable' | 'spacious';

export interface AuroraUiPreferences {
  homeSections: Array<{ id: HomeSectionId; visible: boolean }>;
  showRecommendations: boolean;
  defaultStartView: AuroraView;
  compactMode: boolean;
  favoriteViews: AuroraView[];
  recentViews: AuroraView[];
  ambientIntensity: AmbientIntensity;
  performanceMode: PerformanceMode;
  fontScale: number;
  density: DensityMode;
  sidebarWidthPx: number;
  gridMinWidthPx: number;
  highContrast: boolean;
  customThemeJson: string | null;
  selectedStores: AuroraStoreId[];
  userInterests: string[];
  offlineMode: boolean;
}

export interface AuroraSnapshot {
  isDemoFixture: boolean;
  demoFixtureNotice: string | null;
  games: GameWallEntry[];
  collections: GameCollection[];
  savedFilters: SavedFilter[];
  mediaCache: MediaCacheStats;
  profiles: AuroraProfile[];
  activeProfileId: string;
  accounts: StoreAccountProfile[];
  duplicates: DuplicateFinding[];
  dlcGuardian: DlcGuardianItem[];
  bundles: BundleAnalysis[];
  deals: DealOffer[];
  dealPreferences: DealAgentPreferences;
  valueTracker: ValueTrackerSummary;
  hardwareProfiles: HardwareProfile[];
  activeHardwareProfileId: string;
  vaultDoctorChecks: VaultDoctorCheck[];
  journalEntries: JournalEntry[];
  sentinelChecks: SentinelSafetyCheck[];
  claimEvidence: ClaimEvidenceRecord[];
  storeDoctorProviders: StoreDoctorProvider[];
  notifications: NotificationItem[];
  reminders: DeadlineReminder[];
}

export interface OfferWithMetadata {
  offer: Offer;
  store: AuroraStoreId;
  evidence: OfferEvidence;
  category: OfferCategory;
}

export const ALL_STORE_CAPABILITIES: readonly StoreCapabilityKey[] = [
  'offer_discovery',
  'library_import',
  'account_authentication',
  'metadata',
  'price_history',
  'wishlist',
  'assisted_claim',
  'authorized_auto_claim',
  'dlc_information',
  'bundle_information',
  'ownership_verification',
] as const;

export const AURORA_IPC_COMMANDS = [
  'get_aurora_snapshot',
  'list_game_wall',
  'update_game_wall_entry',
  'batch_update_game_wall',
  'undo_reversible_action',
  'list_collections',
  'save_collection',
  'list_saved_filters',
  'save_filter',
  'get_media_cache_stats',
  'clear_media_cache',
  'list_vault_profiles',
  'switch_vault_profile',
  'upsert_store_account',
  'remove_store_account',
  'import_manual_library_json',
  'list_duplicate_findings',
  'list_dlc_guardian',
  'list_bundle_analyses',
  'list_deals',
  'update_deal_agent_preferences',
  'list_hardware_profiles',
  'save_hardware_profile',
  'list_backlog_entries',
  'update_backlog_entry',
  'get_play_next_recommendation',
  'list_vault_doctor_checks',
  'apply_vault_doctor_fix',
  'list_journal_entries',
  'save_journal_entry',
  'export_journal',
  'list_claim_evidence',
  'run_claim_sentinel_dry_run',
  'list_store_doctor_matrix',
  'recheck_store_provider',
  'list_notifications',
  'update_notification_state',
  'save_aurora_preferences',
] as const;

export type AuroraIpcCommand = (typeof AURORA_IPC_COMMANDS)[number];
