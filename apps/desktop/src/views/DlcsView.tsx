import { useMemo } from 'react';
import { EmptyState } from '../components/EmptyState';
import { GamerPowerFooter } from '../components/GamerPowerFooter';
import { OfferCard } from '../components/OfferCard';
import type { TranslationCatalog } from '../i18n';
import type { Offer } from '../types/vault';

interface DlcsViewProps {
  offers: Offer[];
  queuedOfferIds: ReadonlySet<string>;
  locale: string;
  nowMs: number;
  onAddToQueue: (offerId: string) => void;
  onOpenStore: (url: string) => void;
  onScanNow: () => void;
  t: TranslationCatalog;
}

export function DlcsView({
  offers,
  queuedOfferIds,
  locale,
  nowMs,
  onAddToQueue,
  onOpenStore,
  onScanNow,
  t,
}: DlcsViewProps) {
  const dlcOffers = useMemo(
    () =>
      offers.filter(
        (o) =>
          o.category === 'FREE_DLC' ||
          o.category === 'FREE_EXPANSION' ||
          o.category === 'FREE_IN_GAME_CONTENT' ||
          o.category === 'FREE_SOUNDTRACK',
      ),
    [offers],
  );

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.dlcs.heading}</h1>
          <p className="page-subtitle">{t.dlcs.subtitle}</p>
        </div>
      </div>

      {dlcOffers.length === 0 ? (
        <EmptyState
          title={t.dlcs.emptyTitle}
          body={t.dlcs.emptyBody}
          actionLabel={t.nav.scanNow}
          onAction={onScanNow}
        />
      ) : (
        <div className="offers-grid">
          {dlcOffers.map((offer) => (
            <OfferCard
              key={offer.id}
              offer={offer}
              locale={locale}
              nowMs={nowMs}
              isQueued={queuedOfferIds.has(offer.id)}
              onAddToQueue={onAddToQueue}
              onOpenStore={onOpenStore}
              t={t}
              showBaseGameDetails
            />
          ))}
        </div>
      )}

      <GamerPowerFooter t={t} onOpenExternal={onOpenStore} />
    </div>
  );
}
