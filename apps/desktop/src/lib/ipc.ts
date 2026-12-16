import { invoke, isTauri } from '@tauri-apps/api/core';
import { isValidExternalUrl } from './format';
import { createHarnessApi, createHarnessState, type HarnessState } from './harness';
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

export type IpcCommand =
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

export function createHarnessClient(initialState?: HarnessState): VaultClient {
  const params =
    typeof window !== 'undefined' ? new URLSearchParams(window.location.search) : new URLSearchParams();
  const empty = params.get('fixture') === 'empty';
  const onboardingIncomplete = params.get('onboarding') === '1';
  const forceError = params.get('fixture') === 'error';
  const api = createHarnessApi(
    initialState ?? createHarnessState({ empty, onboardingIncomplete }),
  );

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
  };
}
