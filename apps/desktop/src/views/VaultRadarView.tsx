import { useMemo, useState } from 'react';
import { GamerPowerFooter } from '../components/GamerPowerFooter';
import { Icon } from '../components/Icon';
import { OfferCard } from '../components/OfferCard';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatCountdown, formatDateTime, formatMoneyCents, isExpiringSoon } from '../lib/format';
import type { BundleAnalysis, DealOffer, DeadlineReminder, RadarLens } from '../types/aurora';
import type { Offer } from '../types/vault';

interface VaultRadarViewProps {
  offers: Offer[];
  deals: DealOffer[];
  bundles: BundleAnalysis[];
  reminders: DeadlineReminder[];
  queuedOfferIds: ReadonlySet<string>;
  locale: string;
  nowMs: number;
  onAddToQueue: (offerId: string) => void;
  onOpenStore: (url: string) => void;
  onScanNow: () => void;
  onToggleReminder: (offerId: string, title: string) => void;
  t: TranslationCatalog;
}

const LENSES: ReadonlyArray<{ id: RadarLens; labelKey: keyof TranslationCatalog['aurora']['radar'] }> = [
  { id: 'today', labelKey: 'lensToday' },
  { id: 'expiring_soon', labelKey: 'lensExpiringSoon' },
  { id: 'newly_discovered', labelKey: 'lensNewlyDiscovered' },
  { id: 'upcoming', labelKey: 'lensUpcoming' },
  { id: 'for_me', labelKey: 'lensForMe' },
  { id: 'free_full_games', labelKey: 'lensFreeFullGames' },
  { id: 'free_dlcs', labelKey: 'lensFreeDlcs' },
  { id: 'bundles', labelKey: 'lensBundles' },
  { id: 'free_weekends', labelKey: 'lensFreeWeekends' },
  { id: 'wishlist_deals', labelKey: 'lensWishlistDeals' },
];

export function VaultRadarView({
  offers,
  deals,
  bundles,
  reminders,
  queuedOfferIds,
  locale,
  nowMs,
  onAddToQueue,
  onOpenStore,
  onScanNow,
  onToggleReminder,
  t,
}: VaultRadarViewProps) {
  const [activeLens, setActiveLens] = useState<RadarLens>('today');
  const [search, setSearch] = useState('');
  const [evidenceOffer, setEvidenceOffer] = useState<Offer | null>(null);
  const localTz = Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC';

  const reminderSet = useMemo(
    () => new Set(reminders.filter((r) => r.enabled).map((r) => r.offerId)),
    [reminders],
  );

  const filteredOffers = useMemo(() => {
    const q = search.trim().toLowerCase();
    return offers.filter((offer) => {
      if (q && !`${offer.title} ${offer.description}`.toLowerCase().includes(q)) return false;
      switch (activeLens) {
        case 'today':
          return offer.status !== 'EXPIRED';
        case 'expiring_soon':
          return isExpiringSoon(offer.expires_at, nowMs, 48);
        case 'newly_discovered':
          return offer.status === 'NEW' || offer.status === 'AVAILABLE';
        case 'upcoming':
          return offer.starts_at !== null && Date.parse(offer.starts_at) > nowMs - 24 * 3_600_000;
        case 'for_me':
          return offer.ownership_status !== 'OWNED' && offer.verification_status === 'VERIFIED';
        case 'free_full_games':
          return offer.category === 'FREE_TO_KEEP';
        case 'free_dlcs':
          return (
            offer.category === 'FREE_DLC' ||
            offer.category === 'FREE_EXPANSION' ||
            offer.category === 'FREE_SOUNDTRACK' ||
            offer.category === 'FREE_IN_GAME_CONTENT'
          );
        case 'bundles':
          return offer.category === 'FREE_BUNDLE';
        case 'free_weekends':
          return offer.category === 'FREE_WEEKEND' || offer.category === 'TEMPORARY_LICENSE';
        case 'wishlist_deals':
          return false;
      }
    });
  }, [offers, activeLens, search, nowMs]);

  const wishlistDeals = useMemo(
    () => deals.filter((d) => d.isWishlist),
    [deals],
  );

  const missingFieldsFor = (offer: Offer): string[] => {
    const missing: string[] = [];
    if (!offer.expires_at) missing.push('expiration_timestamp');
    if (offer.original_price_cents === null) missing.push('reference_price');
    if (!offer.last_verified_at) missing.push('storefront_verification_time');
    if (offer.ownership_status === 'UNKNOWN') missing.push('account_ownership_check');
    return missing;
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.radar.heading}</h1>
          <p className="page-subtitle">{t.aurora.radar.subtitle}</p>
        </div>
        <div className="page-actions">
          <span className="badge mono-num">
            <Icon name="clock" size={14} />
            <span>
              {t.aurora.radar.timezoneLabel}: {localTz}
            </span>
          </span>
          <input
            type="search"
            className="input search-input"
            placeholder={t.discover.searchPlaceholder}
            aria-label={t.discover.searchPlaceholder}
            value={search}
            onChange={(e) => {
              setSearch(e.target.value);
            }}
          />
        </div>
      </div>

      <div className="filter-bar" role="tablist" aria-label="Vault Radar lenses">
        {LENSES.map((lens) => (
          <button
            key={lens.id}
            type="button"
            role="tab"
            aria-selected={activeLens === lens.id}
            className={activeLens === lens.id ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setActiveLens(lens.id);
            }}
          >
            {t.aurora.radar[lens.labelKey]}
          </button>
        ))}
      </div>

      {evidenceOffer ? (
        <section className="surface-card" role="region" aria-label={t.aurora.radar.evidenceTitle}>
          <div className="toolbar">
            <h2>
              {t.aurora.radar.evidenceTitle}: {evidenceOffer.title}
            </h2>
            <button
              type="button"
              className="btn"
              onClick={() => {
                setEvidenceOffer(null);
              }}
            >
              {t.app.close}
            </button>
          </div>
          <div className="tier-grid">
            <div className="tier-item">
              <span className="tier-title">Source provider</span>
              <span className="tier-status mono-num">{evidenceOffer.source_provider}</span>
            </div>
            <div className="tier-item">
              <span className="tier-title">Checked at</span>
              <span className="tier-status">
                {formatDateTime(evidenceOffer.last_verified_at, locale, 'Not verified yet')}
              </span>
            </div>
            <div className="tier-item">
              <span className="tier-title">Verified price</span>
              <span className="tier-status mono-num">
                {formatMoneyCents(evidenceOffer.current_price_cents, evidenceOffer.currency, locale)}
              </span>
            </div>
            <div className="tier-item">
              <span className="tier-title">Missing fields</span>
              <span className="tier-status">
                {missingFieldsFor(evidenceOffer).length === 0
                  ? 'None'
                  : missingFieldsFor(evidenceOffer).join(', ')}
              </span>
            </div>
          </div>
        </section>
      ) : null}

      {activeLens === 'wishlist_deals' ? (
        <div className="list-stack">
          {wishlistDeals.map((deal) => (
            <div key={deal.id} className="list-row">
              <div className="row-main">
                <strong>{deal.title}</strong>
                <span className="kpi-meta">
                  {deal.store.toUpperCase()} | GameFit {deal.fitScore} |{' '}
                  {formatCountdown(
                    deal.expiresAt,
                    nowMs,
                    t.discover.expiredLabel,
                    t.discover.noExpiration,
                    t.discover.expiresIn,
                  )}
                </span>
              </div>
              <div className="toolbar-group">
                <span className="mono-num">
                  {formatMoneyCents(deal.currentPriceMinor, deal.currency, locale)} (-{deal.discountPct}%)
                </span>
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    onOpenStore(deal.storeUrl);
                  }}
                >
                  {t.discover.openStore}
                </button>
              </div>
            </div>
          ))}
        </div>
      ) : (
        <ViewStateBoundary
          state={filteredOffers.length === 0 ? 'empty' : 'ready'}
          t={t}
          title={t.discover.emptyTitle}
          message={t.discover.emptyBody}
          primaryActionLabel={t.nav.scanNow}
          onPrimaryAction={onScanNow}
        >
          <div className="offers-grid">
            {filteredOffers.map((offer) => {
              const hasReminder = reminderSet.has(offer.id);
              return (
                <div key={offer.id} className="list-stack">
                  <OfferCard
                    offer={offer}
                    locale={locale}
                    nowMs={nowMs}
                    isQueued={queuedOfferIds.has(offer.id)}
                    onAddToQueue={onAddToQueue}
                    onOpenStore={onOpenStore}
                    showBaseGameDetails={activeLens === 'free_dlcs'}
                    t={t}
                  />
                  <div className="toolbar">
                    <button
                      type="button"
                      className="btn btn-ghost"
                      onClick={() => {
                        setEvidenceOffer(offer);
                      }}
                    >
                      <Icon name="info" size={14} />
                      <span>{t.aurora.radar.evidenceButton}</span>
                    </button>
                    <button
                      type="button"
                      className={hasReminder ? 'btn btn-primary' : 'btn btn-ghost'}
                      aria-pressed={hasReminder}
                      onClick={() => {
                        onToggleReminder(offer.id, offer.title);
                      }}
                    >
                      <Icon name="bell" size={14} />
                      <span>{t.aurora.radar.reminderToggle}</span>
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
          {activeLens === 'bundles' && bundles.length > 0 ? (
            <section className="surface-card">
              <h2>Active multi-store bundles</h2>
              {bundles.map((b) => (
                <div key={b.id} className="list-row">
                  <span>
                    {b.title} ({b.ownedCount} owned / {b.missingCount} missing)
                  </span>
                  <span className="mono-num">
                    {formatMoneyCents(b.bundlePriceMinor, b.currency, locale)}
                  </span>
                </div>
              ))}
            </section>
          ) : null}
        </ViewStateBoundary>
      )}

      <GamerPowerFooter t={t} onOpenExternal={onOpenStore} />
    </div>
  );
}
