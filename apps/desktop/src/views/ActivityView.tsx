import { useState } from 'react';
import type { TranslationCatalog } from '../i18n';
import type {
  ClaimHistoryEntry,
  ExportDataResult,
  ProviderStat,
  VaultStatistics,
} from '../types/vault';
import { HistoryView } from './HistoryView';
import { StatisticsView } from './StatisticsView';

interface ActivityViewProps {
  history: ClaimHistoryEntry[];
  statistics: VaultStatistics;
  providers: ProviderStat[];
  includeSimulated: boolean;
  onToggleIncludeSimulated: (flag: boolean) => void;
  onExport: (format: 'json' | 'csv') => Promise<ExportDataResult>;
  onScanNow: () => void;
  locale: string;
  t: TranslationCatalog;
}

export function ActivityView({
  history,
  statistics,
  providers,
  includeSimulated,
  onToggleIncludeSimulated,
  onExport,
  onScanNow,
  locale,
  t,
}: ActivityViewProps) {
  const [tab, setTab] = useState<'history' | 'statistics'>('history');

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.activity.heading}</h1>
          <p className="page-subtitle">{t.aurora.activity.subtitle}</p>
        </div>
        <div className="page-actions" role="tablist" aria-label="Activity tabs">
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'history'}
            className={tab === 'history' ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setTab('history');
            }}
          >
            {t.aurora.activity.tabHistory}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === 'statistics'}
            className={tab === 'statistics' ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setTab('statistics');
            }}
          >
            {t.aurora.activity.tabStatistics}
          </button>
        </div>
      </div>

      {tab === 'history' ? (
        <HistoryView
          entries={history}
          includeSimulated={includeSimulated}
          onToggleIncludeSimulated={onToggleIncludeSimulated}
          onExport={onExport}
          onScanNow={onScanNow}
          locale={locale}
          t={t}
        />
      ) : (
        <StatisticsView
          statistics={statistics}
          providers={providers}
          history={history}
          locale={locale}
          onScanNow={onScanNow}
          t={t}
        />
      )}
    </div>
  );
}
