import menuHeaderBg from '../assets/menu-header-bg.webp';
import { Icon } from '../components/Icon';
import { ProviderHealthBadge, OfferStatusBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { formatCountdown, formatDateTime, formatMoneyCents } from '../lib/format';
import type { AppView, DashboardSummary } from '../types/vault';

interface OverviewViewProps {
  summary: DashboardSummary;
  locale: string;
  nowMs: number;
  isScanning: boolean;
  onScanNow: () => void;
  onNavigate: (view: AppView) => void;
  t: TranslationCatalog;
}

export function OverviewView({
  summary,
  locale,
  nowMs,
  isScanning,
  onScanNow,
  onNavigate,
  t,
}: OverviewViewProps) {
  const { statistics, capabilities, settings, providers, expiring_soon, recent_history } = summary;
  const securedTotal = statistics.claimed_games + statistics.claimed_dlcs;
  const modeLabel =
    settings.operating_mode === 'MONITORING'
      ? t.settings.modeMonitoringTitle
      : settings.operating_mode === 'ASSISTED_CLAIM'
        ? t.settings.modeAssistedTitle
        : t.settings.modeAutoTitle;

  return (
    <div className="list-stack">
      <section className="masthead-card">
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
            <button type="button" className="btn" onClick={() => { onNavigate('discover'); }}>
              <Icon name="discover" />
              <span>{t.overview.openDiscover}</span>
            </button>
          </div>
        </div>
      </section>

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
        <div className="kpi-card">
          <span className="kpi-label">{t.overview.kpiLastScan}</span>
          <span className="kpi-meta">
            {formatDateTime(summary.last_scan_at, locale, t.overview.neverScanned)}
          </span>
          <span className="kpi-label">{t.overview.kpiNextScan}</span>
          <span className="kpi-meta">
            {summary.queue_paused
              ? t.overview.schedulerPaused
              : formatDateTime(summary.next_scan_at, locale, t.overview.neverScanned)}
          </span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">{t.overview.kpiMode}</span>
          <span className="kpi-meta">{modeLabel}</span>
          <button
            type="button"
            className="btn"
            onClick={() => { onNavigate('claim-queue'); }}
          >
            <Icon name="queue" />
            <span>{t.overview.openQueue}</span>
          </button>
        </div>
      </section>

      <section className="surface-card">
        <div className="toolbar">
          <h2>{t.overview.providerStripTitle}</h2>
          <button type="button" className="btn" onClick={() => { onNavigate('providers'); }}>
            <Icon name="providers" />
            <span>{t.overview.manageProviders}</span>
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

      <div className="two-col-grid">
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
                    <span className="kpi-meta">
                      {t.categories[offer.category]}
                    </span>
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
              {recent_history.map((entry) => (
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
    </div>
  );
}
