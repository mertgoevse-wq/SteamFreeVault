import { useState } from 'react';
import menuHeaderBg from '../assets/menu-header-bg.webp';
import { Icon } from '../components/Icon';
import { OfferStatusBadge, ProviderHealthBadge } from '../components/StatusBadge';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { computePlayNextRecommendations } from '../lib/auroraHarness';
import { formatCountdown, formatDateTime, formatMoneyCents } from '../lib/format';
import type {
  AuroraSnapshot,
  AuroraUiPreferences,
  AuroraView,
  HomeSectionId,
} from '../types/aurora';
import type { AppView, DashboardSummary, Offer } from '../types/vault';

interface OverviewViewProps {
  summary: DashboardSummary;
  offers: Offer[];
  aurora: AuroraSnapshot;
  auroraPrefs: AuroraUiPreferences;
  locale: string;
  nowMs: number;
  isScanning: boolean;
  onScanNow: () => void;
  onNavigate: (view: AppView) => void;
  onOpenCinema: (gameId: string) => void;
  onUpdateAuroraPrefs: (next: AuroraUiPreferences) => void;
  t: TranslationCatalog;
}

const START_VIEW_OPTIONS: ReadonlyArray<{ value: AuroraView; labelKey: keyof TranslationCatalog['aurora']['nav'] }> = [
  { value: 'overview', labelKey: 'overview' },
  { value: 'vault-radar', labelKey: 'vaultRadar' },
  { value: 'game-wall', labelKey: 'gameWall' },
  { value: 'deals', labelKey: 'deals' },
  { value: 'play-next', labelKey: 'playNext' },
];

export function OverviewView({
  summary,
  offers,
  aurora,
  auroraPrefs,
  locale,
  nowMs,
  isScanning,
  onScanNow,
  onNavigate,
  onOpenCinema,
  onUpdateAuroraPrefs,
  t,
}: OverviewViewProps) {
  const [customizeOpen, setCustomizeOpen] = useState(false);
  const { statistics, capabilities, providers, expiring_soon, recent_history } = summary;
  const securedTotal = statistics.claimed_games + statistics.claimed_dlcs;
  const freeOffers = offers.filter(
    (offer) =>
      (offer.category === 'FREE_TO_KEEP' || offer.category === 'FREE_DLC') &&
      offer.status !== 'EXPIRED',
  );
  const recentGames = [...aurora.games]
    .sort((a, b) => b.addedAt.localeCompare(a.addedAt))
    .slice(0, 4);
  const playNextPick = computePlayNextRecommendations(aurora.games, '30m', 'strategy')[0] ?? null;

  const sectionLabels: Record<HomeSectionId, string> = {
    hero: t.aurora.home.sectionHero,
    free_offers: t.aurora.home.sectionFreeOffers,
    expiring_soon: t.aurora.home.sectionExpiringSoon,
    recently_added: t.aurora.home.sectionRecentlyAdded,
    play_next: t.aurora.home.sectionPlayNext,
    sync_health: t.aurora.home.sectionSyncHealth,
    library_summary: t.aurora.home.sectionLibrarySummary,
  };

  const toggleSectionVisibility = (id: HomeSectionId) => {
    onUpdateAuroraPrefs({
      ...auroraPrefs,
      homeSections: auroraPrefs.homeSections.map((sec) =>
        sec.id === id ? { ...sec, visible: !sec.visible } : sec,
      ),
    });
  };

  const moveSection = (index: number, delta: -1 | 1) => {
    const target = index + delta;
    if (target < 0 || target >= auroraPrefs.homeSections.length) return;
    const next = [...auroraPrefs.homeSections];
    const current = next[index];
    const swapped = next[target];
    if (!current || !swapped) return;
    next[index] = swapped;
    next[target] = current;
    onUpdateAuroraPrefs({ ...auroraPrefs, homeSections: next });
  };

  const renderSection = (id: HomeSectionId) => {
    switch (id) {
      case 'hero':
        return (
          <section key={id} className="masthead-card">
            <img
              src={menuHeaderBg}
              alt=""
              aria-hidden="true"
              width={1200}
              height={320}
              fetchPriority="high"
              className="masthead-bg"
            />
            <div className="masthead-scrim">
              <div className="page-header-copy">
                <h1>{t.overview.heading}</h1>
                <p className="page-subtitle">{t.overview.subtitle}</p>
              </div>
              <div className="page-actions">
                <button
                  type="button"
                  className="btn btn-primary"
                  disabled={isScanning}
                  onClick={onScanNow}
                >
                  <Icon name="scan" />
                  <span>{isScanning ? t.nav.scanning : t.nav.scanNow}</span>
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    onNavigate('vault-radar');
                  }}
                >
                  <Icon name="radar" />
                  <span>{t.aurora.nav.vaultRadar}</span>
                </button>
                <button
                  type="button"
                  className="btn"
                  aria-expanded={customizeOpen}
                  onClick={() => {
                    setCustomizeOpen((open) => !open);
                  }}
                >
                  <Icon name="filter" />
                  <span>{t.aurora.home.customizeButton}</span>
                </button>
              </div>
            </div>
          </section>
        );

      case 'library_summary':
        return (
          <div key={id} className="list-stack">
            <section className="surface-card" aria-label={t.overview.capabilityTitle}>
              <div className="toolbar">
                <h2>{t.overview.capabilityTitle}</h2>
                <span className="badge">
                  <Icon name="lock" size={14} />
                  <span>{capabilities.storage_backend}</span>
                </span>
              </div>
              <div className="tier-grid">
                <div className="tier-item">
                  <span className="tier-title">{t.overview.capabilityTierIdentity}</span>
                  <span className="tier-status">
                    {capabilities.identity_verified
                      ? formatMessage(t.overview.capabilityVerifiedAs, {
                          name: capabilities.persona_name ?? capabilities.steam_id64 ?? 'Steam',
                        })
                      : t.overview.capabilityNotSignedIn}
                  </span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.overview.capabilityTierLibrary}</span>
                  <span className="tier-status">
                    {capabilities.library_sync_available
                      ? formatMessage(t.overview.capabilityLibraryAvailable, {
                          count: capabilities.library_owned_count ?? 0,
                        })
                      : t.overview.capabilityLibraryMissing}
                  </span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.overview.capabilityTierStore}</span>
                  <span className="tier-status">{t.overview.capabilityStoreExternal}</span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.overview.capabilityTierAutoClaim}</span>
                  <span className="tier-status">{t.overview.capabilityAutoUnavailable}</span>
                </div>
              </div>
            </section>

            <section className="kpi-grid" aria-label="Vault metrics">
              <div className="kpi-card">
                <span className="kpi-label">{t.overview.kpiActiveOffers}</span>
                <span className="kpi-value">{statistics.total_active_offers}</span>
              </div>
              <div className="kpi-card">
                <span className="kpi-label">{t.overview.kpiFreeToKeep}</span>
                <span className="kpi-value">{statistics.free_to_keep_count}</span>
              </div>
              <div className="kpi-card">
                <span className="kpi-label">{t.overview.kpiSecured}</span>
                <span className="kpi-value">{securedTotal}</span>
                <span className="kpi-meta mono-num">
                  {aurora.games.length} indexed across {aurora.accounts.length} store accounts
                </span>
              </div>
              <div className="kpi-card">
                <span className="kpi-label">{t.overview.kpiSavings}</span>
                <span className="kpi-value">
                  {formatMoneyCents(
                    statistics.verified_savings_cents,
                    statistics.savings_currency,
                    locale,
                  )}
                </span>
              </div>
            </section>
          </div>
        );

      case 'free_offers':
        return (
          <section key={id} className="surface-card">
            <div className="toolbar">
              <h2>{t.aurora.home.sectionFreeOffers}</h2>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onNavigate('vault-radar');
                }}
              >
                <Icon name="radar" />
                <span>{t.overview.openDiscover}</span>
              </button>
            </div>
            {freeOffers.length === 0 ? (
              <p className="page-subtitle">{t.freeToKeep.emptyTitle}</p>
            ) : (
              <div className="tier-grid">
                {freeOffers.slice(0, 4).map((offer) => (
                  <div key={offer.id} className="tier-item">
                    <div className="badge-row">
                      <span className="badge badge-accent">{t.categories[offer.category]}</span>
                      <span className="mono-num kpi-meta">0.00 {offer.currency ?? 'EUR'}</span>
                    </div>
                    <strong>{offer.title}</strong>
                    <span className="kpi-meta">{offer.source_provider}</span>
                  </div>
                ))}
              </div>
            )}
          </section>
        );

      case 'expiring_soon':
        return (
          <div key={id} className="two-col-grid">
            <section className="surface-card">
              <h2>{t.overview.expiringTitle}</h2>
              {expiring_soon.length === 0 ? (
                <p className="page-subtitle">{t.overview.expiringEmpty}</p>
              ) : (
                <div className="list-stack">
                  {expiring_soon.map((offer) => (
                    <div key={offer.id} className="list-row">
                      <div className="row-main">
                        <strong>{offer.title}</strong>
                        <span className="kpi-meta">{t.categories[offer.category]}</span>
                      </div>
                      <span className="badge badge-warning mono-num">
                        <Icon name="clock" size={14} />
                        <span>
                          {formatCountdown(
                            offer.expires_at,
                            nowMs,
                            t.discover.expiredLabel,
                            t.discover.noExpiration,
                            t.discover.expiresIn,
                          )}
                        </span>
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </section>

            <section className="surface-card">
              <h2>{t.overview.recentTitle}</h2>
              {recent_history.length === 0 ? (
                <p className="page-subtitle">{t.overview.recentEmpty}</p>
              ) : (
                <div className="list-stack">
                  {recent_history.slice(0, 4).map((entry) => (
                    <div key={entry.id} className="list-row">
                      <div className="row-main">
                        <strong>{entry.title}</strong>
                        <span className="kpi-meta">
                          {formatDateTime(entry.recorded_at, locale, '')}
                        </span>
                      </div>
                      <OfferStatusBadge status={entry.status} t={t} />
                    </div>
                  ))}
                </div>
              )}
            </section>
          </div>
        );

      case 'recently_added':
        return (
          <section key={id} className="surface-card">
            <div className="toolbar">
              <h2>{t.aurora.home.sectionRecentlyAdded}</h2>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onNavigate('game-wall');
                }}
              >
                <Icon name="library" />
                <span>{t.aurora.nav.gameWall}</span>
              </button>
            </div>
            {recentGames.length === 0 ? (
              <p className="page-subtitle">{t.library.emptyTitle}</p>
            ) : (
              <div className="tier-grid">
                {recentGames.map((game) => (
                  <div key={game.id} className="tier-item">
                    <div className="badge-row">
                      <span className="badge">{game.store.toUpperCase()}</span>
                      <span className="badge">{game.licenseType.replace('_', ' ')}</span>
                    </div>
                    <strong>{game.title}</strong>
                    <button
                      type="button"
                      className="btn btn-ghost"
                      onClick={() => {
                        onOpenCinema(game.id);
                      }}
                    >
                      <Icon name="film" size={14} />
                      <span>{t.aurora.wall.openCinema}</span>
                    </button>
                  </div>
                ))}
              </div>
            )}
          </section>
        );

      case 'play_next':
        if (!auroraPrefs.showRecommendations) return null;
        return (
          <section key={id} className="surface-card">
            <div className="toolbar">
              <h2>{t.aurora.home.sectionPlayNext}</h2>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onNavigate('play-next');
                }}
              >
                <Icon name="shuffle" />
                <span>{t.aurora.nav.playNext}</span>
              </button>
            </div>
            {playNextPick ? (
              <div className="list-row">
                <div className="row-main">
                  <strong>{playNextPick.title}</strong>
                  <span className="kpi-meta">{playNextPick.reasons.join(' | ')}</span>
                </div>
                <div className="toolbar-group">
                  <span className="badge badge-accent mono-num">
                    ~{playNextPick.estimatedMinutes} min
                  </span>
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => {
                      onOpenCinema(playNextPick.gameId);
                    }}
                  >
                    <Icon name="film" />
                    <span>{t.aurora.wall.openCinema}</span>
                  </button>
                </div>
              </div>
            ) : (
              <p className="page-subtitle">{t.aurora.states.emptyBody}</p>
            )}
          </section>
        );

      case 'sync_health':
        return (
          <section key={id} className="surface-card">
            <div className="toolbar">
              <h2>{t.overview.providerStripTitle}</h2>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onNavigate('store-doctor');
                }}
              >
                <Icon name="server" />
                <span>{t.aurora.nav.storeDoctor}</span>
              </button>
            </div>
            <div className="tier-grid">
              {providers.map((provider) => (
                <div key={provider.provider_id} className="tier-item">
                  <span className="tier-title">{provider.display_name}</span>
                  <div className="toolbar">
                    <ProviderHealthBadge health={provider.health} t={t} />
                    <span className="kpi-meta mono-num">
                      {provider.configured
                        ? `${t.providers.offersFoundLabel}: ${provider.offers_found}`
                        : provider.requires_api_key
                          ? t.providers.configureKeyAction
                          : t.providers.disabledLabel}
                    </span>
                  </div>
                </div>
              ))}
            </div>
          </section>
        );
    }
  };

  const boundaryState = auroraPrefs.offlineMode ? 'offline' : 'ready';

  return (
    <ViewStateBoundary
      state={boundaryState}
      t={t}
      onRetry={() => {
        onUpdateAuroraPrefs({ ...auroraPrefs, offlineMode: false });
      }}
    >
      {customizeOpen ? (
        <section className="surface-card" aria-label={t.aurora.home.customizeTitle}>
          <div className="toolbar">
            <h2>{t.aurora.home.customizeTitle}</h2>
            <button
              type="button"
              className="btn"
              onClick={() => {
                setCustomizeOpen(false);
              }}
            >
              {t.app.close}
            </button>
          </div>
          <div className="two-col-grid">
            <div className="list-stack">
              {auroraPrefs.homeSections.map((sec, index) => (
                <div key={sec.id} className="list-row">
                  <label className="checkbox-label">
                    <input
                      type="checkbox"
                      checked={sec.visible}
                      onChange={() => {
                        toggleSectionVisibility(sec.id);
                      }}
                    />
                    <span>{sectionLabels[sec.id]}</span>
                  </label>
                  <div className="toolbar-group">
                    <button
                      type="button"
                      className="btn btn-ghost"
                      disabled={index === 0}
                      onClick={() => {
                        moveSection(index, -1);
                      }}
                    >
                      {t.aurora.home.moveUp}
                    </button>
                    <button
                      type="button"
                      className="btn btn-ghost"
                      disabled={index === auroraPrefs.homeSections.length - 1}
                      onClick={() => {
                        moveSection(index, 1);
                      }}
                    >
                      {t.aurora.home.moveDown}
                    </button>
                  </div>
                </div>
              ))}
            </div>
            <div className="list-stack">
              <label className="checkbox-label">
                <input
                  type="checkbox"
                  checked={auroraPrefs.showRecommendations}
                  onChange={(e) => {
                    onUpdateAuroraPrefs({
                      ...auroraPrefs,
                      showRecommendations: e.target.checked,
                    });
                  }}
                />
                <span>{t.aurora.home.showRecommendations}</span>
              </label>
              <label className="checkbox-label">
                <input
                  type="checkbox"
                  checked={auroraPrefs.compactMode}
                  onChange={(e) => {
                    onUpdateAuroraPrefs({
                      ...auroraPrefs,
                      compactMode: e.target.checked,
                    });
                  }}
                />
                <span>{t.aurora.home.compactMode}</span>
              </label>
              <div className="settings-row">
                <label htmlFor="home-default-start">{t.aurora.home.defaultStartPage}</label>
                <select
                  id="home-default-start"
                  className="select"
                  value={auroraPrefs.defaultStartView}
                  onChange={(e) => {
                    onUpdateAuroraPrefs({
                      ...auroraPrefs,
                      defaultStartView: e.target.value as AuroraView,
                    });
                  }}
                >
                  {START_VIEW_OPTIONS.map((opt) => (
                    <option key={opt.value} value={opt.value}>
                      {t.aurora.nav[opt.labelKey]}
                    </option>
                  ))}
                </select>
              </div>
            </div>
          </div>
        </section>
      ) : null}

      <div className="list-stack">
        {auroraPrefs.homeSections
          .filter((sec) => sec.visible)
          .map((sec) => renderSection(sec.id))}
      </div>
    </ViewStateBoundary>
  );
}
