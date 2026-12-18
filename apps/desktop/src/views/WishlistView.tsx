import { useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatMoneyCents } from '../lib/format';
import type { DealOffer } from '../types/aurora';

interface WishlistViewProps {
  deals: DealOffer[];
  locale: string;
  onOpenStore: (url: string) => void;
  t: TranslationCatalog;
}

export function WishlistView({ deals, locale, onOpenStore, t }: WishlistViewProps) {
  const wishlistItems = deals.filter((d) => d.isWishlist);
  const [targets, setTargets] = useState<Record<string, number>>(() => {
    const map: Record<string, number> = {};
    for (const d of wishlistItems) {
      map[d.id] = d.targetPriceMinor ?? d.currentPriceMinor;
    }
    return map;
  });

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.wishlist.heading}</h1>
          <p className="page-subtitle">{t.aurora.wishlist.subtitle}</p>
        </div>
      </div>

      <ViewStateBoundary state={wishlistItems.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {wishlistItems.map((item) => {
            const targetMinor = targets[item.id] ?? item.currentPriceMinor;
            const met = item.currentPriceMinor <= targetMinor;
            return (
              <div key={item.id} className="surface-card surface-card-compact">
                <div className="toolbar">
                  <div className="row-main">
                    <h3>{item.title}</h3>
                    <span className="kpi-meta">
                      {item.store.toUpperCase()} | {item.genres.join(', ')}
                    </span>
                  </div>
                  <div className="toolbar-group">
                    <span className={met ? 'badge badge-success' : 'badge badge-warning'}>
                      {met ? t.aurora.wishlist.targetMet : t.aurora.wishlist.aboveTarget}
                    </span>
                    <span className="mono-num">
                      {formatMoneyCents(item.currentPriceMinor, item.currency, locale)}
                    </span>
                    <span className="kpi-meta mono-num">
                      {t.aurora.wishlist.historicalLow}:{' '}
                      {formatMoneyCents(item.historicalLowMinor, item.currency, locale)}
                    </span>
                  </div>
                </div>
                <div className="toolbar">
                  <label className="toolbar-group">
                    <span className="kpi-meta">{t.aurora.wishlist.targetPrice} (cents)</span>
                    <input
                      type="number"
                      min={0}
                      step={50}
                      className="input mono-num"
                      value={targetMinor}
                      onChange={(e) => {
                        setTargets((curr) => ({ ...curr, [item.id]: Math.max(0, Number(e.target.value)) }));
                      }}
                    />
                  </label>
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => {
                      onOpenStore(item.storeUrl);
                    }}
                  >
                    <Icon name="external" />
                    <span>{t.discover.openStore}</span>
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
