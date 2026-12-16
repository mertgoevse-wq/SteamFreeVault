import { useMemo, useState } from 'react';
import { EmptyState } from '../components/EmptyState';
import { Icon } from '../components/Icon';
import { OfferStatusBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import type { ClaimQueueItem } from '../types/vault';

type QueueFilter =
  | 'all'
  | 'waiting'
  | 'running'
  | 'claimed'
  | 'manual'
  | 'failed'
  | 'blocked';

interface ClaimQueueViewProps {
  items: ClaimQueueItem[];
  onTogglePause: (paused: boolean) => void;
  onAdvanceClaim: (offerId: string) => void;
  onVerifyClaim: (offerId: string, confirmedByUser: boolean) => void;
  onOpenDiscover: () => void;
  t: TranslationCatalog;
}

function classifyQueueItem(item: ClaimQueueItem): Exclude<QueueFilter, 'all'> {
  if (item.status === 'CLAIMED') return 'claimed';
  if (item.status === 'MANUAL_ACTION_REQUIRED') return 'manual';
  if (item.status === 'NEW' || item.status === 'AVAILABLE' || item.status === 'PENDING') {
    return 'waiting';
  }
  if (item.status === 'FAILED' || item.status === 'RATE_LIMITED' || item.status === 'PROVIDER_UNAVAILABLE') {
    return 'failed';
  }
  return 'blocked';
}

export function ClaimQueueView({
  items,
  onTogglePause,
  onAdvanceClaim,
  onVerifyClaim,
  onOpenDiscover,
  t,
}: ClaimQueueViewProps) {
  const [activeFilter, setActiveFilter] = useState<QueueFilter>('all');
  const [selectedOfferId, setSelectedOfferId] = useState<string | null>(null);

  const isPaused = items.some((i) => i.is_paused);

  const counts = useMemo(() => {
    const out = {
      all: items.length,
      waiting: 0,
      running: 0,
      claimed: 0,
      manual: 0,
      failed: 0,
      blocked: 0,
    };
    for (const item of items) {
      const bucket = classifyQueueItem(item);
      out[bucket] += 1;
      if (bucket === 'manual') {
        out.running += 1;
      }
    }
    return out;
  }, [items]);

  const filteredItems = useMemo(() => {
    if (activeFilter === 'all') return items;
    if (activeFilter === 'running') {
      return items.filter((i) => i.status === 'MANUAL_ACTION_REQUIRED');
    }
    return items.filter((i) => classifyQueueItem(i) === activeFilter);
  }, [items, activeFilter]);

  const activeItem =
    items.find((i) => i.offer_id === selectedOfferId) ??
    items.find((i) => i.status === 'MANUAL_ACTION_REQUIRED' || i.status === 'PENDING') ??
    null;

  const tabs: Array<{ key: QueueFilter; label: string }> = [
    { key: 'all', label: formatMessage(t.queue.filterAll, { count: counts.all }) },
    { key: 'waiting', label: formatMessage(t.queue.filterWaiting, { count: counts.waiting }) },
    { key: 'running', label: formatMessage(t.queue.filterRunning, { count: counts.running }) },
    { key: 'claimed', label: formatMessage(t.queue.filterClaimed, { count: counts.claimed }) },
    { key: 'manual', label: formatMessage(t.queue.filterManual, { count: counts.manual }) },
    { key: 'failed', label: formatMessage(t.queue.filterFailed, { count: counts.failed }) },
    { key: 'blocked', label: formatMessage(t.queue.filterBlocked, { count: counts.blocked }) },
  ];

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.queue.heading}</h1>
          <p className="page-subtitle">{t.queue.subtitle}</p>
        </div>
        <button
          type="button"
          className="btn"
          disabled={items.length === 0}
          onClick={() => { onTogglePause(!isPaused); }}
        >
          <Icon name={isPaused ? 'play' : 'pause'} />
          <span>{isPaused ? t.queue.resumeQueue : t.queue.pauseQueue}</span>
        </button>
      </div>

      {isPaused ? (
        <div className="notice-banner notice-banner-warning">
          <div className="notice-copy">
            <strong>{t.queue.pausedBanner}</strong>
          </div>
        </div>
      ) : null}

      <div className="two-col-grid">
        <section className="surface-card">
          <h2>{t.queue.runnerTitle}</h2>
          <div className="list-stack">
            <span className="kpi-meta">{t.queue.runnerStep1}</span>
            <span className="kpi-meta">{t.queue.runnerStep2}</span>
            <span className="kpi-meta">{t.queue.runnerStep3}</span>
          </div>
          {activeItem ? (
            <div className="list-row">
              <div className="row-main">
                <strong>{activeItem.title}</strong>
                <div className="badge-row">
                  <OfferStatusBadge status={activeItem.status} t={t} />
                  <span className="kpi-meta mono-num">
                    {formatMessage(t.queue.attemptsCount, { count: activeItem.attempts })}
                  </span>
                </div>
                {activeItem.last_error ? (
                  <span className="kpi-meta">
                    {t.queue.causePrefix} {activeItem.last_error}
                  </span>
                ) : null}
              </div>
              <div className="toolbar-group">
                <button
                  type="button"
                  className="btn btn-primary"
                  disabled={
                    isPaused ||
                    activeItem.status === 'CLAIMED' ||
                    activeItem.status === 'BASE_GAME_REQUIRED' ||
                    activeItem.status === 'ALREADY_OWNED'
                  }
                  onClick={() => { onAdvanceClaim(activeItem.offer_id); }}
                >
                  <Icon name="external" />
                  <span>{t.queue.stepOpenStore}</span>
                </button>
                <button
                  type="button"
                  className="btn"
                  disabled={isPaused || activeItem.status === 'CLAIMED'}
                  onClick={() => { onVerifyClaim(activeItem.offer_id, true); }}
                >
                  <Icon name="shieldCheck" />
                  <span>{t.queue.stepConfirmClaim}</span>
                </button>
              </div>
            </div>
          ) : (
            <p className="page-subtitle">{t.queue.runnerIdle}</p>
          )}
        </section>

        <section className="surface-card" aria-disabled="true">
          <div className="toolbar">
            <h2>{t.queue.autoClaimPanelTitle}</h2>
            <span className="badge badge-danger">
              <Icon name="lock" size={14} />
              <span>{t.queue.autoClaimPanelBadge}</span>
            </span>
          </div>
          <p className="page-subtitle">{t.queue.autoClaimPanelBody}</p>
        </section>
      </div>

      <div className="filter-bar" role="tablist" aria-label={t.queue.heading}>
        {tabs.map((tab) => (
          <button
            key={tab.key}
            type="button"
            role="tab"
            aria-selected={activeFilter === tab.key}
            className={activeFilter === tab.key ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => { setActiveFilter(tab.key); }}
          >
            {tab.label}
          </button>
        ))}
      </div>

      {filteredItems.length === 0 ? (
        <EmptyState
          title={t.queue.emptyTitle}
          body={t.queue.emptyBody}
          actionLabel={t.overview.openDiscover}
          onAction={onOpenDiscover}
        />
      ) : (
        <div className="list-stack">
          {filteredItems.map((item) => {
            const blocked = classifyQueueItem(item) === 'blocked' || item.status === 'CLAIMED';
            return (
              <div key={item.offer_id} className="list-row">
                <div className="row-main">
                  <div className="toolbar-group">
                    <strong>{item.title}</strong>
                    <span className="badge">{t.categories[item.category]}</span>
                    <OfferStatusBadge status={item.status} t={t} />
                    {item.is_simulated ? (
                      <span className="badge badge-warning">{t.queue.simulatedBadge}</span>
                    ) : null}
                  </div>
                  <span className="kpi-meta mono-num">
                    {formatMessage(t.queue.attemptsCount, { count: item.attempts })}
                  </span>
                  {item.last_error ? (
                    <span className="kpi-meta">
                      {t.queue.causePrefix} {item.last_error}
                    </span>
                  ) : null}
                </div>
                <div className="toolbar-group">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => { setSelectedOfferId(item.offer_id); }}
                  >
                    {t.queue.stepRecheck}
                  </button>
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={isPaused || blocked}
                    onClick={() => { onAdvanceClaim(item.offer_id); }}
                  >
                    <Icon name="external" />
                    <span>{t.queue.stepOpenStore}</span>
                  </button>
                  <button
                    type="button"
                    className="btn"
                    disabled={isPaused || blocked}
                    onClick={() => { onVerifyClaim(item.offer_id, true); }}
                  >
                    <Icon name="shieldCheck" />
                    <span>{t.queue.stepConfirmClaim}</span>
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
