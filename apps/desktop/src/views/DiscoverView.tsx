import { useMemo, useState } from 'react';
import { EmptyState } from '../components/EmptyState';
import { GamerPowerFooter } from '../components/GamerPowerFooter';
import { Icon } from '../components/Icon';
import { OfferCard } from '../components/OfferCard';
import { OfferStatusBadge, OwnershipBadge, VerificationBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import {
  formatCountdown,
  formatMoneyCents,
  isExpiringSoon,
  isOfferRegionAvailable,
} from '../lib/format';
import type {
  Offer,
  OfferCategory,
  OwnershipStatus,
  VerificationStatus,
} from '../types/vault';

type SortKey = 'priority' | 'expiring' | 'savings' | 'title';
type ViewMode = 'grid' | 'table';

interface DiscoverViewProps {
  offers: Offer[];
  queuedOfferIds: ReadonlySet<string>;
  regionCode: string;
  locale: string;
  nowMs: number;
  onAddToQueue: (offerId: string) => void;
  onOpenStore: (url: string) => void;
  onScanNow: () => void;
  t: TranslationCatalog;
}

const CATEGORY_PRIORITY: Record<OfferCategory, number> = {
  FREE_TO_KEEP: 1,
  FREE_BUNDLE: 2,
  FREE_EXPANSION: 3,
  FREE_DLC: 4,
  FREE_SOUNDTRACK: 5,
  FREE_IN_GAME_CONTENT: 6,
  EXTERNAL_KEY_GIVEAWAY: 7,
  FREE_TO_PLAY: 8,
  FREE_WEEKEND: 99,
  DEMO: 99,
  PLAYTEST: 99,
  TEMPORARY_LICENSE: 99,
};

export function DiscoverView({
  offers,
  queuedOfferIds,
  regionCode,
  locale,
  nowMs,
  onAddToQueue,
  onOpenStore,
  onScanNow,
  t,
}: DiscoverViewProps) {
  const [viewMode, setViewMode] = useState<ViewMode>('grid');
  const [search, setSearch] = useState('');
  const [sortBy, setSortBy] = useState<SortKey>('priority');
  const [selectedCategories, setSelectedCategories] = useState<Set<OfferCategory>>(new Set());
  const [ownershipFilter, setOwnershipFilter] = useState<OwnershipStatus | 'ALL'>('ALL');
  const [expiringSoonOnly, setExpiringSoonOnly] = useState(false);
  const [regionAvailableOnly, setRegionAvailableOnly] = useState(false);
  const [verificationFilter, setVerificationFilter] = useState<VerificationStatus | 'ALL'>('ALL');
  const [includeExcluded, setIncludeExcluded] = useState(false);

  const toggleCategory = (categories: OfferCategory[]) => {
    setSelectedCategories((prev) => {
      const next = new Set(prev);
      const allSelected = categories.every((c) => next.has(c));
      if (allSelected) {
        for (const c of categories) next.delete(c);
      } else {
        for (const c of categories) next.add(c);
      }
      return next;
    });
  };

  const resetFilters = () => {
    setSearch('');
    setSelectedCategories(new Set());
    setOwnershipFilter('ALL');
    setExpiringSoonOnly(false);
    setRegionAvailableOnly(false);
    setVerificationFilter('ALL');
    setIncludeExcluded(false);
  };

  const filteredOffers = useMemo(() => {
    const needle = search.trim().toLowerCase();
    const list = offers.filter((offer) => {
      const isExcluded =
        offer.category === 'FREE_WEEKEND' ||
        offer.category === 'DEMO' ||
        offer.category === 'PLAYTEST' ||
        offer.category === 'TEMPORARY_LICENSE';
      if (isExcluded && !includeExcluded) {
        return false;
      }
      if (selectedCategories.size > 0 && !selectedCategories.has(offer.category)) {
        return false;
      }
      if (ownershipFilter !== 'ALL' && offer.ownership_status !== ownershipFilter) {
        return false;
      }
      if (expiringSoonOnly && !isExpiringSoon(offer.expires_at, nowMs, 48)) {
        return false;
      }
      if (regionAvailableOnly && !isOfferRegionAvailable(offer, regionCode)) {
        return false;
      }
      if (verificationFilter !== 'ALL' && offer.verification_status !== verificationFilter) {
        return false;
      }
      if (needle.length > 0) {
        const hay = `${offer.title} ${offer.description} ${offer.steam_app_id ?? ''}`.toLowerCase();
        if (!hay.includes(needle)) {
          return false;
        }
      }
      return true;
    });

    return [...list].sort((a, b) => {
      if (sortBy === 'title') {
        return a.title.localeCompare(b.title);
      }
      if (sortBy === 'savings') {
        return (b.original_price_cents ?? 0) - (a.original_price_cents ?? 0);
      }
      if (sortBy === 'expiring') {
        const aTime = a.expires_at ? Date.parse(a.expires_at) : Number.MAX_SAFE_INTEGER;
        const bTime = b.expires_at ? Date.parse(b.expires_at) : Number.MAX_SAFE_INTEGER;
        return aTime - bTime;
      }
      const rankDiff = CATEGORY_PRIORITY[a.category] - CATEGORY_PRIORITY[b.category];
      if (rankDiff !== 0) return rankDiff;
      return a.title.localeCompare(b.title);
    });
  }, [
    offers,
    search,
    sortBy,
    selectedCategories,
    includeExcluded,
    verificationFilter,
    ownershipFilter,
    regionCode,
    nowMs,
    expiringSoonOnly,
    regionAvailableOnly,
  ]);

  const categoryChips: Array<{ label: string; categories: OfferCategory[] }> = [
    { label: t.discover.filterFreeToKeep, categories: ['FREE_TO_KEEP'] },
    { label: t.discover.filterFreeToPlay, categories: ['FREE_TO_PLAY'] },
    { label: t.discover.filterFreeDlc, categories: ['FREE_DLC'] },
    { label: t.discover.filterFreeBundle, categories: ['FREE_BUNDLE'] },
    { label: t.discover.filterFreeSoundtrack, categories: ['FREE_SOUNDTRACK'] },
    {
      label: t.discover.filterFreeInGame,
      categories: ['FREE_IN_GAME_CONTENT', 'FREE_EXPANSION'],
    },
  ];

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.discover.heading}</h1>
          <p className="page-subtitle">{t.discover.subtitle}</p>
        </div>
        <div className="toolbar-group">
          <button
            type="button"
            className={viewMode === 'grid' ? 'btn btn-primary' : 'btn'}
            aria-pressed={viewMode === 'grid'}
            onClick={() => { setViewMode('grid'); }}
          >
            <Icon name="grid" />
            <span>{t.discover.viewGrid}</span>
          </button>
          <button
            type="button"
            className={viewMode === 'table' ? 'btn btn-primary' : 'btn'}
            aria-pressed={viewMode === 'table'}
            onClick={() => { setViewMode('table'); }}
          >
            <Icon name="table" />
            <span>{t.discover.viewTable}</span>
          </button>
        </div>
      </div>

      <div className="toolbar">
        <div className="toolbar-group">
          <label htmlFor="discover-search" className="sr-only">
            {t.discover.searchPlaceholder}
          </label>
          <input
            id="discover-search"
            type="search"
            className="input search-input"
            value={search}
            onChange={(e) => { setSearch(e.target.value); }}
            placeholder={t.discover.searchPlaceholder}
          />
          <label htmlFor="discover-sort" className="sr-only">
            {t.discover.sortLabel}
          </label>
          <select
            id="discover-sort"
            className="select"
            value={sortBy}
            onChange={(e) => { setSortBy(e.target.value as SortKey); }}
          >
            <option value="priority">{t.discover.sortPriority}</option>
            <option value="expiring">{t.discover.sortExpiring}</option>
            <option value="savings">{t.discover.sortSavings}</option>
            <option value="title">{t.discover.sortTitle}</option>
          </select>
        </div>
        <button type="button" className="btn" onClick={resetFilters}>
          {t.discover.clearFilters}
        </button>
      </div>

      <div className="filter-bar" role="group" aria-label={t.discover.filtersHeading}>
        {categoryChips.map((chip) => {
          const active = chip.categories.every((c) => selectedCategories.has(c));
          return (
            <button
              key={chip.label}
              type="button"
              className={active ? 'filter-chip filter-chip-active' : 'filter-chip'}
              aria-pressed={active}
              onClick={() => { toggleCategory(chip.categories); }}
            >
              {chip.label}
            </button>
          );
        })}

        <button
          type="button"
          className={ownershipFilter === 'OWNED' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          aria-pressed={ownershipFilter === 'OWNED'}
          onClick={() => { setOwnershipFilter((p) => (p === 'OWNED' ? 'ALL' : 'OWNED')); }}
        >
          {t.discover.filterOwned}
        </button>
        <button
          type="button"
          className={ownershipFilter === 'NOT_OWNED' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          aria-pressed={ownershipFilter === 'NOT_OWNED'}
          onClick={() => { setOwnershipFilter((p) => (p === 'NOT_OWNED' ? 'ALL' : 'NOT_OWNED')); }}
        >
          {t.discover.filterNotOwned}
        </button>
        <button
          type="button"
          className={expiringSoonOnly ? 'filter-chip filter-chip-active' : 'filter-chip'}
          aria-pressed={expiringSoonOnly}
          onClick={() => { setExpiringSoonOnly((p) => !p); }}
        >
          {t.discover.filterExpiringSoon}
        </button>
        <button
          type="button"
          className={regionAvailableOnly ? 'filter-chip filter-chip-active' : 'filter-chip'}
          aria-pressed={regionAvailableOnly}
          onClick={() => { setRegionAvailableOnly((p) => !p); }}
        >
          {t.discover.filterRegionAvailable}
        </button>

        <label htmlFor="discover-verification" className="sr-only">
          {t.discover.filterVerification}
        </label>
        <select
          id="discover-verification"
          className="select"
          value={verificationFilter}
          onChange={(e) => { setVerificationFilter(e.target.value as VerificationStatus | 'ALL'); }}
        >
          <option value="ALL">{t.discover.verificationAll}</option>
          <option value="VERIFIED">{t.verification.VERIFIED}</option>
          <option value="UNVERIFIED">{t.verification.UNVERIFIED}</option>
          <option value="AMBIGUOUS_LICENSE">{t.verification.AMBIGUOUS_LICENSE}</option>
          <option value="PRICE_MISMATCH">{t.verification.PRICE_MISMATCH}</option>
          <option value="REGION_BLOCKED">{t.verification.REGION_BLOCKED}</option>
          <option value="BASE_GAME_MISSING">{t.verification.BASE_GAME_MISSING}</option>
        </select>

        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={includeExcluded}
            onChange={(e) => { setIncludeExcluded(e.target.checked); }}
          />
          <span>{t.discover.includeExcluded}</span>
        </label>
      </div>

      {filteredOffers.length === 0 ? (
        <EmptyState
          title={t.discover.emptyTitle}
          body={t.discover.emptyBody}
          actionLabel={t.nav.scanNow}
          onAction={onScanNow}
        />
      ) : viewMode === 'grid' ? (
        <div className="offers-grid">
          {filteredOffers.map((offer) => (
            <OfferCard
              key={offer.id}
              offer={offer}
              locale={locale}
              nowMs={nowMs}
              isQueued={queuedOfferIds.has(offer.id)}
              onAddToQueue={onAddToQueue}
              onOpenStore={onOpenStore}
              t={t}
              showBaseGameDetails={offer.required_base_app_id !== null}
            />
          ))}
        </div>
      ) : (
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t.discover.tableOffer}</th>
                <th>{t.discover.tableCategory}</th>
                <th>{t.discover.tablePrice}</th>
                <th>{t.discover.tableCountdown}</th>
                <th>{t.discover.tableOwnership}</th>
                <th>{t.discover.tableVerification}</th>
                <th>{t.discover.tableActions}</th>
              </tr>
            </thead>
            <tbody>
              {filteredOffers.map((offer) => {
                const isQueued = queuedOfferIds.has(offer.id);
                const canQueue =
                  !isQueued &&
                  offer.status !== 'CLAIMED' &&
                  offer.status !== 'EXPIRED' &&
                  offer.status !== 'ALREADY_OWNED' &&
                  offer.status !== 'BASE_GAME_REQUIRED' &&
                  offer.category !== 'FREE_TO_PLAY';
                return (
                  <tr key={offer.id}>
                    <td>
                      <div className="row-main">
                        <strong>{offer.title}</strong>
                        <span className="kpi-meta">{offer.source_provider}</span>
                      </div>
                    </td>
                    <td>{t.categories[offer.category]}</td>
                    <td className="mono-num">
                      {formatMoneyCents(offer.current_price_cents, offer.currency, locale)}
                    </td>
                    <td className="mono-num">
                      {formatCountdown(
                        offer.expires_at,
                        nowMs,
                        t.discover.expiredLabel,
                        t.discover.noExpiration,
                        t.discover.expiresIn,
                      )}
                    </td>
                    <td>
                      <OwnershipBadge ownership={offer.ownership_status} t={t} />
                    </td>
                    <td>
                      <div className="badge-row">
                        <VerificationBadge status={offer.verification_status} t={t} />
                        <OfferStatusBadge status={offer.status} t={t} />
                      </div>
                    </td>
                    <td>
                      <div className="toolbar-group">
                        {offer.category !== 'FREE_TO_PLAY' ? (
                          <button
                            type="button"
                            className="btn btn-primary"
                            disabled={!canQueue}
                            onClick={() => { onAddToQueue(offer.id); }}
                          >
                            {isQueued ? t.discover.queued : t.discover.addToQueue}
                          </button>
                        ) : null}
                        <button
                          type="button"
                          className="btn"
                          onClick={() => { onOpenStore(offer.store_url); }}
                        >
                          {t.discover.openStore}
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      <GamerPowerFooter t={t} onOpenExternal={onOpenStore} />
    </div>
  );
}
