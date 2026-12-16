import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { formatCountdown, formatMoneyCents } from '../lib/format';
import type { Offer } from '../types/vault';
import { CoverImage } from './CoverImage';
import { Icon } from './Icon';
import { OfferStatusBadge, OwnershipBadge, VerificationBadge } from './StatusBadge';

interface OfferCardProps {
  offer: Offer;
  locale: string;
  nowMs: number;
  isQueued: boolean;
  onAddToQueue: (offerId: string) => void;
  onOpenStore: (url: string) => void;
  t: TranslationCatalog;
  showBaseGameDetails?: boolean;
}

function renderBaseGameHint(offer: Offer, t: TranslationCatalog): string | null {
  if (offer.required_base_app_id === null) {
    return null;
  }
  if (offer.verification_status === 'BASE_GAME_MISSING' || offer.status === 'BASE_GAME_REQUIRED') {
    return formatMessage(t.dlcs.baseRequired, { appId: offer.required_base_app_id });
  }
  if (offer.ownership_status === 'UNKNOWN' && offer.verification_status === 'UNVERIFIED') {
    return t.dlcs.baseUnverified;
  }
  if (offer.verification_status === 'VERIFIED') {
    return t.dlcs.baseOwned;
  }
  return formatMessage(t.discover.baseGameId, { appId: offer.required_base_app_id });
}

export function OfferCard({
  offer,
  locale,
  nowMs,
  isQueued,
  onAddToQueue,
  onOpenStore,
  t,
  showBaseGameDetails = false,
}: OfferCardProps) {
  const countdown = formatCountdown(
    offer.expires_at,
    nowMs,
    t.discover.expiredLabel,
    t.discover.noExpiration,
    t.discover.expiresIn,
  );

  const canQueue =
    !isQueued &&
    offer.status !== 'CLAIMED' &&
    offer.status !== 'EXPIRED' &&
    offer.status !== 'ALREADY_OWNED' &&
    offer.status !== 'BASE_GAME_REQUIRED' &&
    offer.verification_status !== 'PRICE_MISMATCH' &&
    offer.category !== 'FREE_TO_PLAY';

  const baseHint = showBaseGameDetails ? renderBaseGameHint(offer, t) : null;

  return (
    <article className="offer-card">
      <CoverImage offer={offer} />
      <div className="offer-body">
        <div className="badge-row">
          <span className="badge">{t.categories[offer.category]}</span>
          <VerificationBadge status={offer.verification_status} t={t} />
          <OwnershipBadge ownership={offer.ownership_status} t={t} />
        </div>

        <h3 className="offer-title" title={offer.title}>
          {offer.title}
        </h3>

        <p className="offer-desc">{offer.description}</p>

        {baseHint ? (
          <div className="badge-row">
            <span
              className={
                offer.status === 'BASE_GAME_REQUIRED' ||
                offer.verification_status === 'BASE_GAME_MISSING'
                  ? 'badge badge-danger'
                  : 'badge'
              }
            >
              {baseHint}
            </span>
          </div>
        ) : null}

        <div className="price-row">
          <div className="price-group">
            {offer.original_price_cents !== null && offer.original_price_cents > 0 ? (
              <span className="price-strike">
                {formatMoneyCents(offer.original_price_cents, offer.currency, locale)}
              </span>
            ) : null}
            <span className="price-free">
              {offer.current_price_cents === 0
                ? formatMoneyCents(0, offer.currency, locale)
                : formatMoneyCents(offer.current_price_cents, offer.currency, locale)}
            </span>
          </div>
          <span className="mono-num kpi-meta">{countdown}</span>
        </div>

        <div className="badge-row">
          <OfferStatusBadge status={offer.status} t={t} />
          <span className="kpi-meta">{offer.source_provider}</span>
        </div>

        <div className="offer-actions">
          {offer.category !== 'FREE_TO_PLAY' ? (
            <button
              type="button"
              className="btn btn-primary"
              disabled={!canQueue}
              onClick={() => { onAddToQueue(offer.id); }}
            >
              <Icon name="queue" />
              <span>{isQueued ? t.discover.queued : t.discover.addToQueue}</span>
            </button>
          ) : null}
          <button
            type="button"
            className="btn"
            onClick={() => { onOpenStore(offer.store_url); }}
          >
            <Icon name="external" />
            <span>{t.discover.openStore}</span>
          </button>
        </div>
      </div>
    </article>
  );
}
