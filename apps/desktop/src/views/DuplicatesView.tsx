import { useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import type { DuplicateFinding, DuplicateWarningState } from '../types/aurora';

interface DuplicatesViewProps {
  findings: DuplicateFinding[];
  onToggleDismiss: (id: string) => void;
  t: TranslationCatalog;
}

const WARNING_LABELS: Record<DuplicateWarningState, string> = {
  exact_multi_store: 'Exact multi-store duplicate',
  same_store_multi_account: 'Same store, multiple accounts',
  base_plus_deluxe: 'Base + Deluxe overlap',
  subscription_vs_owned: 'Subscription vs permanent',
  free_promo_already_owned: 'Free promo already owned',
  dlc_overlap: 'DLC overlap with edition',
  edition_upgrade_available: 'Edition upgrade available',
};

const ALL_STATES = Object.keys(WARNING_LABELS) as DuplicateWarningState[];

export function DuplicatesView({ findings, onToggleDismiss, t }: DuplicatesViewProps) {
  const [stateFilter, setStateFilter] = useState<DuplicateWarningState | 'all'>('all');

  const visible = findings.filter(
    (item) => stateFilter === 'all' || item.state === stateFilter,
  );

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.duplicates.heading}</h1>
          <p className="page-subtitle">{t.aurora.duplicates.subtitle}</p>
        </div>
      </div>

      <div className="notice-banner">
        <div className="notice-copy">
          <div className="toolbar-group">
            <Icon name="shieldCheck" />
            <strong>Zero auto-delete guarantee</strong>
          </div>
          <span>{t.aurora.duplicates.noAutoDeleteNotice}</span>
        </div>
      </div>

      <div className="filter-bar">
        <button
          type="button"
          className={stateFilter === 'all' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          onClick={() => {
            setStateFilter('all');
          }}
        >
          All ({findings.length})
        </button>
        {ALL_STATES.map((st) => (
          <button
            key={st}
            type="button"
            className={stateFilter === st ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setStateFilter(st);
            }}
          >
            {WARNING_LABELS[st]}
          </button>
        ))}
      </div>

      <ViewStateBoundary state={visible.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {visible.map((finding) => (
            <article key={finding.id} className="surface-card surface-card-compact">
              <div className="toolbar">
                <div className="row-main">
                  <h3>{finding.canonicalTitle}</h3>
                  <span className="kpi-meta">
                    Stores: {finding.stores.map((s) => s.toUpperCase()).join(', ')} | Accounts:{' '}
                    {finding.accounts.join(', ')}
                  </span>
                </div>
                <div className="toolbar-group">
                  <span className="badge badge-warning">{WARNING_LABELS[finding.state]}</span>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      onToggleDismiss(finding.id);
                    }}
                  >
                    {finding.dismissed
                      ? t.aurora.duplicates.restoreFinding
                      : t.aurora.duplicates.dismissFinding}
                  </button>
                </div>
              </div>
              <p className="kpi-meta">Editions: {finding.editions.join(' | ')}</p>
              <p className="page-subtitle">{finding.recommendation}</p>
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
