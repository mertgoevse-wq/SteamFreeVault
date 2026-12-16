import { useMemo } from 'react';
import { EmptyState } from '../components/EmptyState';
import { GamerPowerFooter } from '../components/GamerPowerFooter';
import { Icon } from '../components/Icon';
import { OfferCard } from '../components/OfferCard';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import type { Offer } from '../types/vault';

interface FreeToKeepViewProps {
  offers: Offer[];
  queuedOfferIds: ReadonlySet<string>;
  locale: string;
  nowMs: number;
  onAddToQueue: (offerId: string) => void;
  onQueueAllEligible: (offerIds: string[]) => void;
  onOpenStore: (url: string) => void;
  onScanNow: () => void;
  t: TranslationCatalog;
}

export function FreeToKeepView({
  offers,
  queuedOfferIds,
  locale,
  nowMs,
  onAddToQueue,
  onQueueAllEligible,
  onOpenStore,
  onScanNow,
  t,
}: FreeToKeepViewProps) {
  const freeToKeepOffers = useMemo(
    () => offers.filter((o) => o.category === 'FREE_TO_KEEP' && o.status !== 'EXPIRED'),
    [offers],
  );

  const eligibleIds = useMemo(
    () =>
      freeToKeepOffers
        .filter(
          (o) =>
            !queuedOfferIds.has(o.id) &&
            o.verification_status === 'VERIFIED' &&
            o.current_price_cents === 0 &&
            o.ownership_status !== 'OWNED' &&
            o.status !== 'CLAIMED' &&
            o.status !== 'ALREADY_OWNED',
        )
        .map((o) => o.id),
    [freeToKeepOffers, queuedOfferIds],
  );

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.freeToKeep.heading}</h1>
          <p className="page-subtitle">{t.freeToKeep.subtitle}</p>
        </div>
        <button
          type="button"
          className="btn btn-primary"
          disabled={eligibleIds.length === 0}
          onClick={() => { onQueueAllEligible(eligibleIds); }}
        >
          <Icon name="queue" />
          <span>{formatMessage(t.freeToKeep.queueAllEligible, { count: eligibleIds.length })}</span>
        </button>
      </div>

      <p className="kpi-meta">
        {formatMessage(t.freeToKeep.eligibleSummary, { count: eligibleIds.length })}
      </p>

      {freeToKeepOffers.length === 0 ? (
        <EmptyState
          title={t.freeToKeep.emptyTitle}
          body={t.freeToKeep.emptyBody}
          actionLabel={t.nav.scanNow}
          onAction={onScanNow}
        />
      ) : (
        <div className="offers-grid">
          {freeToKeepOffers.map((offer) => (
            <OfferCard
              key={offer.id}
              offer={offer}
              locale={locale}
              nowMs={nowMs}
              isQueued={queuedOfferIds.has(offer.id)}
              onAddToQueue={onAddToQueue}
              onOpenStore={onOpenStore}
              t={t}
            />
          ))}
        </div>
      )}

      <GamerPowerFooter t={t} onOpenExternal={onOpenStore} />
    </div>
  );
}
