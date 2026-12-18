import { useMemo, useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatMoneyCents } from '../lib/format';
import type {
  AuroraStoreId,
  DealAgentPreferences,
  DealOffer,
  ValueTrackerSummary,
} from '../types/aurora';

interface DealsViewProps {
  deals: DealOffer[];
  preferences: DealAgentPreferences;
  valueTracker: ValueTrackerSummary;
  locale: string;
  onUpdatePreferences: (next: DealAgentPreferences) => void;
  onOpenStore: (url: string) => void;
  t: TranslationCatalog;
}

type DealsTab = 'agent' | 'time-machine' | 'value-tracker';

export function DealsView({
  deals,
  preferences,
  valueTracker,
  locale,
  onUpdatePreferences,
  onOpenStore,
  t,
}: DealsViewProps) {
  const [tab, setTab] = useState<DealsTab>('agent');
  const [storeFilter, setStoreFilter] = useState<AuroraStoreId | 'all'>('all');
  const [maxBudgetEur, setMaxBudgetEur] = useState<number>(
    preferences.maxBudgetMinor !== null ? Math.round(preferences.maxBudgetMinor / 100) : 25,
  );
  const [selectedDealId, setSelectedDealId] = useState<string>(deals[0]?.id ?? '');

  const visibleDeals = useMemo(() => {
    const budgetMinor = maxBudgetEur * 100;
    return deals
      .filter((deal) => !preferences.hiddenPublishers.includes(deal.publisher))
      .filter((deal) => storeFilter === 'all' || deal.store === storeFilter)
      .filter((deal) => deal.currentPriceMinor <= budgetMinor)
      .map((deal) => {
        const boost = deal.genres.reduce(
          (sum, g) => sum + (preferences.genreBoosts[g] ?? 0),
          0,
        );
        return {
          ...deal,
          effectiveScore: Math.max(0, Math.min(100, deal.fitScore + boost)),
        };
      })
      .sort((a, b) => b.effectiveScore - a.effectiveScore);
  }, [deals, preferences, storeFilter, maxBudgetEur]);

  const recordFeedback = (
    deal: DealOffer,
    action: 'more_like_this' | 'less_like_this' | 'hide_publisher' | 'boost_genre',
  ) => {
    const nextBoosts = { ...preferences.genreBoosts };
    const primaryGenre = deal.genres[0] ?? 'General';
    if (action === 'more_like_this' || action === 'boost_genre') {
      nextBoosts[primaryGenre] = (nextBoosts[primaryGenre] ?? 0) + 6;
    } else if (action === 'less_like_this') {
      nextBoosts[primaryGenre] = (nextBoosts[primaryGenre] ?? 0) - 8;
    }
    const nextHidden =
      action === 'hide_publisher' && !preferences.hiddenPublishers.includes(deal.publisher)
        ? [...preferences.hiddenPublishers, deal.publisher]
        : preferences.hiddenPublishers;

    onUpdatePreferences({
      ...preferences,
      genreBoosts: nextBoosts,
      hiddenPublishers: nextHidden,
      feedbackLog: [
        { dealId: deal.id, title: deal.title, action, recordedAt: new Date().toISOString() },
        ...preferences.feedbackLog.slice(0, 19),
      ],
    });
  };

  const selectedHistoryDeal =
    deals.find((d) => d.id === selectedDealId) ?? deals[0] ?? null;

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.deals.heading}</h1>
          <p className="page-subtitle">{t.aurora.deals.subtitle}</p>
        </div>
        <div className="page-actions" role="tablist" aria-label="Deals modules">
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'agent'}
            className={tab === 'agent' ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setTab('agent');
            }}
          >
            {t.aurora.deals.tabDeals}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'time-machine'}
            className={tab === 'time-machine' ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setTab('time-machine');
            }}
          >
            {t.aurora.deals.tabTimeMachine}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'value-tracker'}
            className={tab === 'value-tracker' ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setTab('value-tracker');
            }}
          >
            {t.aurora.deals.tabValueTracker}
          </button>
        </div>
      </div>

      {tab === 'agent' ? (
        <div className="list-stack">
          <div className="filter-bar">
            <label className="toolbar-group">
              <span className="kpi-meta">{t.aurora.deals.budgetLabel}</span>
              <input
                type="number"
                min={0}
                max={100}
                className="input"
                value={maxBudgetEur}
                onChange={(e) => {
                  setMaxBudgetEur(Math.max(0, Number(e.target.value)));
                }}
              />
            </label>
            <select
              aria-label="Filter deals by store"
              className="select"
              value={storeFilter}
              onChange={(e) => {
                setStoreFilter(e.target.value as AuroraStoreId | 'all');
              }}
            >
              <option value="all">All stores</option>
              <option value="steam">Steam</option>
              <option value="epic">Epic</option>
              <option value="gog">GOG</option>
            </select>
            {preferences.hiddenPublishers.length > 0 ? (
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => {
                  onUpdatePreferences({ ...preferences, hiddenPublishers: [] });
                }}
              >
                Restore hidden publishers ({preferences.hiddenPublishers.length})
              </button>
            ) : null}
          </div>

          <ViewStateBoundary state={visibleDeals.length === 0 ? 'empty' : 'ready'} t={t}>
            <div className="list-stack">
              {visibleDeals.map((deal) => (
                <article key={deal.id} className="surface-card surface-card-compact">
                  <div className="toolbar">
                    <div className="row-main">
                      <h3>{deal.title}</h3>
                      <span className="kpi-meta">
                        {deal.store.toUpperCase()} | {deal.publisher} | {deal.genres.join(', ')}
                      </span>
                    </div>
                    <div className="toolbar-group">
                      <span className="badge badge-accent mono-num">
                        {t.aurora.deals.fitScoreLabel}: {deal.effectiveScore}/100
                      </span>
                      <span className="price-strike">
                        {formatMoneyCents(deal.basePriceMinor, deal.currency, locale)}
                      </span>
                      <span className="price-free">
                        {formatMoneyCents(deal.currentPriceMinor, deal.currency, locale)}
                      </span>
                      <span className="badge badge-success mono-num">-{deal.discountPct}%</span>
                    </div>
                  </div>

                  <div className="tier-grid">
                    {deal.fitFactors.map((factor) => (
                      <div key={factor.label} className="tier-item">
                        <span className="tier-title">
                          {factor.label} (+{factor.weight})
                        </span>
                        <span className="kpi-meta">{factor.reason}</span>
                      </div>
                    ))}
                  </div>

                  <div className="toolbar">
                    <div className="toolbar-group">
                      <button
                        type="button"
                        className="btn btn-ghost"
                        onClick={() => {
                          recordFeedback(deal, 'more_like_this');
                        }}
                      >
                        {t.aurora.deals.moreLikeThis}
                      </button>
                      <button
                        type="button"
                        className="btn btn-ghost"
                        onClick={() => {
                          recordFeedback(deal, 'less_like_this');
                        }}
                      >
                        {t.aurora.deals.lessLikeThis}
                      </button>
                      <button
                        type="button"
                        className="btn btn-ghost"
                        onClick={() => {
                          recordFeedback(deal, 'boost_genre');
                        }}
                      >
                        {t.aurora.deals.boostGenre}: {deal.genres[0]}
                      </button>
                      <button
                        type="button"
                        className="btn btn-ghost"
                        onClick={() => {
                          recordFeedback(deal, 'hide_publisher');
                        }}
                      >
                        {t.aurora.deals.hidePublisher}
                      </button>
                    </div>
                    <button
                      type="button"
                      className="btn btn-primary"
                      onClick={() => {
                        onOpenStore(deal.storeUrl);
                      }}
                    >
                      <Icon name="external" />
                      <span>{t.discover.openStore}</span>
                    </button>
                  </div>
                </article>
              ))}
            </div>
          </ViewStateBoundary>
        </div>
      ) : null}

      {tab === 'time-machine' ? (
        <section className="surface-card">
          <div className="toolbar">
            <h2>Observed Price History (Time Machine)</h2>
            <select
              aria-label="Select title for price history"
              className="select"
              value={selectedHistoryDeal?.id ?? ''}
              onChange={(e) => {
                setSelectedDealId(e.target.value);
              }}
            >
              {deals.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.title} ({d.store.toUpperCase()})
                </option>
              ))}
            </select>
          </div>
          {selectedHistoryDeal ? (
            <div className="list-stack">
              <div className="chart-wrap">
                <svg
                  className="chart-svg"
                  viewBox="0 0 600 200"
                  role="img"
                  aria-label={`Observed price history for ${selectedHistoryDeal.title}`}
                >
                  {selectedHistoryDeal.priceHistory.map((pt, idx, arr) => {
                    const maxP = Math.max(100, ...arr.map((p) => p.basePriceMinor));
                    const x = 48 + idx * Math.floor(480 / Math.max(1, arr.length - 1));
                    const y = 160 - Math.round((pt.priceMinor / maxP) * 120);
                    return (
                      <g key={pt.observedAt}>
                        <circle cx={x} cy={y} r={5} className="chart-bar-games" />
                        <text x={x} y={184} textAnchor="middle" className="chart-axis-text">
                          {pt.observedAt}
                        </text>
                        <text x={x} y={y - 10} textAnchor="middle" className="chart-axis-text">
                          {(pt.priceMinor / 100).toFixed(2)}
                        </text>
                      </g>
                    );
                  })}
                </svg>
              </div>
              {selectedHistoryDeal.coverageGaps.length > 0 ? (
                <div className="notice-banner notice-banner-warning">
                  <div className="notice-copy">
                    <strong>{t.aurora.deals.coverageGapNotice}</strong>
                    {selectedHistoryDeal.coverageGaps.map((gap) => (
                      <span key={gap}>{gap}</span>
                    ))}
                  </div>
                </div>
              ) : null}
            </div>
          ) : null}
        </section>
      ) : null}

      {tab === 'value-tracker' ? (
        <section className="surface-card">
          <h2>{t.aurora.deals.nonResaleTitle}</h2>
          <div className="kpi-grid">
            <div className="kpi-card">
              <span className="kpi-label">Actual amount paid</span>
              <span className="kpi-value">
                {formatMoneyCents(valueTracker.paidMinor, valueTracker.currency, locale)}
              </span>
            </div>
            <div className="kpi-card">
              <span className="kpi-label">Verified storefront reference</span>
              <span className="kpi-value">
                {formatMoneyCents(
                  valueTracker.verifiedReferenceMinor,
                  valueTracker.currency,
                  locale,
                )}
              </span>
            </div>
            <div className="kpi-card">
              <span className="kpi-label">Verifiable savings</span>
              <span className="kpi-value">
                {formatMoneyCents(
                  valueTracker.verifiableSavingsMinor,
                  valueTracker.currency,
                  locale,
                )}
              </span>
            </div>
          </div>
          <div className="notice-banner">
            <div className="notice-copy">
              <strong>Non-resale disclosure</strong>
              <span>{valueTracker.nonResaleNotice}</span>
            </div>
          </div>
        </section>
      ) : null}
    </div>
  );
}
