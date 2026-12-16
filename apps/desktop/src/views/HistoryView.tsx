import { useState } from 'react';
import { EmptyState } from '../components/EmptyState';
import { Icon } from '../components/Icon';
import { OfferStatusBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { formatDateTime } from '../lib/format';
import type { ClaimHistoryEntry, ExportDataResult } from '../types/vault';

interface HistoryViewProps {
  entries: ClaimHistoryEntry[];
  includeSimulated: boolean;
  onToggleIncludeSimulated: (include: boolean) => void;
  onExport: (format: 'json' | 'csv') => Promise<ExportDataResult>;
  onScanNow: () => void;
  locale: string;
  t: TranslationCatalog;
}

export function HistoryView({
  entries,
  includeSimulated,
  onToggleIncludeSimulated,
  onExport,
  onScanNow,
  locale,
  t,
}: HistoryViewProps) {
  const [exportNotice, setExportNotice] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);

  const handleExport = async (format: 'json' | 'csv') => {
    setExporting(true);
    try {
      const result = await onExport(format);
      setExportNotice(
        formatMessage(t.history.exportDone, {
          count: result.record_count,
          format: result.format.toUpperCase(),
          path: result.file_path,
        }),
      );
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.history.heading}</h1>
          <p className="page-subtitle">{t.history.subtitle}</p>
        </div>
        <div className="page-actions">
          <button
            type="button"
            className="btn"
            disabled={exporting}
            onClick={() => void handleExport('json')}
          >
            <Icon name="json" />
            <span>{t.history.exportJson}</span>
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={exporting}
            onClick={() => void handleExport('csv')}
          >
            <Icon name="csv" />
            <span>{t.history.exportCsv}</span>
          </button>
        </div>
      </div>

      {exportNotice ? (
        <div className="notice-banner" role="status">
          <span>{exportNotice}</span>
        </div>
      ) : null}

      <div className="toolbar">
        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={includeSimulated}
            onChange={(e) => { onToggleIncludeSimulated(e.target.checked); }}
          />
          <span>{t.history.filterSimulatedOn}</span>
        </label>
      </div>

      {entries.length === 0 ? (
        <EmptyState
          title={t.history.emptyTitle}
          body={t.history.emptyBody}
          actionLabel={t.nav.scanNow}
          onAction={onScanNow}
        />
      ) : (
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t.history.colTime}</th>
                <th>{t.history.colTitle}</th>
                <th>{t.history.colCategory}</th>
                <th>{t.history.colStatus}</th>
                <th>{t.history.colProvider}</th>
                <th>{t.history.colReason}</th>
              </tr>
            </thead>
            <tbody>
              {entries.map((entry) => (
                <tr key={entry.id}>
                  <td className="mono-num">{formatDateTime(entry.recorded_at, locale, '')}</td>
                  <td>
                    <div className="toolbar-group">
                      <strong>{entry.title}</strong>
                      {entry.is_simulated ? (
                        <span className="badge badge-warning">{t.queue.simulatedBadge}</span>
                      ) : null}
                    </div>
                  </td>
                  <td>{t.categories[entry.category]}</td>
                  <td>
                    <OfferStatusBadge status={entry.status} t={t} />
                  </td>
                  <td>{entry.source_provider}</td>
                  <td>{entry.reason ?? '-'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
