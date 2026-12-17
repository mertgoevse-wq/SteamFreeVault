import type {
  AppSettings,
  AssistedClaimStepResult,
  AuthCapabilities,
  BackupResult,
  ClaimHistoryEntry,
  ClaimQueueItem,
  DashboardSummary,
  EnqueueClaimsResult,
  ExportDataResult,
  IntegrityCheckResult,
  LibraryEntry,
  Offer,
  OfferFilter,
  ProviderStat,
  ProviderTestResult,
  ScanSummary,
  UpdateCheckResult,
  VaultStatistics,
} from '../types/vault';
import { normalizeFeedUrls, normalizeGamerpowerPlatforms } from './format';

export interface HarnessState {
  offers: Offer[];
  queue: ClaimQueueItem[];
  history: ClaimHistoryEntry[];
  library: LibraryEntry[];
  providers: ProviderStat[];
  capabilities: AuthCapabilities;
  settings: AppSettings;
  lastScanAt: string | null;
  nextScanAt: string | null;
  schedulerError: string | null;
  steamApiKeyConfigured: boolean;
  itadApiKeyConfigured: boolean;
}

function makeDefaultSettings(onboardingCompleted: boolean): AppSettings {
  return {
    operating_mode: 'ASSISTED_CLAIM',
    scan_interval_minutes: 120,
    autostart_enabled: false,
    background_mode_enabled: true,
    region_code: 'DE',
    language: 'en',
    theme: 'dark',
    onboarding_completed: onboardingCompleted,
    quiet_hours_enabled: false,
    quiet_hours_start: '23:00',
    quiet_hours_end: '08:00',
    notification_batching: true,
    enabled_categories: [
      'FREE_TO_KEEP',
      'FREE_DLC',
      'FREE_BUNDLE',
      'FREE_SOUNDTRACK',
      'FREE_EXPANSION',
      'FREE_IN_GAME_CONTENT',
    ],
    enabled_notifications: [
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
    ],
    auto_check_updates: true,
    feed_urls: [],
    gamerpower_platforms: ['steam'],
  };
}

function makeEmptyCapabilities(): AuthCapabilities {
  return {
    steam_id64: null,
    persona_name: null,
    identity_verified: false,
    library_sync_available: false,
    library_owned_count: null,
    store_session_mode: 'EXTERNAL_BROWSER_ONLY',
    auto_claim_supported: false,
    auto_claim_blocker:
      'Valve provides no authorized public third-party API for automatic store license claiming.',
    storage_backend: 'HARNESS_MEMORY_VAULT',
  };
}

function makeSolidSvgDataUri(label: string, accentRgb: string): string {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="460" height="215" viewBox="0 0 460 215"><rect width="460" height="215" fill="rgb(21,27,35)"/><rect x="16" y="16" width="428" height="183" rx="8" fill="rgb(28,36,48)" stroke="${accentRgb}" stroke-width="2"/><text x="36" y="108" fill="rgb(230,237,243)" font-family="sans-serif" font-size="22" font-weight="600">${label}</text><text x="36" y="140" fill="rgb(159,176,195)" font-family="monospace" font-size="14">STEAM STORE 0.00</text></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

export function createHarnessState(options?: {
  empty?: boolean;
  onboardingIncomplete?: boolean;
}): HarnessState {
  const now = Date.now();
  const isoAt = (offsetHours: number): string =>
    new Date(now + offsetHours * 3_600_000).toISOString();

  const onboardingCompleted = !(options?.onboardingIncomplete ?? false);

  if (options?.empty) {
    return {
      offers: [],
      queue: [],
      history: [],
      library: [],
      providers: [
        {
          provider_id: 'gamerpower',
          display_name: 'GamerPower',
          enabled: true,
          configured: true,
          requires_api_key: false,
          health: 'HEALTHY',
          offers_found: 0,
          error_count: 0,
          success_count: 0,
          interval_minutes: 120,
          last_success_at: null,
          last_error: null,
          rate_limit_note: 'Public API, ~10 req/s cap, active gamerpower.com attribution required',
        },
        {
          provider_id: 'steam_store',
          display_name: 'Steam Storefront',
          enabled: true,
          configured: true,
          requires_api_key: false,
          health: 'HEALTHY',
          offers_found: 0,
          error_count: 0,
          success_count: 0,
          interval_minutes: 120,
          last_success_at: null,
          last_error: null,
          rate_limit_note: 'Read-only storefront JSON (~200 req / 5 min soft storefront window)',
        },
        {
          provider_id: 'isthereanydeal',
          display_name: 'IsThereAnyDeal API v2',
          enabled: false,
          configured: false,
          requires_api_key: true,
          health: 'NOT_CONFIGURED',
          offers_found: 0,
          error_count: 0,
          success_count: 0,
          interval_minutes: 120,
          last_success_at: null,
          last_error: null,
          rate_limit_note: 'Requires user ITAD API key (ITAD-API-Key header)',
        },
        {
          provider_id: 'authorized_feeds',
          display_name: 'Authorized RSS/JSON Feeds',
          enabled: false,
          configured: false,
          requires_api_key: false,
          health: 'NOT_CONFIGURED',
          offers_found: 0,
          error_count: 0,
          success_count: 0,
          interval_minutes: 120,
          last_success_at: null,
          last_error: null,
          rate_limit_note: 'User-configured HTTPS publisher feeds only (SSRF protected)',
        },
      ],
      capabilities: makeEmptyCapabilities(),
      settings: makeDefaultSettings(onboardingCompleted),
      lastScanAt: null,
      nextScanAt: null,
      schedulerError: null,
      steamApiKeyConfigured: false,
      itadApiKeyConfigured: false,
    };
  }

  const offers: Offer[] = [
    {
      id: 'gp-9001',
      steam_app_id: 245600,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Orbital Vault',
      description: 'Claim Orbital Vault free to keep forever on Steam before the promotion ends.',
      publisher: 'North Pier Interactive',
      developer: 'North Pier Interactive',
      content_type: 'game',
      category: 'FREE_TO_KEEP',
      original_price_cents: 1999,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-12),
      expires_at: isoAt(18),
      store_url: 'https://store.steampowered.com/app/245600/',
      image_url: makeSolidSvgDataUri('Orbital Vault', 'rgb(56,189,248)'),
      source_provider: 'gamerpower',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: null,
      status: 'AVAILABLE',
      last_verified_at: isoAt(-1),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-12),
      updated_at: isoAt(-1),
    },
    {
      id: 'steam-app-310100',
      steam_app_id: 310100,
      steam_package_id: null,
      steam_bundle_id: null,
      title:
        'Harbor Signal: Extended Maritime Logistics Collector Archive Edition (Steam 100% Giveaway)',
      description: 'Harbor management simulation with seasonal shipping lanes and fleet logs.',
      publisher: 'North Pier Studio',
      developer: 'North Pier Studio',
      content_type: 'game',
      category: 'FREE_TO_KEEP',
      original_price_cents: 1499,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-6),
      expires_at: isoAt(64),
      store_url: 'https://store.steampowered.com/app/310100/',
      image_url: 'https://invalid.steamfreevault.invalid/broken-cover-310100.jpg',
      source_provider: 'steam_store',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: null,
      status: 'NEW',
      last_verified_at: isoAt(-1),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-6),
      updated_at: isoAt(-1),
    },
    {
      id: 'gp-9002',
      steam_app_id: 245610,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Orbital Vault: Armory Pack',
      description: 'Free DLC pack on Steam. Requires base game Orbital Vault (AppID 245600).',
      publisher: 'North Pier Interactive',
      developer: 'North Pier Interactive',
      content_type: 'dlc',
      category: 'FREE_DLC',
      original_price_cents: 499,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-10),
      expires_at: isoAt(30),
      store_url: 'https://store.steampowered.com/app/245610/',
      image_url: makeSolidSvgDataUri('Orbital Vault: Armory DLC', 'rgb(74,222,128)'),
      source_provider: 'gamerpower',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: 245600,
      status: 'AVAILABLE',
      last_verified_at: isoAt(-1),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-10),
      updated_at: isoAt(-1),
    },
    {
      id: 'gp-9004',
      steam_app_id: 502110,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Iron Spire: Horizon Expansion DLC',
      description: 'Free expansion pack requiring base game AppID 502000.',
      publisher: 'Foundry Works',
      developer: 'Foundry Works',
      content_type: 'dlc',
      category: 'FREE_EXPANSION',
      original_price_cents: 999,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-20),
      expires_at: isoAt(40),
      store_url: 'https://store.steampowered.com/app/502110/',
      image_url: makeSolidSvgDataUri('Iron Spire Expansion', 'rgb(251,191,36)'),
      source_provider: 'gamerpower',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: 502000,
      status: 'BASE_GAME_REQUIRED',
      last_verified_at: isoAt(-1),
      verification_status: 'BASE_GAME_MISSING',
      first_seen_at: isoAt(-20),
      updated_at: isoAt(-1),
    },
    {
      id: 'steam-bundle-9821',
      steam_app_id: null,
      steam_package_id: null,
      steam_bundle_id: 9821,
      title: 'Signal Cartography Complete Bundle',
      description: 'Complete campaign and map archive bundle temporarily free on Steam.',
      publisher: 'North Pier Studio',
      developer: 'North Pier Studio',
      content_type: 'bundle',
      category: 'FREE_BUNDLE',
      original_price_cents: 2499,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-8),
      expires_at: isoAt(96),
      store_url: 'https://store.steampowered.com/bundle/9821/',
      image_url: makeSolidSvgDataUri('Signal Cartography Bundle', 'rgb(56,189,248)'),
      source_provider: 'steam_store',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'OWNED',
      required_base_app_id: null,
      status: 'ALREADY_OWNED',
      last_verified_at: isoAt(-1),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-8),
      updated_at: isoAt(-1),
    },
    {
      id: 'steam-ost-245620',
      steam_app_id: 245620,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Orbital Vault Original Soundtrack',
      description: 'Lossless and MP3 original soundtrack package free to keep.',
      publisher: 'North Pier Interactive',
      developer: 'North Pier Audio',
      content_type: 'music',
      category: 'FREE_SOUNDTRACK',
      original_price_cents: 799,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-18),
      expires_at: isoAt(120),
      store_url: 'https://store.steampowered.com/app/245620/',
      image_url: makeSolidSvgDataUri('Orbital Vault Soundtrack', 'rgb(159,176,195)'),
      source_provider: 'steam_store',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: 245600,
      status: 'AVAILABLE',
      last_verified_at: isoAt(-1),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-18),
      updated_at: isoAt(-1),
    },
    {
      id: 'gp-9005',
      steam_app_id: 612090,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Vanguard Starter Supply Pack',
      description: 'In-game cosmetic supply drop claimed through the Steam storefront.',
      publisher: 'Beacon Interactive',
      developer: 'Beacon Interactive',
      content_type: 'dlc',
      category: 'FREE_IN_GAME_CONTENT',
      original_price_cents: 299,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-24),
      expires_at: isoAt(72),
      store_url: 'https://store.steampowered.com/app/612090/',
      image_url: makeSolidSvgDataUri('Vanguard Supply Pack', 'rgb(56,189,248)'),
      source_provider: 'gamerpower',
      regional_availability: { kind: 'RESTRICTED', regions: ['DE', 'US', 'GB'] },
      ownership_status: 'UNKNOWN',
      required_base_app_id: 612000,
      status: 'UNVERIFIED',
      last_verified_at: null,
      verification_status: 'UNVERIFIED',
      first_seen_at: isoAt(-24),
      updated_at: isoAt(-2),
    },
    {
      id: 'steam-f2p-730999',
      steam_app_id: 730999,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Arena Tactical',
      description: 'Permanently free-to-play squad strategy game on Steam.',
      publisher: 'Gridline Games',
      developer: 'Gridline Games',
      content_type: 'game',
      category: 'FREE_TO_PLAY',
      original_price_cents: 0,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 0,
      starts_at: null,
      expires_at: null,
      store_url: 'https://store.steampowered.com/app/730999/',
      image_url: makeSolidSvgDataUri('Arena Tactical F2P', 'rgb(132,150,171)'),
      source_provider: 'steam_store',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: null,
      status: 'AVAILABLE',
      last_verified_at: isoAt(-2),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-72),
      updated_at: isoAt(-2),
    },
    {
      id: 'gp-9003',
      steam_app_id: 881200,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Railroad Logistics Sim Free Weekend',
      description: 'Play free this weekend only on Steam. License reverts after the trial.',
      publisher: 'Freight Line Sim',
      developer: 'Freight Line Sim',
      content_type: 'game',
      category: 'FREE_WEEKEND',
      original_price_cents: 2999,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-4),
      expires_at: isoAt(36),
      store_url: 'https://store.steampowered.com/app/881200/',
      image_url: makeSolidSvgDataUri('Railroad Free Weekend', 'rgb(251,191,36)'),
      source_provider: 'gamerpower',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'NOT_OWNED',
      required_base_app_id: null,
      status: 'SKIPPED',
      last_verified_at: isoAt(-1),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-4),
      updated_at: isoAt(-1),
    },
    {
      id: 'steam-claimed-100200',
      steam_app_id: 100200,
      steam_package_id: null,
      steam_bundle_id: null,
      title: 'Bastion Relay',
      description: 'Secured Free-to-Keep tactical puzzle title verified at 0.00 EUR.',
      publisher: 'Relay Lab',
      developer: 'Relay Lab',
      content_type: 'game',
      category: 'FREE_TO_KEEP',
      original_price_cents: 1299,
      current_price_cents: 0,
      currency: 'EUR',
      discount_percent: 100,
      starts_at: isoAt(-240),
      expires_at: isoAt(-140),
      store_url: 'https://store.steampowered.com/app/100200/',
      image_url: makeSolidSvgDataUri('Bastion Relay', 'rgb(74,222,128)'),
      source_provider: 'gamerpower',
      regional_availability: { kind: 'GLOBAL' },
      ownership_status: 'OWNED',
      required_base_app_id: null,
      status: 'CLAIMED',
      last_verified_at: isoAt(-150),
      verification_status: 'VERIFIED',
      first_seen_at: isoAt(-240),
      updated_at: isoAt(-150),
    },
  ];

  const queue: ClaimQueueItem[] = [
    {
      id: 1,
      offer_id: 'gp-9001',
      title: 'Orbital Vault',
      category: 'FREE_TO_KEEP',
      store_url: 'https://store.steampowered.com/app/245600/',
      status: 'PENDING',
      attempts: 0,
      last_error: null,
      is_paused: false,
      is_simulated: false,
      created_at: isoAt(-1),
      updated_at: isoAt(-1),
    },
    {
      id: 2,
      offer_id: 'gp-9002',
      title: 'Orbital Vault: Armory Pack',
      category: 'FREE_DLC',
      store_url: 'https://store.steampowered.com/app/245610/',
      status: 'MANUAL_ACTION_REQUIRED',
      attempts: 1,
      last_error: 'Store page opened in system browser. Confirm once license is added.',
      is_paused: false,
      is_simulated: false,
      created_at: isoAt(-2),
      updated_at: isoAt(-1),
    },
    {
      id: 3,
      offer_id: 'gp-9004',
      title: 'Iron Spire: Horizon Expansion DLC',
      category: 'FREE_EXPANSION',
      store_url: 'https://store.steampowered.com/app/502110/',
      status: 'BASE_GAME_REQUIRED',
      attempts: 0,
      last_error: 'Required base game AppID 502000 is not present in owned library.',
      is_paused: false,
      is_simulated: false,
      created_at: isoAt(-3),
      updated_at: isoAt(-3),
    },
  ];

  const history: ClaimHistoryEntry[] = [
    {
      id: 104,
      offer_id: 'gp-9001',
      title: 'Orbital Vault',
      category: 'FREE_TO_KEEP',
      status: 'AVAILABLE',
      source_provider: 'gamerpower',
      original_price_cents: 1999,
      currency: 'EUR',
      reason: 'Verified 0.00 EUR storefront price',
      is_simulated: false,
      recorded_at: isoAt(-1),
    },
    {
      id: 103,
      offer_id: 'gp-9004',
      title: 'Iron Spire: Horizon Expansion DLC',
      category: 'FREE_EXPANSION',
      status: 'BASE_GAME_REQUIRED',
      source_provider: 'gamerpower',
      original_price_cents: 999,
      currency: 'EUR',
      reason: 'Base game AppID 502000 missing from synced library',
      is_simulated: false,
      recorded_at: isoAt(-3),
    },
    {
      id: 102,
      offer_id: 'steam-claimed-100200',
      title: 'Bastion Relay',
      category: 'FREE_TO_KEEP',
      status: 'CLAIMED',
      source_provider: 'gamerpower',
      original_price_cents: 1299,
      currency: 'EUR',
      reason: 'Confirmed in Steam library after assisted claim',
      is_simulated: false,
      recorded_at: isoAt(-150),
    },
    {
      id: 101,
      offer_id: 'gp-8801',
      title: 'Deep Station Archive',
      category: 'FREE_DLC',
      status: 'CLAIMED',
      source_provider: 'steam_store',
      original_price_cents: 699,
      currency: 'EUR',
      reason: 'Confirmed locally after Steam Store checkout',
      is_simulated: false,
      recorded_at: isoAt(-480),
    },
    {
      id: 100,
      offer_id: 'gp-8700',
      title: 'Echo Meridian',
      category: 'FREE_TO_KEEP',
      status: 'EXPIRED',
      source_provider: 'gamerpower',
      original_price_cents: 1499,
      currency: 'EUR',
      reason: 'Promotion window closed before confirmation',
      is_simulated: false,
      recorded_at: isoAt(-720),
    },
  ];

  const library: LibraryEntry[] = [
    {
      offer_id: 'steam-claimed-100200',
      steam_app_id: 100200,
      title: 'Bastion Relay',
      category: 'FREE_TO_KEEP',
      claimed_at: isoAt(-150),
      original_price_cents: 1299,
      currency: 'EUR',
      source_provider: 'gamerpower',
      ownership_status: 'OWNED',
      verification_status: 'VERIFIED',
      store_url: 'https://store.steampowered.com/app/100200/',
    },
    {
      offer_id: 'gp-8801',
      steam_app_id: 100210,
      title: 'Deep Station Archive',
      category: 'FREE_DLC',
      claimed_at: isoAt(-480),
      original_price_cents: 699,
      currency: 'EUR',
      source_provider: 'steam_store',
      ownership_status: 'OWNED',
      verification_status: 'VERIFIED',
      store_url: 'https://store.steampowered.com/app/100210/',
    },
  ];

  const providers: ProviderStat[] = [
    {
      provider_id: 'gamerpower',
      display_name: 'GamerPower',
      enabled: true,
      configured: true,
      requires_api_key: false,
      health: 'HEALTHY',
      offers_found: 5,
      error_count: 0,
      success_count: 8,
      interval_minutes: 120,
      last_success_at: isoAt(-1),
      last_error: null,
      rate_limit_note: 'Public API, ~10 req/s cap, active gamerpower.com attribution required',
    },
    {
      provider_id: 'steam_store',
      display_name: 'Steam Storefront',
      enabled: true,
      configured: true,
      requires_api_key: false,
      health: 'HEALTHY',
      offers_found: 4,
      error_count: 0,
      success_count: 8,
      interval_minutes: 120,
      last_success_at: isoAt(-1),
      last_error: null,
      rate_limit_note: 'Read-only storefront JSON (~200 req / 5 min soft storefront window)',
    },
    {
      provider_id: 'isthereanydeal',
      display_name: 'IsThereAnyDeal API v2',
      enabled: false,
      configured: false,
      requires_api_key: true,
      health: 'NOT_CONFIGURED',
      offers_found: 0,
      error_count: 0,
      success_count: 0,
      interval_minutes: 120,
      last_success_at: null,
      last_error: null,
      rate_limit_note: 'Requires user ITAD API key (ITAD-API-Key header)',
    },
    {
      provider_id: 'authorized_feeds',
      display_name: 'Authorized RSS/JSON Feeds',
      enabled: false,
      configured: false,
      requires_api_key: false,
      health: 'NOT_CONFIGURED',
      offers_found: 0,
      error_count: 0,
      success_count: 0,
      interval_minutes: 120,
      last_success_at: null,
      last_error: null,
      rate_limit_note: 'User-configured HTTPS publisher feeds only (SSRF protected)',
    },
  ];

  return {
    offers,
    queue,
    history,
    library,
    providers,
    capabilities: {
      steam_id64: '76561198000000001',
      persona_name: 'ArchivistDE',
      identity_verified: true,
      library_sync_available: true,
      library_owned_count: 142,
      store_session_mode: 'EXTERNAL_BROWSER_ONLY',
      auto_claim_supported: false,
      auto_claim_blocker:
        'Valve provides no authorized public third-party API for automatic store license claiming.',
      storage_backend: 'HARNESS_MEMORY_VAULT',
    },
    settings: makeDefaultSettings(onboardingCompleted),
    lastScanAt: isoAt(-1),
    nextScanAt: isoAt(1),
    schedulerError: null,
    steamApiKeyConfigured: true,
    itadApiKeyConfigured: false,
  };
}

export function computeHarnessStatistics(state: HarnessState): VaultStatistics {
  const activeOffers = state.offers.filter(
    (o) => (o.status === 'AVAILABLE' || o.status === 'NEW') && o.category !== 'FREE_WEEKEND' && o.category !== 'DEMO' && o.category !== 'PLAYTEST' && o.category !== 'TEMPORARY_LICENSE',
  );
  const freeToKeepCount = activeOffers.filter((o) => o.category === 'FREE_TO_KEEP').length;

  const realLibrary = state.library;
  const claimedGames = realLibrary.filter(
    (e) => e.category !== 'FREE_DLC' && e.category !== 'FREE_EXPANSION',
  ).length;
  const claimedDlcs = realLibrary.filter(
    (e) => e.category === 'FREE_DLC' || e.category === 'FREE_EXPANSION',
  ).length;
  const verifiedSavingsCents = realLibrary.reduce(
    (sum, item) => sum + (item.original_price_cents ?? 0),
    0,
  );
  const missedExpired = state.history.filter(
    (h) => !h.is_simulated && h.status === 'EXPIRED',
  ).length;

  const monthlyMap = new Map<
    string,
    { month: string; claimed_games: number; claimed_dlcs: number; expired_offers: number; savings_cents: number }
  >();

  for (const h of state.history) {
    if (h.is_simulated) continue;
    const ym = h.recorded_at.slice(0, 7);
    const existing = monthlyMap.get(ym) ?? {
      month: ym,
      claimed_games: 0,
      claimed_dlcs: 0,
      expired_offers: 0,
      savings_cents: 0,
    };
    if (h.status === 'CLAIMED') {
      if (h.category === 'FREE_DLC' || h.category === 'FREE_EXPANSION') {
        existing.claimed_dlcs += 1;
      } else {
        existing.claimed_games += 1;
      }
      existing.savings_cents += h.original_price_cents ?? 0;
    } else if (h.status === 'EXPIRED') {
      existing.expired_offers += 1;
    }
    monthlyMap.set(ym, existing);
  }

  const monthly = [...monthlyMap.values()].sort((a, b) => a.month.localeCompare(b.month));
  const yearlyMap = new Map<
    number,
    { year: number; claimed_games: number; claimed_dlcs: number; expired_offers: number; savings_cents: number }
  >();

  for (const m of monthly) {
    const year = Number(m.month.slice(0, 4)) || 2026;
    const row = yearlyMap.get(year) ?? {
      year,
      claimed_games: 0,
      claimed_dlcs: 0,
      expired_offers: 0,
      savings_cents: 0,
    };
    row.claimed_games += m.claimed_games;
    row.claimed_dlcs += m.claimed_dlcs;
    row.expired_offers += m.expired_offers;
    row.savings_cents += m.savings_cents;
    yearlyMap.set(year, row);
  }

  return {
    total_active_offers: activeOffers.length,
    free_to_keep_count: freeToKeepCount,
    claimed_games: claimedGames,
    claimed_dlcs: claimedDlcs,
    missed_expired: missedExpired,
    verified_savings_cents: verifiedSavingsCents,
    savings_currency: 'EUR',
    monthly,
    yearly: [...yearlyMap.values()].sort((a, b) => a.year - b.year),
  };
}

export function createHarnessApi(initialState: HarnessState) {
  let state = initialState;

  const filterOffers = (filter?: OfferFilter): Offer[] => {
    const now = Date.now();
    return state.offers.filter((offer) => {
      if (filter?.category) {
        if (offer.category !== filter.category) return false;
      } else if (
        !filter?.include_excluded_defaults &&
        (offer.category === 'FREE_WEEKEND' ||
          offer.category === 'DEMO' ||
          offer.category === 'PLAYTEST' ||
          offer.category === 'TEMPORARY_LICENSE')
      ) {
        return false;
      }
      if (filter?.status && offer.status !== filter.status) return false;
      if (filter?.ownership && offer.ownership_status !== filter.ownership) return false;
      if (filter?.verification && offer.verification_status !== filter.verification) return false;
      if (filter?.expiring_within_hours != null) {
        if (!offer.expires_at) return false;
        const expMs = Date.parse(offer.expires_at);
        if (Number.isNaN(expMs) || expMs <= now || expMs > now + filter.expiring_within_hours * 3_600_000) {
          return false;
        }
      }
      if (filter?.search && filter.search.trim().length > 0) {
        const needle = filter.search.trim().toLowerCase();
        const hay = `${offer.title} ${offer.description} ${offer.steam_app_id ?? ''}`.toLowerCase();
        if (!hay.includes(needle)) return false;
      }
      return true;
    });
  };

  return {
    get_dashboard_summary(): DashboardSummary {
      const stats = computeHarnessStatistics(state);
      const expiringSoon = filterOffers({ expiring_within_hours: 48 });
      return {
        statistics: stats,
        capabilities: { ...state.capabilities },
        settings: { ...state.settings },
        providers: state.providers.map((p) => ({ ...p })),
        expiring_soon: expiringSoon,
        recent_history: state.history.slice(0, 6),
        queue_count: state.queue.filter(
          (q) => q.status === 'PENDING' || q.status === 'MANUAL_ACTION_REQUIRED',
        ).length,
        queue_paused: state.queue.some((q) => q.is_paused),
        last_scan_at: state.lastScanAt,
        next_scan_at: state.nextScanAt,
        scheduler_error: state.schedulerError,
      };
    },

    list_offers(filter?: OfferFilter): Offer[] {
      return filterOffers(filter);
    },

    run_manual_scan(providerId?: string | null): ScanSummary {
      const now = new Date();
      const targetProviders = state.providers.filter(
        (p) => (!providerId || p.provider_id === providerId) && p.enabled && p.configured,
      );
      for (const p of targetProviders) {
        p.success_count += 1;
        p.last_success_at = now.toISOString();
      }
      state.lastScanAt = now.toISOString();
      state.nextScanAt = new Date(
        now.getTime() + state.settings.scan_interval_minutes * 60_000,
      ).toISOString();
      return {
        scanned_at: now.toISOString(),
        providers_succeeded: targetProviders.length,
        providers_failed: 0,
        providers_skipped_unconfigured: state.providers.filter((p) => !p.configured).length,
        total_fetched: state.offers.length,
        inserted: 0,
        updated: state.offers.length,
        expired_marked: 0,
        errors: [],
      };
    },

    get_claim_queue(): ClaimQueueItem[] {
      return state.queue.map((item) => ({ ...item }));
    },

    enqueue_claims(offerIds: string[]): EnqueueClaimsResult {
      let enqueued = 0;
      let blocked = 0;
      const nowIso = new Date().toISOString();
      const paused = state.queue.some((q) => q.is_paused);

      for (const offerId of offerIds) {
        const offer = state.offers.find((o) => o.id === offerId);
        if (!offer) continue;
        const existing = state.queue.find((q) => q.offer_id === offerId);
        if (existing) continue;

        let status = offer.status;
        let lastError: string | null = null;
        if (offer.current_price_cents !== 0) {
          status = 'FAILED';
          lastError = 'Offer price is not verified at 0.00.';
          blocked += 1;
        } else if (offer.ownership_status === 'OWNED' || offer.status === 'ALREADY_OWNED') {
          status = 'ALREADY_OWNED';
          lastError = 'Title is already in your Steam library.';
          blocked += 1;
        } else if (offer.verification_status === 'BASE_GAME_MISSING' || offer.status === 'BASE_GAME_REQUIRED') {
          status = 'BASE_GAME_REQUIRED';
          lastError = `Required base game AppID ${offer.required_base_app_id ?? 'unknown'} is not owned.`;
          blocked += 1;
        } else if (
          offer.category === 'FREE_WEEKEND' ||
          offer.category === 'DEMO' ||
          offer.category === 'PLAYTEST' ||
          offer.category === 'TEMPORARY_LICENSE'
        ) {
          status = 'SKIPPED';
          lastError = 'Excluded non-permanent license category.';
          blocked += 1;
        } else {
          status = 'PENDING';
          enqueued += 1;
        }

        state.queue.push({
          id: state.queue.length + 1,
          offer_id: offer.id,
          title: offer.title,
          category: offer.category,
          store_url: offer.store_url,
          status,
          attempts: 0,
          last_error: lastError,
          is_paused: paused,
          is_simulated: false,
          created_at: nowIso,
          updated_at: nowIso,
        });
      }

      return {
        enqueued,
        blocked,
        items: state.queue.map((i) => ({ ...i })),
      };
    },

    pause_claim_queue(): ClaimQueueItem[] {
      const nowIso = new Date().toISOString();
      state.queue = state.queue.map((q) => ({ ...q, is_paused: true, updated_at: nowIso }));
      return state.queue.map((i) => ({ ...i }));
    },

    resume_claim_queue(): ClaimQueueItem[] {
      const nowIso = new Date().toISOString();
      state.queue = state.queue.map((q) => ({ ...q, is_paused: false, updated_at: nowIso }));
      return state.queue.map((i) => ({ ...i }));
    },

    advance_assisted_claim(offerId: string): AssistedClaimStepResult {
      const item = state.queue.find((q) => q.offer_id === offerId);
      if (!item) {
        throw new Error(`Queue item not found for offer ${offerId}`);
      }
      const offer = state.offers.find((o) => o.id === offerId);
      const nowIso = new Date().toISOString();
      item.attempts += 1;
      item.updated_at = nowIso;

      if (offer && offer.current_price_cents !== 0) {
        item.status = 'FAILED';
        item.last_error = 'Safety re-check rejected non-zero price.';
        return { item: { ...item }, opened_url: null, message: item.last_error };
      }
      if (item.status === 'BASE_GAME_REQUIRED' || item.status === 'ALREADY_OWNED') {
        return {
          item: { ...item },
          opened_url: null,
          message: item.last_error ?? 'Blocked by prerequisite check.',
        };
      }

      item.status = 'MANUAL_ACTION_REQUIRED';
      item.last_error = 'Steam Store page opened. Confirm after adding the free license.';
      return {
        item: { ...item },
        opened_url: item.store_url,
        message: item.last_error,
      };
    },

    verify_assisted_claim(offerId: string, confirmedByUser = true): ClaimQueueItem {
      const item = state.queue.find((q) => q.offer_id === offerId);
      if (!item) {
        throw new Error(`Queue item not found for offer ${offerId}`);
      }
      const offer = state.offers.find((o) => o.id === offerId);
      const nowIso = new Date().toISOString();
      item.updated_at = nowIso;

      if (!confirmedByUser) {
        item.status = 'UNVERIFIED';
        item.last_error = 'License ownership could not be verified automatically.';
        return { ...item };
      }

      item.status = 'CLAIMED';
      item.last_error = null;
      if (offer) {
        offer.status = 'CLAIMED';
        offer.ownership_status = 'OWNED';
        offer.updated_at = nowIso;

        if (!state.library.some((l) => l.offer_id === offer.id)) {
          state.library.unshift({
            offer_id: offer.id,
            steam_app_id: offer.steam_app_id,
            title: offer.title,
            category: offer.category,
            claimed_at: nowIso,
            original_price_cents: offer.original_price_cents,
            currency: offer.currency,
            source_provider: offer.source_provider,
            ownership_status: 'OWNED',
            verification_status: offer.verification_status,
            store_url: offer.store_url,
          });
        }

        state.history.unshift({
          id: Date.now(),
          offer_id: offer.id,
          title: offer.title,
          category: offer.category,
          status: 'CLAIMED',
          source_provider: offer.source_provider,
          original_price_cents: offer.original_price_cents,
          currency: offer.currency,
          reason: state.capabilities.library_sync_available
            ? 'Verified after assisted claim'
            : 'Confirmed locally by user',
          is_simulated: false,
          recorded_at: nowIso,
        });
      }
      return { ...item };
    },

    list_library(): LibraryEntry[] {
      return state.library.map((entry) => ({ ...entry }));
    },

    list_history(limit = 200, includeSimulated = false): ClaimHistoryEntry[] {
      const filtered = includeSimulated
        ? state.history
        : state.history.filter((entry) => !entry.is_simulated);
      return filtered.slice(0, limit).map((e) => ({ ...e }));
    },

    get_statistics(): VaultStatistics {
      return computeHarnessStatistics(state);
    },

    list_providers(): ProviderStat[] {
      return state.providers.map((p) => ({ ...p }));
    },

    toggle_provider(providerId: string, enabled: boolean): ProviderStat[] {
      state.providers = state.providers.map((p) =>
        p.provider_id === providerId ? { ...p, enabled } : p,
      );
      return state.providers.map((p) => ({ ...p }));
    },

    test_provider(providerId: string): ProviderTestResult {
      const found = state.providers.find((p) => p.provider_id === providerId);
      if (!found) {
        return { provider_id: providerId, ok: false, latency_ms: 0, message: 'Unknown provider' };
      }
      if (!found.configured) {
        return {
          provider_id: providerId,
          ok: false,
          latency_ms: 0,
          message: 'Not configured',
        };
      }
      return {
        provider_id: providerId,
        ok: true,
        latency_ms: 42,
        message: 'HTTP 200',
      };
    },

    save_provider_api_key(providerId: string, apiKey: string): ProviderStat[] {
      const trimmed = apiKey.trim();
      const configured = trimmed.length > 0;
      if (providerId === 'isthereanydeal') {
        state.itadApiKeyConfigured = configured;
        state.providers = state.providers.map((p) =>
          p.provider_id === 'isthereanydeal'
            ? {
                ...p,
                configured,
                enabled: configured,
                health: configured ? 'HEALTHY' : 'NOT_CONFIGURED',
              }
            : p,
        );
      } else if (providerId === 'steam_web_api') {
        state.steamApiKeyConfigured = configured;
        state.capabilities.library_sync_available =
          state.capabilities.identity_verified && configured;
      }
      return state.providers.map((p) => ({ ...p }));
    },

    get_auth_capabilities(): AuthCapabilities {
      return { ...state.capabilities };
    },

    start_steam_openid_login(): AuthCapabilities {
      state.capabilities = {
        ...state.capabilities,
        steam_id64: '76561198000000001',
        persona_name: 'ArchivistDE',
        identity_verified: true,
        library_sync_available: state.steamApiKeyConfigured,
        library_owned_count: state.steamApiKeyConfigured ? 142 : null,
      };
      return { ...state.capabilities };
    },

    sync_steam_library(): AuthCapabilities {
      if (state.capabilities.identity_verified && state.steamApiKeyConfigured) {
        state.capabilities.library_sync_available = true;
        state.capabilities.library_owned_count = 142;
      }
      return { ...state.capabilities };
    },

    disconnect_steam(): AuthCapabilities {
      state.capabilities = {
        ...makeEmptyCapabilities(),
        storage_backend: state.capabilities.storage_backend,
      };
      return { ...state.capabilities };
    },

    purge_all_auth_data(): AuthCapabilities {
      state.steamApiKeyConfigured = false;
      state.itadApiKeyConfigured = false;
      state.capabilities = {
        ...makeEmptyCapabilities(),
        storage_backend: state.capabilities.storage_backend,
      };
      state.providers = state.providers.map((p) =>
        p.provider_id === 'isthereanydeal'
          ? { ...p, configured: false, enabled: false, health: 'NOT_CONFIGURED' }
          : p,
      );
      return { ...state.capabilities };
    },

    get_settings(): AppSettings {
      return { ...state.settings };
    },

    update_settings(next: AppSettings): AppSettings {
      const sanitized: AppSettings = {
        ...next,
        operating_mode: next.operating_mode === 'AUTO_CLAIM' ? 'ASSISTED_CLAIM' : next.operating_mode,
        feed_urls: normalizeFeedUrls(next.feed_urls),
        gamerpower_platforms: normalizeGamerpowerPlatforms(next.gamerpower_platforms),
      };
      state.settings = sanitized;
      return { ...state.settings };
    },

    export_data(format: 'json' | 'csv'): ExportDataResult {
      if (format === 'json') {
        const content = JSON.stringify(state.offers, null, 2);
        return {
          format: 'json',
          record_count: state.offers.length,
          file_path: 'steamfreevault-offers.json',
          content,
        };
      }
      const header = 'id,offer_id,title,category,status,source_provider,original_price_cents,currency,reason,recorded_at';
      const rows = state.history
        .filter((h) => !h.is_simulated)
        .map((h) =>
          [
            h.id,
            h.offer_id,
            `"${h.title.replace(/"/g, '""')}"`,
            h.category,
            h.status,
            h.source_provider,
            h.original_price_cents ?? '',
            h.currency ?? '',
            `"${(h.reason ?? '').replace(/"/g, '""')}"`,
            h.recorded_at,
          ].join(','),
        );
      return {
        format: 'csv',
        record_count: rows.length,
        file_path: 'steamfreevault-history.csv',
        content: [header, ...rows].join('\n'),
      };
    },

    create_backup(): BackupResult {
      const ts = new Date().toISOString();
      return {
        file_path: `backups/steamfreevault-${ts.slice(0, 10)}.db`,
        created_at: ts,
      };
    },

    restore_backup(backupPath: string): IntegrityCheckResult {
      if (!backupPath.trim()) {
        throw new Error('Backup path is required');
      }
      return {
        ok: true,
        status: 'ok',
        schema_version: 1,
      };
    },

    check_db_integrity(): IntegrityCheckResult {
      return {
        ok: true,
        status: 'ok',
        schema_version: 1,
      };
    },

    check_for_updates(): UpdateCheckResult {
      return {
        current_version: '1.0.0',
        latest_version: '1.0.0',
        update_available: false,
        release_url: 'https://github.com/steamfreevault/steamfreevault/releases',
        checked_at: new Date().toISOString(),
      };
    },

    reset_application(): AppSettings {
      state = createHarnessState({ empty: true, onboardingIncomplete: true });
      return { ...state.settings };
    },

    complete_onboarding(): AppSettings {
      state.settings.onboarding_completed = true;
      return { ...state.settings };
    },
  };
}
