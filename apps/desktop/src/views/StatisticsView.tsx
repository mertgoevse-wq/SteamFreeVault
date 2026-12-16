import { EmptyState } from '../components/EmptyState';
import type { TranslationCatalog } from '../i18n';
import { formatMoneyCents } from '../lib/format';
import type { ClaimHistoryEntry, ProviderStat, VaultStatistics } from '../types/vault';

interface StatisticsViewProps {
  statistics: VaultStatistics;
  providers: ProviderStat[];
  history: ClaimHistoryEntry[];
  locale: string;
  onScanNow: () => void;
  t: TranslationCatalog;
}

export function StatisticsView({
  statistics,
  providers,
  history,
  locale,
  onScanNow,
  t,
}: StatisticsViewProps) {
  const claimAttempts = history.filter(
    (h) =>
      !h.is_simulated &&
      (h.status === 'CLAIMED' || h.status === 'FAILED' || h.status === 'UNVERIFIED'),
  );
  const claimSuccesses = claimAttempts.filter((h) => h.status === 'CLAIMED').length;
  const claimRate =
    claimAttempts.length > 0
      ? `${Math.round((claimSuccesses / claimAttempts.length) * 100)}%`
      : t.statistics.noRateData;

  const totalProviderSuccess = providers.reduce((sum, p) => sum + p.success_count, 0);
  const totalProviderErrors = providers.reduce((sum, p) => sum + p.error_count, 0);
  const totalProviderCalls = totalProviderSuccess + totalProviderErrors;
  const providerRate =
    totalProviderCalls > 0
      ? `${Math.round((totalProviderSuccess / totalProviderCalls) * 100)}%`
      : t.statistics.noRateData;

  const chartMonths = statistics.monthly.slice(-10);
  const maxBarValue = Math.max(
    1,
    ...chartMonths.map((m) => m.claimed_games + m.claimed_dlcs),
  );

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.statistics.heading}</h1>
          <p className="page-subtitle">{t.statistics.subtitle}</p>
        </div>
      </div>

      <div className="kpi-grid">
        <div className="kpi-card">
          <span className="kpi-label">{t.overview.kpiSavings}</span>
          <span className="kpi-value">
            {formatMoneyCents(
              statistics.verified_savings_cents,
              statistics.savings_currency,
              locale,
            )}
          </span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">{t.statistics.securedDlcs}</span>
          <span className="kpi-value">{statistics.claimed_dlcs}</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">{t.statistics.claimSuccessRate}</span>
          <span className="kpi-value">{claimRate}</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">{t.statistics.providerSuccessRate}</span>
          <span className="kpi-value">{providerRate}</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">{t.statistics.expiredCount}</span>
          <span className="kpi-value">{statistics.missed_expired}</span>
        </div>
      </div>

      <section className="surface-card">
        <div className="toolbar">
          <h2>{t.statistics.chartTitle}</h2>
          <div className="toolbar-group">
            <span className="badge badge-accent">{t.statistics.chartGamesLabel}</span>
            <span className="badge badge-success">{t.statistics.chartDlcsLabel}</span>
          </div>
        </div>

        {chartMonths.length === 0 ? (
          <EmptyState
            title={t.statistics.chartTitle}
            body={t.statistics.chartEmpty}
            actionLabel={t.nav.scanNow}
            onAction={onScanNow}
          />
        ) : (
          <div className="chart-wrap">
            <svg
              className="chart-svg"
              viewBox={`0 0 ${Math.max(420, chartMonths.length * 76)} 220`}
              role="img"
              aria-label={t.statistics.chartTitle}
            >
              {chartMonths.map((item, idx) => {
                const slotX = 24 + idx * 72;
                const gamesH = Math.round((item.claimed_games / maxBarValue) * 140);
                const dlcsH = Math.round((item.claimed_dlcs / maxBarValue) * 140);
                return (
                  <g key={item.month}>
                    <rect
                      x={slotX}
                      y={166 - gamesH}
                      width={20}
                      height={Math.max(2, gamesH)}
                      rx={3}
                      className="chart-bar-games"
                    />
                    <rect
                      x={slotX + 24}
                      y={166 - dlcsH}
                      width={20}
                      height={Math.max(2, dlcsH)}
                      rx={3}
                      className="chart-bar-dlcs"
                    />
                    <text x={slotX + 4} y={190} className="chart-axis-text">
                      {item.month}
                    </text>
                  </g>
                );
              })}
            </svg>
          </div>
        )}
      </section>

      <section className="surface-card">
        <h2>{t.statistics.yearlyTitle}</h2>
        {statistics.yearly.length === 0 ? (
          <p className="page-subtitle">{t.statistics.chartEmpty}</p>
        ) : (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>{t.statistics.yearCol}</th>
                  <th>{t.statistics.gamesCol}</th>
                  <th>{t.statistics.dlcsCol}</th>
                  <th>{t.statistics.expiredCol}</th>
                  <th>{t.statistics.savingsCol}</th>
                </tr>
              </thead>
              <tbody>
                {statistics.yearly.map((row) => (
                  <tr key={row.year}>
                    <td className="mono-num">{row.year}</td>
                    <td className="mono-num">{row.claimed_games}</td>
                    <td className="mono-num">{row.claimed_dlcs}</td>
                    <td className="mono-num">{row.expired_offers}</td>
                    <td className="mono-num">
                      {formatMoneyCents(row.savings_cents, statistics.savings_currency, locale)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
