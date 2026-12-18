import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatMoneyCents } from '../lib/format';
import type { DlcGuardianItem } from '../types/aurora';

interface DlcGuardianViewProps {
  items: DlcGuardianItem[];
  locale: string;
  t: TranslationCatalog;
}

export function DlcGuardianView({ items, locale, t }: DlcGuardianViewProps) {
  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.dlcGuardian.heading}</h1>
          <p className="page-subtitle">{t.aurora.dlcGuardian.subtitle}</p>
        </div>
      </div>

      <ViewStateBoundary state={items.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {items.map((item) => (
            <article key={item.id} className="surface-card">
              <div className="toolbar">
                <div className="row-main">
                  <h2>{item.title}</h2>
                  <span className="kpi-meta">
                    Base game: {item.baseGameTitle} (ID {item.baseGameId}) | Store:{' '}
                    {item.store.toUpperCase()} | {item.accountLabel}
                  </span>
                </div>
                <div className="badge-row">
                  <span className={item.baseGameOwned ? 'badge badge-success' : 'badge badge-danger'}>
                    {item.baseGameOwned ? 'Base game owned' : 'Base game missing'}
                  </span>
                  <span className={item.sameStoreMatch ? 'badge badge-success' : 'badge badge-warning'}>
                    {item.sameStoreMatch
                      ? t.aurora.dlcGuardian.sameStoreOk
                      : t.aurora.dlcGuardian.sameStoreMismatch}
                  </span>
                  <span className={item.sameAccountMatch ? 'badge badge-success' : 'badge badge-warning'}>
                    {item.sameAccountMatch ? 'Same account' : 'Account mismatch'}
                  </span>
                  {item.orphanAlert ? (
                    <span className="badge badge-danger">
                      <Icon name="shieldAlert" size={14} />
                      <span>{t.aurora.dlcGuardian.orphanAlert}</span>
                    </span>
                  ) : null}
                </div>
              </div>

              {item.editions.length > 0 ? (
                <div className="list-stack">
                  <h3>{t.aurora.dlcGuardian.editionTableTitle}</h3>
                  <div className="table-wrap">
                    <table className="data-table">
                      <thead>
                        <tr>
                          <th>Tier</th>
                          <th>Edition</th>
                          <th>Included items</th>
                          <th>Reference price</th>
                          <th>Verification</th>
                        </tr>
                      </thead>
                      <tbody>
                        {item.editions.map((ed) => (
                          <tr key={ed.id}>
                            <td>
                              <span className="badge">{ed.tier}</span>
                            </td>
                            <td>{ed.name}</td>
                            <td>{ed.includedItems.join(', ')}</td>
                            <td className="mono-num">
                              {formatMoneyCents(ed.priceMinor, ed.currency, locale)}
                            </td>
                            <td>
                              <span className={ed.verified ? 'badge badge-success' : 'badge badge-warning'}>
                                {ed.verified ? 'Verified' : 'Unverified'}
                              </span>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              ) : null}
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
