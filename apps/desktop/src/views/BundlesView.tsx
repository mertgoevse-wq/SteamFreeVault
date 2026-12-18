import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatMoneyCents } from '../lib/format';
import type { BundleAnalysis } from '../types/aurora';

interface BundlesViewProps {
  bundles: BundleAnalysis[];
  locale: string;
  onOpenStore: (url: string) => void;
  t: TranslationCatalog;
}

export function BundlesView({ bundles, locale, onOpenStore, t }: BundlesViewProps) {
  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.bundles.heading}</h1>
          <p className="page-subtitle">{t.aurora.bundles.subtitle}</p>
        </div>
      </div>

      <ViewStateBoundary state={bundles.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="two-col-grid">
          {bundles.map((bundle) => (
            <article key={bundle.id} className="surface-card">
              <div className="toolbar">
                <div className="row-main">
                  <h2>{bundle.title}</h2>
                  <span className="kpi-meta">{bundle.store.toUpperCase()}</span>
                </div>
                <span className="kpi-value">
                  {formatMoneyCents(bundle.bundlePriceMinor, bundle.currency, locale)}
                </span>
              </div>

              <div className="tier-grid">
                <div className="tier-item">
                  <span className="tier-title">{t.aurora.bundles.ownedLabel}</span>
                  <span className="kpi-value">{bundle.ownedCount}</span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.aurora.bundles.missingLabel}</span>
                  <span className="kpi-value">{bundle.missingCount}</span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.aurora.bundles.effectivePerMissing}</span>
                  <span className="kpi-value">
                    {bundle.effectivePricePerMissingMinor !== null
                      ? formatMoneyCents(bundle.effectivePricePerMissingMinor, bundle.currency, locale)
                      : 'N/A'}
                  </span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.aurora.bundles.verifiableSavings}</span>
                  <span className="kpi-value">
                    {formatMoneyCents(bundle.verifiableSavingsMinor, bundle.currency, locale)}
                  </span>
                </div>
              </div>

              <div className="list-stack">
                {bundle.items.map((item) => (
                  <div key={item.id} className="list-row">
                    <span>{item.title}</span>
                    <div className="toolbar-group">
                      <span className="mono-num kpi-meta">
                        {formatMoneyCents(item.individualPriceMinor, item.currency, locale)}
                      </span>
                      <span className={item.owned ? 'badge badge-success' : 'badge badge-accent'}>
                        {item.owned ? t.aurora.bundles.ownedLabel : t.aurora.bundles.missingLabel}
                      </span>
                    </div>
                  </div>
                ))}
              </div>

              <button
                type="button"
                className="btn btn-primary"
                onClick={() => {
                  onOpenStore(bundle.url);
                }}
              >
                <Icon name="external" />
                <span>{t.discover.openStore}</span>
              </button>
            </article>
          ))}
        </div>

        <section className="surface-card">
          <h2>{t.aurora.bundles.compareTitle}</h2>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Bundle</th>
                  <th>Store</th>
                  <th>Owned / Missing</th>
                  <th>Bundle Price</th>
                  <th>{t.aurora.bundles.effectivePerMissing}</th>
                  <th>{t.aurora.bundles.verifiableSavings}</th>
                </tr>
              </thead>
              <tbody>
                {bundles.map((bundle) => (
                  <tr key={bundle.id}>
                    <td>{bundle.title}</td>
                    <td>{bundle.store.toUpperCase()}</td>
                    <td className="mono-num">
                      {bundle.ownedCount} / {bundle.missingCount}
                    </td>
                    <td className="mono-num">
                      {formatMoneyCents(bundle.bundlePriceMinor, bundle.currency, locale)}
                    </td>
                    <td className="mono-num">
                      {bundle.effectivePricePerMissingMinor !== null
                        ? formatMoneyCents(bundle.effectivePricePerMissingMinor, bundle.currency, locale)
                        : 'N/A'}
                    </td>
                    <td className="mono-num">
                      {formatMoneyCents(bundle.verifiableSavingsMinor, bundle.currency, locale)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      </ViewStateBoundary>
    </div>
  );
}
