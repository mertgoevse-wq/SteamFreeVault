import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import logoMark from './assets/logo-mark.png';
import { CommandPalette } from './components/CommandPalette';
import { Icon } from './components/Icon';
import { OnboardingWizard } from './components/OnboardingWizard';
import { Sidebar } from './components/Sidebar';
import { ToastStack, type ToastItem, type ToastTone } from './components/ToastStack';
import { getCatalog } from './i18n';
import { createVaultClient, type VaultClient } from './lib/ipc';
import { isCommandPaletteShortcut } from './lib/keyboard';
import type {
  AppSettings,
  AppView,
  ClaimHistoryEntry,
  ClaimQueueItem,
  DashboardSummary,
  LibraryEntry,
  Offer,
  ProviderStat,
  ThemePreference,
} from './types/vault';
import { ClaimQueueView } from './views/ClaimQueueView';
import { DiscoverView } from './views/DiscoverView';
import { DlcsView } from './views/DlcsView';
import { FreeToKeepView } from './views/FreeToKeepView';
import { FreeToPlayView } from './views/FreeToPlayView';
import { HistoryView } from './views/HistoryView';
import { LibraryView } from './views/LibraryView';
import { OverviewView } from './views/OverviewView';
import { ProvidersView } from './views/ProvidersView';
import { SettingsView } from './views/SettingsView';
import { StatisticsView } from './views/StatisticsView';

interface AppProps {
  client?: VaultClient;
}

const CONCRETE_THEMES: readonly ThemePreference[] = [
  'dark',
  'light',
  'midnight',
  'forest',
  'ember',
  'slate',
  'sand',
  'nightshade',
];

/**
 * Maps a stored theme preference onto the palette name written to
 * `document.documentElement.dataset.theme`. Only `system` consults the OS
 * preference; every other supported value is applied verbatim. Unknown values
 * fall back to `dark` so a stale settings file can never leave the UI unstyled.
 */
function resolveDocumentTheme(preference: string): ThemePreference {
  if (preference === 'system') {
    if (typeof window !== 'undefined' && typeof window.matchMedia === 'function') {
      return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
    }
    return 'dark';
  }
  const match = CONCRETE_THEMES.find((theme) => theme === preference);
  return match ?? 'dark';
}

export function App({ client: providedClient }: AppProps) {
  const client = useMemo(() => providedClient ?? createVaultClient(), [providedClient]);

  const [activeView, setActiveView] = useState<AppView>('overview');
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [offers, setOffers] = useState<Offer[]>([]);
  const [queue, setQueue] = useState<ClaimQueueItem[]>([]);
  const [library, setLibrary] = useState<LibraryEntry[]>([]);
  const [history, setHistory] = useState<ClaimHistoryEntry[]>([]);
  const [providers, setProviders] = useState<ProviderStat[]>([]);

  const [includeSimulatedHistory, setIncludeSimulatedHistory] = useState(false);
  const [loading, setLoading] = useState(true);
  const [isScanning, setIsScanning] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const toastIdRef = useRef(0);
  const [wizardOpen, setWizardOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [nowMs, setNowMs] = useState(() => Date.now());

  const activeLanguage = summary?.settings.language ?? 'en';
  const activeThemePref = summary?.settings.theme ?? 'dark';
  const t = useMemo(() => getCatalog(activeLanguage), [activeLanguage]);

  useEffect(() => {
    const applyTheme = () => {
      document.documentElement.dataset['theme'] = resolveDocumentTheme(activeThemePref);
    };
    applyTheme();
    if (activeThemePref !== 'system' || typeof window.matchMedia !== 'function') {
      return;
    }
    const mq = window.matchMedia('(prefers-color-scheme: light)');
    const onChange = () => { applyTheme(); };
    mq.addEventListener('change', onChange);
    return () => { mq.removeEventListener('change', onChange); };
  }, [activeThemePref]);

  useEffect(() => {
    document.documentElement.lang = activeLanguage === 'de' ? 'de' : 'en';
  }, [activeLanguage]);

  useEffect(() => {
    const timer = window.setInterval(() => { setNowMs(Date.now()); }, 60_000);
    return () => { window.clearInterval(timer); };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!isCommandPaletteShortcut(event)) {
        return;
      }
      event.preventDefault();
      setPaletteOpen((open) => !open);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => { window.removeEventListener('keydown', onKeyDown); };
  }, []);

  const loadAll = useCallback(
    async (simFlag = includeSimulatedHistory) => {
      if (client.runtimeMode === 'runtime-required') {
        setLoading(false);
        return;
      }
      setErrorMsg(null);
      try {
        const [sum, offerList, queueList, libList, histList, provList] = await Promise.all([
          client.getDashboardSummary(),
          client.listOffers({ include_excluded_defaults: true }),
          client.getClaimQueue(),
          client.listLibrary(),
          client.listHistory(250, simFlag),
          client.listProviders(),
        ]);
        setSummary(sum);
        setOffers(offerList);
        setQueue(queueList);
        setLibrary(libList);
        setHistory(histList);
        setProviders(provList);
        if (!sum.settings.onboarding_completed) {
          setWizardOpen(true);
        }
      } catch (err) {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      } finally {
        setLoading(false);
      }
    },
    [client, includeSimulatedHistory],
  );

  useEffect(() => {
    void loadAll(includeSimulatedHistory);
  }, [loadAll, includeSimulatedHistory]);

  const queuedOfferIds = useMemo(() => new Set(queue.map((item) => item.offer_id)), [queue]);

  const pushToast = useCallback((message: string, tone: ToastTone = 'success') => {
    toastIdRef.current += 1;
    const id = toastIdRef.current;
    setToasts((current) => [...current, { id, message, tone }]);
  }, []);

  const dismissToast = useCallback((id: number) => {
    setToasts((current) => current.filter((toast) => toast.id !== id));
  }, []);

  const handleScanNow = async () => {
    setIsScanning(true);
    setErrorMsg(null);
    try {
      const scanRes = await client.runManualScan(null);
      await loadAll(includeSimulatedHistory);
      pushToast(t.app.toastScanFinished);
      return scanRes;
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
      throw err;
    } finally {
      setIsScanning(false);
    }
  };

  const handleOpenStore = async (url: string) => {
    setErrorMsg(null);
    try {
      const verified = await client.openVerifiedUrl(url);
      if (
        client.runtimeMode === 'harness' &&
        import.meta.env.MODE !== 'test' &&
        typeof window !== 'undefined'
      ) {
        window.open(verified, '_blank', 'noopener,noreferrer');
      }
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : t.app.openExternalLinkFailed);
    }
  };

  const handleEnqueue = async (offerIds: string[]) => {
    if (offerIds.length === 0) return;
    setErrorMsg(null);
    try {
      await client.enqueueClaims(offerIds);
      await loadAll(includeSimulatedHistory);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const handleToggleQueuePause = async (paused: boolean) => {
    try {
      if (paused) {
        await client.pauseClaimQueue();
      } else {
        await client.resumeClaimQueue();
      }
      await loadAll(includeSimulatedHistory);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const handleAdvanceClaim = async (offerId: string) => {
    setErrorMsg(null);
    try {
      const step = await client.advanceAssistedClaim(offerId);
      if (step.opened_url && client.runtimeMode === 'harness') {
        await handleOpenStore(step.opened_url);
      }
      await loadAll(includeSimulatedHistory);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const handleVerifyClaim = async (offerId: string, confirmedByUser: boolean) => {
    setErrorMsg(null);
    try {
      await client.verifyAssistedClaim(offerId, confirmedByUser);
      await loadAll(includeSimulatedHistory);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const handleUpdateSettings = async (next: AppSettings) => {
    setErrorMsg(null);
    try {
      await client.updateSettings(next);
      await loadAll(includeSimulatedHistory);
      pushToast(t.app.toastSettingsSaved);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  if (client.runtimeMode === 'runtime-required') {
    return (
      <main className="page-main" id="main-content">
        <div className="surface-card">
          <div className="toolbar-group">
            <img src={logoMark} alt={t.app.name} width={32} height={32} className="sidebar-logo" />
            <h1>{t.app.runtimeRequiredTitle}</h1>
          </div>
          <p className="page-subtitle">{t.app.runtimeRequiredBody}</p>
        </div>
      </main>
    );
  }

  const runtimeLabel =
    client.runtimeMode === 'tauri' ? t.app.runtimeModeTauri : t.app.runtimeModeHarness;

  return (
    <div className="app-shell">
      <a href="#main-content" className="skip-link">
        {t.app.skipToContent}
      </a>

      <Sidebar
        activeView={activeView}
        onSelectView={setActiveView}
        collapsed={sidebarCollapsed}
        onToggleCollapse={() => { setSidebarCollapsed((c) => !c); }}
        mobileOpen={mobileMenuOpen}
        onCloseMobile={() => { setMobileMenuOpen(false); }}
        onOpenWizard={() => { setWizardOpen(true); }}
        queueCount={summary?.queue_count ?? 0}
        freeToKeepCount={summary?.statistics.free_to_keep_count ?? 0}
        t={t}
      />

      <div className="main-column">
        <header className="topbar">
          <div className="topbar-left">
            <button
              type="button"
              className="btn mobile-menu-button"
              aria-label={t.nav.openMenu}
              onClick={() => { setMobileMenuOpen(true); }}
            >
              <Icon name="menu" />
              <span>{t.nav.openMenu}</span>
            </button>
            <span className="badge">
              <Icon name="hardDrive" size={14} />
              <span>{runtimeLabel}</span>
            </span>
          </div>
          <div className="topbar-right">
            <button
              type="button"
              className="btn btn-primary"
              disabled={isScanning || loading}
              onClick={() => void handleScanNow()}
            >
              <Icon name="scan" />
              <span>{isScanning ? t.nav.scanning : t.nav.scanNow}</span>
            </button>
          </div>
        </header>

        <main className="page-main" id="main-content" tabIndex={-1}>
          {errorMsg ? (
            <div className="notice-banner notice-banner-danger" role="alert">
              <div className="notice-copy">
                <strong>{t.app.errorBannerTitle}</strong>
                <span>{errorMsg}</span>
              </div>
              <div className="toolbar-group">
                <button type="button" className="btn" onClick={() => void loadAll()}>
                  {t.app.retry}
                </button>
                <button type="button" className="btn" onClick={() => { setErrorMsg(null); }}>
                  {t.app.dismiss}
                </button>
              </div>
            </div>
          ) : null}

          {loading || !summary ? (
            <div className="surface-card" role="status" aria-live="polite">
              <p>{t.app.loading}</p>
            </div>
          ) : (
            <>
              {activeView === 'overview' ? (
                <OverviewView
                  summary={summary}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  isScanning={isScanning}
                  onScanNow={() => void handleScanNow()}
                  onNavigate={setActiveView}
                  t={t}
                />
              ) : null}

              {activeView === 'discover' ? (
                <DiscoverView
                  offers={offers}
                  queuedOfferIds={queuedOfferIds}
                  regionCode={summary.settings.region_code}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  onAddToQueue={(id) => void handleEnqueue([id])}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onScanNow={() => void handleScanNow()}
                  t={t}
                />
              ) : null}

              {activeView === 'free-to-keep' ? (
                <FreeToKeepView
                  offers={offers}
                  queuedOfferIds={queuedOfferIds}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  onAddToQueue={(id) => void handleEnqueue([id])}
                  onQueueAllEligible={(ids) => void handleEnqueue(ids)}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onScanNow={() => void handleScanNow()}
                  t={t}
                />
              ) : null}

              {activeView === 'dlcs' ? (
                <DlcsView
                  offers={offers}
                  queuedOfferIds={queuedOfferIds}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  onAddToQueue={(id) => void handleEnqueue([id])}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onScanNow={() => void handleScanNow()}
                  t={t}
                />
              ) : null}

              {activeView === 'free-to-play' ? (
                <FreeToPlayView
                  offers={offers}
                  queuedOfferIds={queuedOfferIds}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  onAddToQueue={(id) => void handleEnqueue([id])}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onScanNow={() => void handleScanNow()}
                  t={t}
                />
              ) : null}

              {activeView === 'claim-queue' ? (
                <ClaimQueueView
                  items={queue}
                  onTogglePause={(paused) => void handleToggleQueuePause(paused)}
                  onAdvanceClaim={(id) => void handleAdvanceClaim(id)}
                  onVerifyClaim={(id, ok) => void handleVerifyClaim(id, ok)}
                  onOpenDiscover={() => { setActiveView('discover'); }}
                  t={t}
                />
              ) : null}

              {activeView === 'library' ? (
                <LibraryView
                  entries={library}
                  capabilities={summary.capabilities}
                  locale={activeLanguage}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onOpenDiscover={() => { setActiveView('discover'); }}
                  t={t}
                />
              ) : null}

              {activeView === 'history' ? (
                <HistoryView
                  entries={history}
                  includeSimulated={includeSimulatedHistory}
                  onToggleIncludeSimulated={(flag) => { setIncludeSimulatedHistory(flag); }}
                  onExport={(format) => client.exportData(format)}
                  onScanNow={() => void handleScanNow()}
                  locale={activeLanguage}
                  t={t}
                />
              ) : null}

              {activeView === 'statistics' ? (
                <StatisticsView
                  statistics={summary.statistics}
                  providers={providers}
                  history={history}
                  locale={activeLanguage}
                  onScanNow={() => void handleScanNow()}
                  t={t}
                />
              ) : null}

              {activeView === 'providers' ? (
                <ProvidersView
                  providers={providers}
                  locale={activeLanguage}
                  onToggleProvider={(id, enabled) => {
                    void client.toggleProvider(id, enabled).then(() => loadAll());
                  }}
                  onTestProvider={(id) => client.testProvider(id)}
                  onSaveApiKey={async (id, key) => {
                    await client.saveProviderApiKey(id, key);
                    await loadAll();
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'settings' ? (
                <SettingsView
                  settings={summary.settings}
                  capabilities={summary.capabilities}
                  runtimeMode={client.runtimeMode}
                  lastScanAt={summary.last_scan_at}
                  nextScanAt={summary.next_scan_at}
                  schedulerError={summary.scheduler_error}
                  onUpdateSettings={handleUpdateSettings}
                  onStartSteamLogin={async () => {
                    await client.startSteamOpenIdLogin();
                    await loadAll();
                  }}
                  onSyncSteamLibrary={async () => {
                    await client.syncSteamLibrary();
                    await loadAll();
                  }}
                  onDisconnectSteam={async () => {
                    await client.disconnectSteam();
                    await loadAll();
                  }}
                  onPurgeAuthData={async () => {
                    await client.purgeAllAuthData();
                    await loadAll();
                  }}
                  onCreateBackup={() => client.createBackup()}
                  onRestoreBackup={async (path) => {
                    const res = await client.restoreBackup(path);
                    await loadAll();
                    return res;
                  }}
                  onCheckIntegrity={() => client.checkDbIntegrity()}
                  onCheckUpdates={() => client.checkForUpdates()}
                  onResetApplication={async () => {
                    await client.resetApplication();
                    await loadAll();
                    setWizardOpen(true);
                  }}
                  onOpenWizard={() => { setWizardOpen(true); }}
                  onNavigate={setActiveView}
                  t={t}
                />
              ) : null}
            </>
          )}
        </main>
      </div>

      {wizardOpen && summary ? (
        <OnboardingWizard
          settings={summary.settings}
          capabilities={summary.capabilities}
          providers={providers}
          onUpdateSettings={handleUpdateSettings}
          onStartSteamLogin={async () => {
            await client.startSteamOpenIdLogin();
            await loadAll();
          }}
          onTestProvider={async (id) => {
            await client.testProvider(id);
          }}
          onRunFirstScan={handleScanNow}
          onFinish={async () => {
            await client.completeOnboarding();
            setWizardOpen(false);
            await loadAll();
          }}
          onClose={() => { setWizardOpen(false); }}
          t={t}
        />
      ) : null}

      {paletteOpen && !wizardOpen ? (
        <CommandPalette
          onSelectView={setActiveView}
          onClose={() => { setPaletteOpen(false); }}
          t={t}
        />
      ) : null}

      <ToastStack
        toasts={toasts}
        onDismiss={dismissToast}
        dismissLabel={t.app.dismiss}
      />
    </div>
  );
}
