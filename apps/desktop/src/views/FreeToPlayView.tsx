import { useMemo } from 'react';
import { EmptyState } from '../components/EmptyState';
import { GamerPowerFooter } from '../components/GamerPowerFooter';
import { Icon } from '../components/Icon';
import { OfferCard } from '../components/OfferCard';
import type { TranslationCatalog } from '../i18n';
import type { Offer } from '../types/vault';

interface FreeToPlayViewProps {
  offers: Offer[];
  queuedOfferIds: ReadonlySet<string>;
  locale: string;
  nowMs: number;
  onAddToQueue: (offerId: string) => void;
  onOpenStore: (url: string) => void;
  onScanNow: () => void;
  t: TranslationCatalog;
}

export function FreeToPlayView({
  offers,
  queuedOfferIds,
  locale,
  nowMs,
  onAddToQueue,
  onOpenStore,
  onScanNow,
  t,
}: FreeToPlayViewProps) {
  const f2pOffers = useMemo(
    () => offers.filter((o) => o.category === 'FREE_TO_PLAY'),
    [offers],
  );

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.freeToPlay.heading}</h1>
          <p className="page-subtitle">{t.freeToPlay.subtitle}</p>
        </div>
      </div>

      <div className="notice-banner">
        <div className="notice-copy">
          <div className="toolbar-group">
            <Icon name="info" />
            <span>{t.freeToPlay.separationNote}</span>
          </div>
        </div>
      </div>

      {f2pOffers.length === 0 ? (
        <EmptyState
          title={t.freeToPlay.emptyTitle}
          body={t.freeToPlay.emptyBody}
          actionLabel={t.nav.scanNow}
          onAction={onScanNow}
        />
      ) : (
        <div className="offers-grid">
          {f2pOffers.map((offer) => (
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
