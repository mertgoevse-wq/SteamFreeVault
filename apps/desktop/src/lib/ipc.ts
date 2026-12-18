import { invoke, isTauri } from '@tauri-apps/api/core';
import {
  createAuroraDemoSnapshot,
  generateSyntheticGameWallEntries,
} from './auroraHarness';
import { isValidExternalUrl } from './format';
import { createHarnessApi, createHarnessState, type HarnessState } from './harness';
import type {
  AuroraIpcCommand,
  AuroraSnapshot,
  AuroraStoreId,
  AuroraUiPreferences,
  ClaimEvidenceRecord,
  GameWallEntry,
  JournalEntry,
  MediaCacheStats,
  NotificationItem,
  StoreAccountProfile,
  StoreDoctorProvider,
  VaultDoctorCheck,
} from '../types/aurora';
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
  RuntimeMode,
  ScanSummary,
  UpdateCheckResult,
  VaultStatistics,
} from '../types/vault';

export type LegacyIpcCommand =
  | 'get_dashboard_summary'
  | 'list_offers'
  | 'run_manual_scan'
  | 'get_claim_queue'
  | 'enqueue_claims'
  | 'pause_claim_queue'
  | 'resume_claim_queue'
  | 'advance_assisted_claim'
  | 'verify_assisted_claim'
  | 'list_library'
  | 'list_history'
  | 'get_statistics'
  | 'list_providers'
  | 'toggle_provider'
  | 'test_provider'
  | 'save_provider_api_key'
  | 'get_auth_capabilities'
  | 'start_steam_openid_login'
  | 'sync_steam_library'
  | 'disconnect_steam'
  | 'purge_all_auth_data'
  | 'get_settings'
  | 'update_settings'
  | 'export_data'
  | 'create_backup'
  | 'restore_backup'
  | 'check_db_integrity'
  | 'open_verified_url'
  | 'check_for_updates'
  | 'reset_application'
  | 'complete_onboarding';

export type IpcCommand = LegacyIpcCommand | AuroraIpcCommand;

export interface VaultClient {
  runtimeMode: RuntimeMode;
  getDashboardSummary(): Promise<DashboardSummary>;
  listOffers(filter?: OfferFilter): Promise<Offer[]>;
  runManualScan(providerId?: string | null): Promise<ScanSummary>;
  getClaimQueue(): Promise<ClaimQueueItem[]>;
  enqueueClaims(offerIds: string[]): Promise<EnqueueClaimsResult>;
  pauseClaimQueue(): Promise<ClaimQueueItem[]>;
  resumeClaimQueue(): Promise<ClaimQueueItem[]>;
  advanceAssistedClaim(offerId: string): Promise<AssistedClaimStepResult>;
  verifyAssistedClaim(offerId: string, confirmedByUser?: boolean): Promise<ClaimQueueItem>;
  listLibrary(): Promise<LibraryEntry[]>;
  listHistory(limit?: number, includeSimulated?: boolean): Promise<ClaimHistoryEntry[]>;
  getStatistics(): Promise<VaultStatistics>;
  listProviders(): Promise<ProviderStat[]>;
  toggleProvider(providerId: string, enabled: boolean): Promise<ProviderStat[]>;
  testProvider(providerId: string): Promise<ProviderTestResult>;
  saveProviderApiKey(providerId: string, apiKey: string): Promise<ProviderStat[]>;
  getAuthCapabilities(): Promise<AuthCapabilities>;
  startSteamOpenIdLogin(): Promise<AuthCapabilities>;
  syncSteamLibrary(): Promise<AuthCapabilities>;
  disconnectSteam(): Promise<AuthCapabilities>;
  purgeAllAuthData(): Promise<AuthCapabilities>;
  getSettings(): Promise<AppSettings>;
  updateSettings(settings: AppSettings): Promise<AppSettings>;
  exportData(format: 'json' | 'csv'): Promise<ExportDataResult>;
  createBackup(): Promise<BackupResult>;
  restoreBackup(backupPath: string): Promise<IntegrityCheckResult>;
  checkDbIntegrity(): Promise<IntegrityCheckResult>;
  openVerifiedUrl(url: string): Promise<string>;
  checkForUpdates(): Promise<UpdateCheckResult>;
  resetApplication(): Promise<AppSettings>;
  completeOnboarding(): Promise<AppSettings>;
  // Aurora platform IPC surface
  getAuroraSnapshot(): Promise<AuroraSnapshot>;
  clearMediaCache(): Promise<MediaCacheStats>;
  switchVaultProfile(profileId: string): Promise<string>;
  upsertStoreAccount(account: StoreAccountProfile): Promise<StoreAccountProfile[]>;
  removeStoreAccount(accountId: string): Promise<StoreAccountProfile[]>;
  importManualLibraryJson(store: AuroraStoreId, rawJson: string): Promise<{ imported: number; entries: GameWallEntry[] }>;
  applyVaultDoctorFix(checkId: string, undo?: boolean): Promise<VaultDoctorCheck[]>;
  saveJournalEntry(entry: JournalEntry): Promise<JournalEntry[]>;
  runClaimSentinelDryRun(offerId: string): Promise<ClaimEvidenceRecord>;
  recheckStoreProvider(providerId: string): Promise<StoreDoctorProvider>;
  updateNotificationState(
    notificationId: number,
    patch: Partial<Pick<NotificationItem, 'isRead' | 'isArchived' | 'muted' | 'priority'>>,
  ): Promise<NotificationItem[]>;
  saveAuroraPreferences(prefs: AuroraUiPreferences): Promise<AuroraUiPreferences>;
}

export class RuntimeRequiredError extends Error {
  constructor(command: IpcCommand) {
    super(`Native Tauri desktop runtime required to invoke '${command}'.`);
    this.name = 'RuntimeRequiredError';
  }
}

export function detectRuntimeMode(search?: string): RuntimeMode {
  if (typeof window !== 'undefined' && isTauri()) {
    return 'tauri';
  }
  const queryString = search ?? (typeof window !== 'undefined' ? window.location.search : '');
  const params = new URLSearchParams(queryString);
  if (params.get('harness') === '1') {
    return 'harness';
  }
  return 'runtime-required';
}

function invokeTauri<T>(command: IpcCommand, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}

function triggerBrowserDownload(filename: string, content: string, mime: string): void {
  if (typeof document === 'undefined' || typeof URL.createObjectURL !== 'function') {
    return;
  }
  try {
    const blob = new Blob([content], { type: mime });
    const objectUrl = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = objectUrl;
    anchor.download = filename;
    document.body.appendChild(anchor);
    anchor.click();
    document.body.removeChild(anchor);
    URL.revokeObjectURL(objectUrl);
  } catch {
    // Downloads are best-effort: an unavailable object URL must not discard the export result.
  }
}

export function createHarnessClient(
  initialState?: HarnessState,
  initialAurora?: AuroraSnapshot,
): VaultClient {
  const params =
    typeof window !== 'undefined' ? new URLSearchParams(window.location.search) : new URLSearchParams();
  const empty = params.get('fixture') === 'empty';
  const onboardingIncomplete = params.get('onboarding') === '1';
  const forceError = params.get('fixture') === 'error';
  const syntheticCountRaw = Number(params.get('synthetic') ?? '0');
  const api = createHarnessApi(
    initialState ?? createHarnessState({ empty, onboardingIncomplete }),
  );

  const auroraState: AuroraSnapshot =
    initialAurora ?? createAuroraDemoSnapshot({ empty });

  if (Number.isFinite(syntheticCountRaw) && syntheticCountRaw > 0) {
    const bounded = Math.min(50_000, Math.floor(syntheticCountRaw));
    auroraState.games = [...auroraState.games, ...generateSyntheticGameWallEntries(bounded)];
  }

  const failIfForced = (op: string): void => {
    if (forceError) {
      throw new Error(`Simulated IPC error during ${op}`);
    }
  };

  return {
    runtimeMode: 'harness',
    getDashboardSummary: () => {
      failIfForced('get_dashboard_summary');
      return Promise.resolve(api.get_dashboard_summary());
    },
    listOffers: (filter) => {
      failIfForced('list_offers');
      return Promise.resolve(api.list_offers(filter));
    },
    runManualScan: (providerId) => {
      failIfForced('run_manual_scan');
      return Promise.resolve(api.run_manual_scan(providerId));
    },
    getClaimQueue: () => {
      failIfForced('get_claim_queue');
      return Promise.resolve(api.get_claim_queue());
    },
    enqueueClaims: (offerIds) => {
      failIfForced('enqueue_claims');
      return Promise.resolve(api.enqueue_claims(offerIds));
    },
    pauseClaimQueue: () => Promise.resolve(api.pause_claim_queue()),
    resumeClaimQueue: () => Promise.resolve(api.resume_claim_queue()),
    advanceAssistedClaim: (offerId) => Promise.resolve(api.advance_assisted_claim(offerId)),
    verifyAssistedClaim: (offerId, confirmedByUser = true) =>
      Promise.resolve(api.verify_assisted_claim(offerId, confirmedByUser)),
    listLibrary: () => Promise.resolve(api.list_library()),
    listHistory: (limit, includeSimulated) =>
      Promise.resolve(api.list_history(limit, includeSimulated)),
    getStatistics: () => Promise.resolve(api.get_statistics()),
    listProviders: () => Promise.resolve(api.list_providers()),
    toggleProvider: (providerId, enabled) =>
      Promise.resolve(api.toggle_provider(providerId, enabled)),
    testProvider: (providerId) => Promise.resolve(api.test_provider(providerId)),
    saveProviderApiKey: (providerId, apiKey) =>
      Promise.resolve(api.save_provider_api_key(providerId, apiKey)),
    getAuthCapabilities: () => Promise.resolve(api.get_auth_capabilities()),
    startSteamOpenIdLogin: () => Promise.resolve(api.start_steam_openid_login()),
    syncSteamLibrary: () => Promise.resolve(api.sync_steam_library()),
    disconnectSteam: () => Promise.resolve(api.disconnect_steam()),
    purgeAllAuthData: () => Promise.resolve(api.purge_all_auth_data()),
    getSettings: () => Promise.resolve(api.get_settings()),
    updateSettings: (settings) => Promise.resolve(api.update_settings(settings)),
    exportData: (format) => {
      const result = api.export_data(format);
      if (result.content !== undefined) {
        triggerBrowserDownload(
          result.file_path,
          result.content,
          format === 'json' ? 'application/json' : 'text/csv;charset=utf-8',
        );
      }
      return Promise.resolve(result);
    },
    createBackup: () => Promise.resolve(api.create_backup()),
    restoreBackup: (backupPath) => Promise.resolve(api.restore_backup(backupPath)),
    checkDbIntegrity: () => Promise.resolve(api.check_db_integrity()),
    openVerifiedUrl: (url) => {
      if (!isValidExternalUrl(url)) {
        return Promise.reject(new Error('URL rejected by SteamFreeVault external allowlist'));
      }
      return Promise.resolve(url);
    },
    checkForUpdates: () => Promise.resolve(api.check_for_updates()),
    resetApplication: () => Promise.resolve(api.reset_application()),
    completeOnboarding: () => Promise.resolve(api.complete_onboarding()),

    getAuroraSnapshot: () => {
      failIfForced('get_aurora_snapshot');
      return Promise.resolve({
        ...auroraState,
        games: [...auroraState.games],
        accounts: [...auroraState.accounts],
        vaultDoctorChecks: [...auroraState.vaultDoctorChecks],
        journalEntries: [...auroraState.journalEntries],
        claimEvidence: [...auroraState.claimEvidence],
        storeDoctorProviders: [...auroraState.storeDoctorProviders],
        notifications: [...auroraState.notifications],
      });
    },
    clearMediaCache: () => {
      auroraState.mediaCache = {
        usedBytes: 0,
        capBytes: auroraState.mediaCache.capBytes,
        itemCount: 0,
        lastClearedAt: new Date().toISOString(),
      };
      return Promise.resolve({ ...auroraState.mediaCache });
    },
    switchVaultProfile: (profileId) => {
      auroraState.activeProfileId = profileId;
      return Promise.resolve(profileId);
    },
    upsertStoreAccount: (account) => {
      const idx = auroraState.accounts.findIndex((a) => a.id === account.id);
      if (idx >= 0) {
        auroraState.accounts[idx] = account;
      } else {
        auroraState.accounts.push(account);
      }
      return Promise.resolve([...auroraState.accounts]);
    },
    removeStoreAccount: (accountId) => {
      auroraState.accounts = auroraState.accounts.filter((a) => a.id !== accountId);
      return Promise.resolve([...auroraState.accounts]);
    },
    importManualLibraryJson: (store, rawJson) => {
      let parsed: unknown;
      try {
        parsed = JSON.parse(rawJson);
      } catch {
        return Promise.reject(new Error('Invalid JSON payload for manual library import.'));
      }
      if (!Array.isArray(parsed)) {
        return Promise.reject(new Error('Manual library JSON must be an array of game entries.'));
      }
      const created: GameWallEntry[] = [];
      for (const item of parsed) {
        if (!item || typeof item !== 'object' || Array.isArray(item)) continue;
        const rec = item as Record<string, unknown>;
        const title = typeof rec['title'] === 'string' ? rec['title'].trim() : '';
        if (!title) continue;
        const id = `manual-${store}-${Date.now()}-${created.length}`;
        const entry: GameWallEntry = {
          id,
          canonicalGameId: `cg-${id}`,
          title,
          store,
          accountId: `acc-${store}-import`,
          accountLabel: `${store.toUpperCase()} Manual Import`,
          licenseType: store === 'gog' || store === 'itch_io' ? 'drm_free' : 'permanent',
          ownershipStatus: 'OWNED',
          edition: typeof rec['edition'] === 'string' ? rec['edition'] : 'Standard Edition',
          genres: Array.isArray(rec['genres'])
            ? rec['genres'].filter((g): g is string => typeof g === 'string')
            : ['Imported'],
          osCompatibility: ['windows'],
          hardwareFit: 'unknown',
          linuxCompat: 'unknown',
          installStatus: 'not_installed',
          hasDlc: false,
          dlcCount: 0,
          franchise: null,
          subscriptionService: null,
          drmFree: store === 'gog' || store === 'itch_io',
          playStatus: 'unplayed',
          personalRating: null,
          priority: 3,
          estimatedMinutes: 60,
          tags: ['manual-import'],
          favorite: false,
          collectionIds: [],
          metadataSource: 'Manual JSON Import',
          releaseYear: 2025,
          releaseDate: '2025-01-01',
          addedAt: new Date().toISOString(),
          coverUrl: null,
          heroUrl: null,
          developer: 'Unknown',
          publisher: 'Unknown',
          description: 'Imported manually via Vault Passport JSON.',
          languages: ['English'],
          storeUrl: 'https://store.steampowered.com/account/licenses/',
          notes: '',
          screenshots: [],
          trailers: [],
          minSpecs: { os: 'Windows 10', cpu: 'Unknown', ramMb: 8192, gpu: 'Unknown', storageGb: 5 },
          recSpecs: { os: 'Windows 11', cpu: 'Unknown', ramMb: 16384, gpu: 'Unknown', storageGb: 10 },
          editions: [],
          dlcs: [],
          similarGameIds: [],
        };
        created.push(entry);
        auroraState.games.unshift(entry);
      }
      return Promise.resolve({ imported: created.length, entries: created });
    },
    applyVaultDoctorFix: (checkId, undo = false) => {
      auroraState.vaultDoctorChecks = auroraState.vaultDoctorChecks.map((check) =>
        check.id === checkId
          ? {
              ...check,
              fixed: !undo,
              status: undo ? 'attention' : 'healthy',
            }
          : check,
      );
      return Promise.resolve([...auroraState.vaultDoctorChecks]);
    },
    saveJournalEntry: (entry) => {
      const idx = auroraState.journalEntries.findIndex((e) => e.id === entry.id);
      if (idx >= 0) {
        auroraState.journalEntries[idx] = entry;
      } else {
        auroraState.journalEntries.unshift(entry);
      }
      return Promise.resolve([...auroraState.journalEntries]);
    },
    runClaimSentinelDryRun: (offerId) => {
      const record: ClaimEvidenceRecord = {
        id: auroraState.claimEvidence.length + 1,
        offerId,
        title: `Dry-Run Check (${offerId})`,
        storeId: 'steam',
        accountLabel: 'Steam Main (ArchivistDE)',
        sourceProvider: 'steam_store',
        validatedAt: new Date().toISOString(),
        verifiedPriceMinor: 0,
        currency: 'EUR',
        priceStatus: 'VERIFIED',
        userDecision: 'dry_run',
        claimMode: 'DRY_RUN',
        actionResult: 'AVAILABLE',
        ownershipConfirmed: false,
        errorReason: null,
      };
      auroraState.claimEvidence.unshift(record);
      return Promise.resolve(record);
    },
    recheckStoreProvider: (providerId) => {
      const nowIso = new Date().toISOString();
      auroraState.storeDoctorProviders = auroraState.storeDoctorProviders.map((provider) =>
        provider.id === providerId
          ? {
              ...provider,
              lastCheckedAt: nowIso,
              latencyMs: provider.health === 'NOT_CONFIGURED' ? null : 135,
            }
          : provider,
      );
      const found = auroraState.storeDoctorProviders.find((p) => p.id === providerId);
      if (!found) {
        return Promise.reject(new Error(`Unknown provider: ${providerId}`));
      }
      return Promise.resolve({ ...found });
    },
    updateNotificationState: (notificationId, patch) => {
      auroraState.notifications = auroraState.notifications.map((item) =>
        item.id === notificationId ? { ...item, ...patch } : item,
      );
      return Promise.resolve([...auroraState.notifications]);
    },
    saveAuroraPreferences: (prefs) => Promise.resolve(prefs),
  };
}

export function createVaultClient(search?: string): VaultClient {
  const mode = detectRuntimeMode(search);
  if (mode === 'harness') {
    return createHarnessClient();
  }

  if (mode === 'runtime-required') {
    const rejectCommand = <T>(cmd: IpcCommand): Promise<T> =>
      Promise.reject(new RuntimeRequiredError(cmd));

    return {
      runtimeMode: 'runtime-required',
      getDashboardSummary: () => rejectCommand('get_dashboard_summary'),
      listOffers: () => rejectCommand('list_offers'),
      runManualScan: () => rejectCommand('run_manual_scan'),
      getClaimQueue: () => rejectCommand('get_claim_queue'),
      enqueueClaims: () => rejectCommand('enqueue_claims'),
      pauseClaimQueue: () => rejectCommand('pause_claim_queue'),
      resumeClaimQueue: () => rejectCommand('resume_claim_queue'),
      advanceAssistedClaim: () => rejectCommand('advance_assisted_claim'),
      verifyAssistedClaim: () => rejectCommand('verify_assisted_claim'),
      listLibrary: () => rejectCommand('list_library'),
      listHistory: () => rejectCommand('list_history'),
      getStatistics: () => rejectCommand('get_statistics'),
      listProviders: () => rejectCommand('list_providers'),
      toggleProvider: () => rejectCommand('toggle_provider'),
      testProvider: () => rejectCommand('test_provider'),
      saveProviderApiKey: () => rejectCommand('save_provider_api_key'),
      getAuthCapabilities: () => rejectCommand('get_auth_capabilities'),
      startSteamOpenIdLogin: () => rejectCommand('start_steam_openid_login'),
      syncSteamLibrary: () => rejectCommand('sync_steam_library'),
      disconnectSteam: () => rejectCommand('disconnect_steam'),
      purgeAllAuthData: () => rejectCommand('purge_all_auth_data'),
      getSettings: () => rejectCommand('get_settings'),
      updateSettings: () => rejectCommand('update_settings'),
      exportData: () => rejectCommand('export_data'),
      createBackup: () => rejectCommand('create_backup'),
      restoreBackup: () => rejectCommand('restore_backup'),
      checkDbIntegrity: () => rejectCommand('check_db_integrity'),
      openVerifiedUrl: () => rejectCommand('open_verified_url'),
      checkForUpdates: () => rejectCommand('check_for_updates'),
      resetApplication: () => rejectCommand('reset_application'),
      completeOnboarding: () => rejectCommand('complete_onboarding'),
      getAuroraSnapshot: () => rejectCommand('get_aurora_snapshot'),
      clearMediaCache: () => rejectCommand('clear_media_cache'),
      switchVaultProfile: () => rejectCommand('switch_vault_profile'),
      upsertStoreAccount: () => rejectCommand('upsert_store_account'),
      removeStoreAccount: () => rejectCommand('remove_store_account'),
      importManualLibraryJson: () => rejectCommand('import_manual_library_json'),
      applyVaultDoctorFix: () => rejectCommand('apply_vault_doctor_fix'),
      saveJournalEntry: () => rejectCommand('save_journal_entry'),
      runClaimSentinelDryRun: () => rejectCommand('run_claim_sentinel_dry_run'),
      recheckStoreProvider: () => rejectCommand('recheck_store_provider'),
      updateNotificationState: () => rejectCommand('update_notification_state'),
      saveAuroraPreferences: () => rejectCommand('save_aurora_preferences'),
    };
  }

  return {
    runtimeMode: 'tauri',
    getDashboardSummary: () => invokeTauri<DashboardSummary>('get_dashboard_summary'),
    listOffers: (filter) => invokeTauri<Offer[]>('list_offers', { filter: filter ?? {} }),
    runManualScan: (providerId) =>
      invokeTauri<ScanSummary>('run_manual_scan', { providerId: providerId ?? null }),
    getClaimQueue: () => invokeTauri<ClaimQueueItem[]>('get_claim_queue'),
    enqueueClaims: (offerIds) => invokeTauri<EnqueueClaimsResult>('enqueue_claims', { offerIds }),
    pauseClaimQueue: () => invokeTauri<ClaimQueueItem[]>('pause_claim_queue'),
    resumeClaimQueue: () => invokeTauri<ClaimQueueItem[]>('resume_claim_queue'),
    advanceAssistedClaim: (offerId) =>
      invokeTauri<AssistedClaimStepResult>('advance_assisted_claim', { offerId }),
    verifyAssistedClaim: (offerId, confirmedByUser = true) =>
      invokeTauri<ClaimQueueItem>('verify_assisted_claim', { offerId, confirmedByUser }),
    listLibrary: () => invokeTauri<LibraryEntry[]>('list_library'),
    listHistory: (limit = 200, includeSimulated = false) =>
      invokeTauri<ClaimHistoryEntry[]>('list_history', { limit, includeSimulated }),
    getStatistics: () => invokeTauri<VaultStatistics>('get_statistics'),
    listProviders: () => invokeTauri<ProviderStat[]>('list_providers'),
    toggleProvider: (providerId, enabled) =>
      invokeTauri<ProviderStat[]>('toggle_provider', { providerId, enabled }),
    testProvider: (providerId) => invokeTauri<ProviderTestResult>('test_provider', { providerId }),
    saveProviderApiKey: (providerId, apiKey) =>
      invokeTauri<ProviderStat[]>('save_provider_api_key', { providerId, apiKey }),
    getAuthCapabilities: () => invokeTauri<AuthCapabilities>('get_auth_capabilities'),
    startSteamOpenIdLogin: () => invokeTauri<AuthCapabilities>('start_steam_openid_login'),
    syncSteamLibrary: () => invokeTauri<AuthCapabilities>('sync_steam_library'),
    disconnectSteam: () => invokeTauri<AuthCapabilities>('disconnect_steam'),
    purgeAllAuthData: () => invokeTauri<AuthCapabilities>('purge_all_auth_data'),
    getSettings: () => invokeTauri<AppSettings>('get_settings'),
    updateSettings: (settings) => invokeTauri<AppSettings>('update_settings', { settings }),
    exportData: (format) => invokeTauri<ExportDataResult>('export_data', { format }),
    createBackup: () => invokeTauri<BackupResult>('create_backup'),
    restoreBackup: (backupPath) =>
      invokeTauri<IntegrityCheckResult>('restore_backup', { backupPath }),
    checkDbIntegrity: () => invokeTauri<IntegrityCheckResult>('check_db_integrity'),
    openVerifiedUrl: async (url) => {
      if (!isValidExternalUrl(url)) {
        throw new Error('URL rejected by SteamFreeVault external allowlist');
      }
      return invokeTauri<string>('open_verified_url', { url });
    },
    checkForUpdates: () => invokeTauri<UpdateCheckResult>('check_for_updates'),
    resetApplication: () => invokeTauri<AppSettings>('reset_application'),
    completeOnboarding: () => invokeTauri<AppSettings>('complete_onboarding'),
    getAuroraSnapshot: () => invokeTauri<AuroraSnapshot>('get_aurora_snapshot'),
    clearMediaCache: () => invokeTauri<MediaCacheStats>('clear_media_cache'),
    switchVaultProfile: (profileId) => invokeTauri<string>('switch_vault_profile', { profileId }),
    upsertStoreAccount: (account) =>
      invokeTauri<StoreAccountProfile[]>('upsert_store_account', { account }),
    removeStoreAccount: (accountId) =>
      invokeTauri<StoreAccountProfile[]>('remove_store_account', { accountId }),
    importManualLibraryJson: (store, rawJson) =>
      invokeTauri<{ imported: number; entries: GameWallEntry[] }>('import_manual_library_json', {
        store,
        rawJson,
      }),
    applyVaultDoctorFix: (checkId, undo = false) =>
      invokeTauri<VaultDoctorCheck[]>('apply_vault_doctor_fix', { checkId, undo }),
    saveJournalEntry: (entry) => invokeTauri<JournalEntry[]>('save_journal_entry', { entry }),
    runClaimSentinelDryRun: (offerId) =>
      invokeTauri<ClaimEvidenceRecord>('run_claim_sentinel_dry_run', { offerId }),
    recheckStoreProvider: (providerId) =>
      invokeTauri<StoreDoctorProvider>('recheck_store_provider', { providerId }),
    updateNotificationState: (notificationId, patch) =>
      invokeTauri<NotificationItem[]>('update_notification_state', { notificationId, patch }),
    saveAuroraPreferences: (prefs) =>
      invokeTauri<AuroraUiPreferences>('save_aurora_preferences', { prefs }),
  };
}
