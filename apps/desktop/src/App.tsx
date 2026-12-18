import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import logoMark from './assets/logo-mark.png';
import { CommandPalette } from './components/CommandPalette';
import { Icon } from './components/Icon';
import { OnboardingWizard } from './components/OnboardingWizard';
import { Sidebar } from './components/Sidebar';
import { LoadingSkeleton } from './components/Skeleton';
import { ToastStack, type ToastItem, type ToastTone } from './components/ToastStack';
import { getCatalog } from './i18n';
import { createAuroraDemoSnapshot } from './lib/auroraHarness';
import {
  applyStudioPreferencesToDocument,
  loadAuroraPreferences,
  saveAuroraPreferencesLocal,
} from './lib/auroraPreferences';
import { createVaultClient, type VaultClient } from './lib/ipc';
import { isCommandPaletteShortcut } from './lib/keyboard';
import type {
  AuroraSnapshot,
  AuroraUiPreferences,
  AuroraView,
  GameCollection,
  GameWallEntry,
  HardwareProfile,
  SavedFilter,
} from './types/aurora';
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
import { ActivityView } from './views/ActivityView';
import { BacklogStudioView } from './views/BacklogStudioView';
import { BundlesView } from './views/BundlesView';
import { ClaimQueueView } from './views/ClaimQueueView';
import { ClaimSentinelView } from './views/ClaimSentinelView';
import { CollectionAtlasView } from './views/CollectionAtlasView';
import { CollectionsView } from './views/CollectionsView';
import { DealsView } from './views/DealsView';
import { DiscoverView } from './views/DiscoverView';
import { DlcGuardianView } from './views/DlcGuardianView';
import { DlcsView } from './views/DlcsView';
import { DuplicatesView } from './views/DuplicatesView';
import { FreeToKeepView } from './views/FreeToKeepView';
import { FreeToPlayView } from './views/FreeToPlayView';
import { GameCinemaView } from './views/GameCinemaView';
import { GameJournalView } from './views/GameJournalView';
import { GameWallView } from './views/GameWallView';
import { HardwareLabView } from './views/HardwareLabView';
import { HistoryView } from './views/HistoryView';
import { LibraryView } from './views/LibraryView';
import { NotificationsView } from './views/NotificationsView';
import { OverviewView } from './views/OverviewView';
import { PlayNextView } from './views/PlayNextView';
import { ProvidersView } from './views/ProvidersView';
import { SettingsView } from './views/SettingsView';
import { StatisticsView } from './views/StatisticsView';
import { StoreDoctorView } from './views/StoreDoctorView';
import { VaultDoctorView } from './views/VaultDoctorView';
import { VaultPassportView } from './views/VaultPassportView';
import { VaultRadarView } from './views/VaultRadarView';
import { WishlistView } from './views/WishlistView';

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

const VALID_AURORA_VIEWS: ReadonlySet<string> = new Set<AuroraView>([
  'overview',
  'vault-radar',
  'game-wall',
  'game-cinema',
  'deals',
  'bundles',
  'wishlist',
  'duplicates',
  'dlc-guardian',
  'hardware-lab',
  'play-next',
  'collection-atlas',
  'vault-doctor',
  'backlog-studio',
  'game-journal',
  'collections',
  'vault-passport',
  'claim-sentinel',
  'activity',
  'notifications',
  'store-doctor',
  'settings',
]);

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

function readInitialView(defaultStartView: AuroraView): AppView {
  if (typeof window === 'undefined') return defaultStartView;
  const params = new URLSearchParams(window.location.search);
  const requested = params.get('view');
  if (requested && VALID_AURORA_VIEWS.has(requested)) {
    return requested as AuroraView;
  }
  return defaultStartView;
}

export function App({ client: providedClient }: AppProps) {
  const client = useMemo(() => providedClient ?? createVaultClient(), [providedClient]);

  const [auroraPrefs, setAuroraPrefs] = useState<AuroraUiPreferences>(() => loadAuroraPreferences());
  const [activeView, setActiveView] = useState<AppView>(() =>
    readInitialView(auroraPrefs.defaultStartView),
  );
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [cinemaGameId, setCinemaGameId] = useState<string | null>(null);
  const [wallCollectionId, setWallCollectionId] = useState<string>('all');

  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [offers, setOffers] = useState<Offer[]>([]);
  const [queue, setQueue] = useState<ClaimQueueItem[]>([]);
  const [library, setLibrary] = useState<LibraryEntry[]>([]);
  const [history, setHistory] = useState<ClaimHistoryEntry[]>([]);
  const [providers, setProviders] = useState<ProviderStat[]>([]);
  const [aurora, setAurora] = useState<AuroraSnapshot>(() => createAuroraDemoSnapshot({ empty: true }));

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

  const updateAuroraPrefs = useCallback(
    (next: AuroraUiPreferences) => {
      setAuroraPrefs(next);
      saveAuroraPreferencesLocal(next);
      applyStudioPreferencesToDocument(next);
      if (client.runtimeMode !== 'runtime-required') {
        void client.saveAuroraPreferences(next).catch(() => {
          // Local persistence already succeeded; backend sync is optional until wired.
        });
      }
    },
    [client],
  );

  useEffect(() => {
    applyStudioPreferencesToDocument(auroraPrefs);
  }, [auroraPrefs]);

  useEffect(() => {
    const applyTheme = () => {
      document.documentElement.dataset['theme'] = resolveDocumentTheme(activeThemePref);
    };
    applyTheme();
    if (activeThemePref !== 'system' || typeof window.matchMedia !== 'function') {
      return;
    }
    const mq = window.matchMedia('(prefers-color-scheme: light)');
    const onChange = () => {
      applyTheme();
    };
    mq.addEventListener('change', onChange);
    return () => {
      mq.removeEventListener('change', onChange);
    };
  }, [activeThemePref]);

  useEffect(() => {
    document.documentElement.lang = activeLanguage === 'de' ? 'de' : 'en';
  }, [activeLanguage]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      setNowMs(Date.now());
    }, 60_000);
    return () => {
      window.clearInterval(timer);
    };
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
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, []);

  const navigateTo = useCallback(
    (view: AppView) => {
      setActiveView(view);
      if (VALID_AURORA_VIEWS.has(view)) {
        const auroraView = view as AuroraView;
        setAuroraPrefs((curr) => {
          const nextRecent = [auroraView, ...curr.recentViews.filter((v) => v !== auroraView)].slice(
            0,
            6,
          );
          const next = { ...curr, recentViews: nextRecent };
          saveAuroraPreferencesLocal(next);
          return next;
        });
      }
    },
    [],
  );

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

        try {
          const snapshot = await client.getAuroraSnapshot();
          setAurora(snapshot);
        } catch {
          // Graceful fallback if Tauri backend hasn't registered get_aurora_snapshot yet.
          setAurora(createAuroraDemoSnapshot({ empty: true }));
        }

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
  const unreadNotifications = useMemo(
    () => aurora.notifications.filter((n) => !n.isRead && !n.isArchived).length,
    [aurora.notifications],
  );
  const activeDuplicates = useMemo(
    () => aurora.duplicates.filter((d) => !d.dismissed).length,
    [aurora.duplicates],
  );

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

  const handleOpenCinema = (gameId: string) => {
    setCinemaGameId(gameId);
    navigateTo('game-cinema');
  };

  const handleUpdateGame = (entry: GameWallEntry) => {
    setAurora((curr) => ({
      ...curr,
      games: curr.games.map((g) => (g.id === entry.id ? entry : g)),
    }));
  };

  const handleBatchUpdateGames = (ids: string[], patch: Partial<GameWallEntry>) => {
    const idSet = new Set(ids);
    setAurora((curr) => ({
      ...curr,
      games: curr.games.map((g) => (idSet.has(g.id) ? { ...g, ...patch } : g)),
    }));
  };

  const handleToggleFavoriteView = (view: AuroraView) => {
    const exists = auroraPrefs.favoriteViews.includes(view);
    const nextFavs = exists
      ? auroraPrefs.favoriteViews.filter((v) => v !== view)
      : [...auroraPrefs.favoriteViews, view];
    updateAuroraPrefs({ ...auroraPrefs, favoriteViews: nextFavs });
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
        onSelectView={navigateTo}
        collapsed={sidebarCollapsed}
        onToggleCollapse={() => {
          setSidebarCollapsed((c) => !c);
        }}
        mobileOpen={mobileMenuOpen}
        onCloseMobile={() => {
          setMobileMenuOpen(false);
        }}
        onOpenWizard={() => {
          setWizardOpen(true);
        }}
        queueCount={summary?.queue_count ?? 0}
        freeToKeepCount={summary?.statistics.free_to_keep_count ?? 0}
        unreadNotifications={unreadNotifications}
        duplicatesCount={activeDuplicates}
        favoriteViews={auroraPrefs.favoriteViews}
        recentViews={auroraPrefs.recentViews}
        onToggleFavoriteView={handleToggleFavoriteView}
        t={t}
      />

      <div className="main-column">
        <header className="topbar">
          <div className="topbar-left">
            <button
              type="button"
              className="btn mobile-menu-button"
              aria-label={t.nav.openMenu}
              onClick={() => {
                setMobileMenuOpen(true);
              }}
            >
              <Icon name="menu" />
              <span>{t.nav.openMenu}</span>
            </button>
            <span className="badge">
              <Icon name="hardDrive" size={14} />
              <span>{runtimeLabel}</span>
            </span>
            {aurora.isDemoFixture ? (
              <span className="badge badge-warning" title={aurora.demoFixtureNotice ?? ''}>
                <Icon name="info" size={14} />
                <span>{t.aurora.demoDatasetBadge}</span>
              </span>
            ) : null}
          </div>
          <div className="topbar-right">
            <button
              type="button"
              className="btn"
              onClick={() => {
                setPaletteOpen(true);
              }}
            >
              <Icon name="search" />
              <span>{t.aurora.nav.openCommandPalette}</span>
            </button>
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
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    setErrorMsg(null);
                  }}
                >
                  {t.app.dismiss}
                </button>
              </div>
            </div>
          ) : null}

          {loading || !summary ? (
            <LoadingSkeleton label={t.app.loading} />
          ) : (
            <>
              {activeView === 'overview' ? (
                <OverviewView
                  summary={summary}
                  offers={offers}
                  aurora={aurora}
                  auroraPrefs={auroraPrefs}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  isScanning={isScanning}
                  onScanNow={() => void handleScanNow()}
                  onNavigate={navigateTo}
                  onOpenCinema={handleOpenCinema}
                  onUpdateAuroraPrefs={updateAuroraPrefs}
                  t={t}
                />
              ) : null}

              {activeView === 'vault-radar' ? (
                <VaultRadarView
                  offers={offers}
                  deals={aurora.deals}
                  bundles={aurora.bundles}
                  reminders={aurora.reminders}
                  queuedOfferIds={queuedOfferIds}
                  locale={activeLanguage}
                  nowMs={nowMs}
                  onAddToQueue={(id) => void handleEnqueue([id])}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onScanNow={() => void handleScanNow()}
                  onToggleReminder={(offerId, title) => {
                    setAurora((curr) => {
                      const existing = curr.reminders.find((r) => r.offerId === offerId);
                      const next = existing
                        ? curr.reminders.map((r) =>
                            r.offerId === offerId ? { ...r, enabled: !r.enabled } : r,
                          )
                        : [...curr.reminders, { offerId, title, remindBeforeHours: 6, enabled: true }];
                      return { ...curr, reminders: next };
                    });
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'game-wall' ? (
                <GameWallView
                  games={aurora.games}
                  collections={aurora.collections}
                  savedFilters={aurora.savedFilters}
                  initialCollectionId={wallCollectionId}
                  onUpdateGame={handleUpdateGame}
                  onBatchUpdateGames={handleBatchUpdateGames}
                  onSaveFilter={(filter: SavedFilter) => {
                    setAurora((curr) => ({
                      ...curr,
                      savedFilters: [filter, ...curr.savedFilters],
                    }));
                  }}
                  onOpenCinema={handleOpenCinema}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  t={t}
                />
              ) : null}

              {activeView === 'game-cinema' ? (
                <GameCinemaView
                  games={aurora.games}
                  offers={offers}
                  selectedGameId={cinemaGameId}
                  mediaCache={aurora.mediaCache}
                  locale={activeLanguage}
                  onSelectGame={setCinemaGameId}
                  onClearMediaCache={async () => {
                    const stats = await client.clearMediaCache();
                    setAurora((curr) => ({ ...curr, mediaCache: stats }));
                  }}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  t={t}
                />
              ) : null}

              {activeView === 'deals' ? (
                <DealsView
                  deals={aurora.deals}
                  preferences={aurora.dealPreferences}
                  valueTracker={aurora.valueTracker}
                  locale={activeLanguage}
                  onUpdatePreferences={(nextPrefs) => {
                    setAurora((curr) => ({ ...curr, dealPreferences: nextPrefs }));
                  }}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  t={t}
                />
              ) : null}

              {activeView === 'bundles' ? (
                <BundlesView
                  bundles={aurora.bundles}
                  locale={activeLanguage}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  t={t}
                />
              ) : null}

              {activeView === 'wishlist' ? (
                <WishlistView
                  deals={aurora.deals}
                  locale={activeLanguage}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  t={t}
                />
              ) : null}

              {activeView === 'duplicates' ? (
                <DuplicatesView
                  findings={aurora.duplicates}
                  onToggleDismiss={(id) => {
                    setAurora((curr) => ({
                      ...curr,
                      duplicates: curr.duplicates.map((f) =>
                        f.id === id ? { ...f, dismissed: !f.dismissed } : f,
                      ),
                    }));
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'dlc-guardian' ? (
                <DlcGuardianView items={aurora.dlcGuardian} locale={activeLanguage} t={t} />
              ) : null}

              {activeView === 'hardware-lab' ? (
                <HardwareLabView
                  profiles={aurora.hardwareProfiles}
                  activeProfileId={aurora.activeHardwareProfileId}
                  games={aurora.games}
                  onSelectProfile={(id) => {
                    setAurora((curr) => ({ ...curr, activeHardwareProfileId: id }));
                  }}
                  onAddProfile={(profile: HardwareProfile) => {
                    setAurora((curr) => ({
                      ...curr,
                      hardwareProfiles: [...curr.hardwareProfiles, profile],
                    }));
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'play-next' ? (
                <PlayNextView games={aurora.games} onOpenCinema={handleOpenCinema} t={t} />
              ) : null}

              {activeView === 'collection-atlas' ? (
                <CollectionAtlasView games={aurora.games} onOpenCinema={handleOpenCinema} t={t} />
              ) : null}

              {activeView === 'vault-doctor' ? (
                <VaultDoctorView
                  checks={aurora.vaultDoctorChecks}
                  onApplyFix={async (checkId, undo = false) => {
                    const updated = await client.applyVaultDoctorFix(checkId, undo);
                    setAurora((curr) => ({ ...curr, vaultDoctorChecks: updated }));
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'backlog-studio' ? (
                <BacklogStudioView
                  games={aurora.games}
                  onUpdateGame={handleUpdateGame}
                  t={t}
                />
              ) : null}

              {activeView === 'game-journal' ? (
                <GameJournalView
                  entries={aurora.journalEntries}
                  games={aurora.games}
                  onSaveEntry={async (entry) => {
                    const updated = await client.saveJournalEntry(entry);
                    setAurora((curr) => ({ ...curr, journalEntries: updated }));
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'collections' ? (
                <CollectionsView
                  collections={aurora.collections}
                  games={aurora.games}
                  onCreateCollection={(col: GameCollection) => {
                    setAurora((curr) => ({
                      ...curr,
                      collections: [col, ...curr.collections],
                    }));
                  }}
                  onOpenCollectionInWall={(collectionId) => {
                    setWallCollectionId(collectionId);
                    navigateTo('game-wall');
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'vault-passport' ? (
                <VaultPassportView
                  profiles={aurora.profiles}
                  activeProfileId={aurora.activeProfileId}
                  accounts={aurora.accounts}
                  locale={activeLanguage}
                  onSwitchProfile={async (profileId) => {
                    const nextId = await client.switchVaultProfile(profileId);
                    setAurora((curr) => ({ ...curr, activeProfileId: nextId }));
                  }}
                  onUpsertAccount={async (account) => {
                    const updated = await client.upsertStoreAccount(account);
                    setAurora((curr) => ({ ...curr, accounts: updated }));
                  }}
                  onRemoveAccount={async (accountId) => {
                    const updated = await client.removeStoreAccount(accountId);
                    setAurora((curr) => ({ ...curr, accounts: updated }));
                  }}
                  onImportJson={async (store, rawJson) => {
                    const res = await client.importManualLibraryJson(store, rawJson);
                    setAurora((curr) => ({
                      ...curr,
                      games: [...res.entries, ...curr.games],
                    }));
                    return { imported: res.imported };
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'claim-sentinel' ? (
                <ClaimSentinelView
                  checks={aurora.sentinelChecks}
                  evidence={aurora.claimEvidence}
                  queueItems={queue}
                  locale={activeLanguage}
                  onRunDryRun={async (offerId) => {
                    const rec = await client.runClaimSentinelDryRun(offerId);
                    setAurora((curr) => ({
                      ...curr,
                      claimEvidence: [rec, ...curr.claimEvidence],
                    }));
                  }}
                  onTogglePause={(paused) => void handleToggleQueuePause(paused)}
                  onAdvanceClaim={(id) => void handleAdvanceClaim(id)}
                  onVerifyClaim={(id, ok) => void handleVerifyClaim(id, ok)}
                  onOpenRadar={() => {
                    navigateTo('vault-radar');
                  }}
                  t={t}
                />
              ) : null}

              {activeView === 'activity' ? (
                <ActivityView
                  history={history}
                  statistics={summary.statistics}
                  providers={providers}
                  includeSimulated={includeSimulatedHistory}
                  onToggleIncludeSimulated={(flag) => {
                    setIncludeSimulatedHistory(flag);
                  }}
                  onExport={(format) => client.exportData(format)}
                  onScanNow={() => void handleScanNow()}
                  locale={activeLanguage}
                  t={t}
                />
              ) : null}

              {activeView === 'notifications' ? (
                <NotificationsView
                  items={aurora.notifications}
                  settings={summary.settings}
                  locale={activeLanguage}
                  onUpdateNotification={async (id, patch) => {
                    const updated = await client.updateNotificationState(id, patch);
                    setAurora((curr) => ({ ...curr, notifications: updated }));
                  }}
                  onUpdateSettings={handleUpdateSettings}
                  t={t}
                />
              ) : null}

              {activeView === 'store-doctor' ? (
                <StoreDoctorView
                  doctorProviders={aurora.storeDoctorProviders}
                  legacyProviders={providers}
                  locale={activeLanguage}
                  onRecheckProvider={async (providerId) => {
                    const updated = await client.recheckStoreProvider(providerId);
                    setAurora((curr) => ({
                      ...curr,
                      storeDoctorProviders: curr.storeDoctorProviders.map((p) =>
                        p.id === updated.id ? updated : p,
                      ),
                    }));
                  }}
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

              {/* Legacy view routes preserved for deep-link compatibility */}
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
                  onOpenDiscover={() => {
                    navigateTo('vault-radar');
                  }}
                  t={t}
                />
              ) : null}
              {activeView === 'library' ? (
                <LibraryView
                  entries={library}
                  capabilities={summary.capabilities}
                  locale={activeLanguage}
                  onOpenStore={(url) => void handleOpenStore(url)}
                  onOpenDiscover={() => {
                    navigateTo('vault-radar');
                  }}
                  t={t}
                />
              ) : null}
              {activeView === 'history' ? (
                <HistoryView
                  entries={history}
                  includeSimulated={includeSimulatedHistory}
                  onToggleIncludeSimulated={(flag) => {
                    setIncludeSimulatedHistory(flag);
                  }}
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
                  auroraPrefs={auroraPrefs}
                  capabilities={summary.capabilities}
                  runtimeMode={client.runtimeMode}
                  lastScanAt={summary.last_scan_at}
                  nextScanAt={summary.next_scan_at}
                  schedulerError={summary.scheduler_error}
                  onUpdateSettings={handleUpdateSettings}
                  onUpdateAuroraPrefs={updateAuroraPrefs}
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
                  onOpenWizard={() => {
                    setWizardOpen(true);
                  }}
                  onNavigate={navigateTo}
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
          auroraPrefs={auroraPrefs}
          hardwareProfiles={aurora.hardwareProfiles}
          onUpdateSettings={handleUpdateSettings}
          onUpdateAuroraPrefs={updateAuroraPrefs}
          onStartSteamLogin={async () => {
            await client.startSteamOpenIdLogin();
            await loadAll();
          }}
          onTestProvider={async (id) => {
            await client.testProvider(id);
          }}
          onRunFirstScan={handleScanNow}
          onFinish={async (offline = false) => {
            if (offline) {
              updateAuroraPrefs({ ...auroraPrefs, offlineMode: true });
            }
            await client.completeOnboarding();
            setWizardOpen(false);
            await loadAll();
          }}
          onClose={() => {
            setWizardOpen(false);
          }}
          t={t}
        />
      ) : null}

      {paletteOpen && !wizardOpen ? (
        <CommandPalette
          onSelectView={navigateTo}
          onSelectGameForCinema={handleOpenCinema}
          games={aurora.games}
          onClose={() => {
            setPaletteOpen(false);
          }}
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
