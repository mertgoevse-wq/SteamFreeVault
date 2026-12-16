import { EmptyState } from '../components/EmptyState';
import { Icon } from '../components/Icon';
import { VerificationBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { formatDateTime, formatMoneyCents } from '../lib/format';
import type { AuthCapabilities, LibraryEntry } from '../types/vault';

interface LibraryViewProps {
  entries: LibraryEntry[];
  capabilities: AuthCapabilities;
  locale: string;
  onOpenStore: (url: string) => void;
  onOpenDiscover: () => void;
  t: TranslationCatalog;
}

export function LibraryView({
  entries,
  capabilities,
  locale,
  onOpenStore,
  onOpenDiscover,
  t,
}: LibraryViewProps) {
  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.library.heading}</h1>
          <p className="page-subtitle">{t.library.subtitle}</p>
        </div>
      </div>

      <div className="notice-banner">
        <div className="notice-copy">
          <div className="toolbar-group">
            <Icon name="info" />
            <span>{t.library.trackingNote}</span>
          </div>
          <span className="kpi-meta">
            {capabilities.library_sync_available
              ? t.library.verifiedViaApi
              : t.library.localConfirmation}
          </span>
        </div>
      </div>

      {entries.length === 0 ? (
        <EmptyState
          title={t.library.emptyTitle}
          body={t.library.emptyBody}
          actionLabel={t.overview.openDiscover}
          onAction={onOpenDiscover}
        />
      ) : (
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>{t.discover.tableOffer}</th>
                <th>{t.discover.tableCategory}</th>
                <th>{t.statistics.savingsCol}</th>
                <th>{t.discover.tableVerification}</th>
                <th>{t.history.colTime}</th>
                <th>{t.discover.tableActions}</th>
              </tr>
            </thead>
            <tbody>
              {entries.map((entry) => (
                <tr key={entry.offer_id}>
                  <td>
                    <div className="row-main">
                      <strong>{entry.title}</strong>
                      <span className="kpi-meta">
                        {entry.steam_app_id !== null ? `AppID ${entry.steam_app_id}` : entry.source_provider}
                      </span>
                    </div>
                  </td>
                  <td>{t.categories[entry.category]}</td>
                  <td className="mono-num">
                    {entry.original_price_cents !== null
                      ? formatMoneyCents(entry.original_price_cents, entry.currency, locale)
                      : '0.00'}
                  </td>
                  <td>
                    <div className="badge-row">
                      <VerificationBadge status={entry.verification_status} t={t} />
                      <span className="badge">
                        {capabilities.library_sync_available && entry.ownership_status === 'OWNED'
                          ? t.library.verifiedViaApi
                          : t.library.localConfirmation}
                      </span>
                    </div>
                  </td>
                  <td className="mono-num">
                    {formatMessage(t.library.claimedOn, {
                      date: formatDateTime(entry.claimed_at, locale, ''),
                    })}
                  </td>
                  <td>
                    <button
                      type="button"
                      className="btn"
                      onClick={() => { onOpenStore(entry.store_url); }}
                    >
                      <Icon name="external" />
                      <span>{t.discover.openStore}</span>
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
