import { useState } from 'react';
import { Icon } from '../components/Icon';
import { OfferStatusBadge, VerificationBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatDateTime, formatMoneyCents } from '../lib/format';
import type { ClaimEvidenceRecord, SentinelSafetyCheck } from '../types/aurora';
import type { ClaimQueueItem } from '../types/vault';
import { ClaimQueueView } from './ClaimQueueView';

interface ClaimSentinelViewProps {
  checks: SentinelSafetyCheck[];
  evidence: ClaimEvidenceRecord[];
  queueItems: ClaimQueueItem[];
  locale: string;
  onRunDryRun: (offerId: string) => Promise<void>;
  onTogglePause: (paused: boolean) => void;
  onAdvanceClaim: (offerId: string) => void;
  onVerifyClaim: (offerId: string, confirmed: boolean) => void;
  onOpenRadar: () => void;
  t: TranslationCatalog;
}

export function ClaimSentinelView({
  checks,
  evidence,
  queueItems,
  locale,
  onRunDryRun,
  onTogglePause,
  onAdvanceClaim,
  onVerifyClaim,
  onOpenRadar,
  t,
}: ClaimSentinelViewProps) {
  const [dryRunTarget, setDryRunTarget] = useState(queueItems[0]?.offer_id ?? 'gp-9001');
  const [dryRunStatus, setDryRunStatus] = useState<string | null>(null);

  const handleDryRun = async () => {
    await onRunDryRun(dryRunTarget);
    setDryRunStatus(`Dry-run validation recorded in Claim Evidence History for ${dryRunTarget}.`);
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.sentinel.heading}</h1>
          <p className="page-subtitle">{t.aurora.sentinel.subtitle}</p>
        </div>
        <div className="page-actions">
          <span className="badge badge-danger mono-num">
            <Icon name="lock" size={14} />
            <span>{t.aurora.sentinel.autoClaimBadge}</span>
          </span>
          <select
            aria-label="Dry run target offer"
            className="select"
            value={dryRunTarget}
            onChange={(e) => {
              setDryRunTarget(e.target.value);
            }}
          >
            <option value="gp-9001">Orbital Vault (gp-9001)</option>
            {queueItems.map((q) => (
              <option key={q.offer_id} value={q.offer_id}>
                {q.title} ({q.offer_id})
              </option>
            ))}
          </select>
          <button type="button" className="btn btn-primary" onClick={() => void handleDryRun()}>
            <Icon name="shieldCheck" />
            <span>{t.aurora.sentinel.dryRunButton}</span>
          </button>
        </div>
      </div>

      {dryRunStatus ? (
        <p className="kpi-meta" role="status">
          {dryRunStatus}
        </p>
      ) : null}

      <section className="surface-card">
        <h2>{t.aurora.sentinel.checksTitle}</h2>
        <div className="tier-grid">
          {checks.map((chk) => (
            <div key={chk.id} className="tier-item">
              <div className="toolbar">
                <span className="tier-title mono-num">
                  {chk.index}. {chk.name}
                </span>
                <span className={chk.passed ? 'badge badge-success' : 'badge badge-danger'}>
                  {chk.passed ? 'Pass' : 'Blocked'}
                </span>
              </div>
              <span className="kpi-meta">{chk.detail}</span>
            </div>
          ))}
        </div>
      </section>

      <ClaimQueueView
        items={queueItems}
        onTogglePause={onTogglePause}
        onAdvanceClaim={onAdvanceClaim}
        onVerifyClaim={onVerifyClaim}
        onOpenDiscover={onOpenRadar}
        t={t}
      />

      <section className="surface-card">
        <h2>{t.aurora.sentinel.evidenceTitle}</h2>
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>Time</th>
                <th>Offer</th>
                <th>Store / Account</th>
                <th>Verified Price</th>
                <th>Mode / Decision</th>
                <th>Result</th>
              </tr>
            </thead>
            <tbody>
              {evidence.map((rec) => (
                <tr key={rec.id}>
                  <td className="mono-num">{formatDateTime(rec.validatedAt, locale, '')}</td>
                  <td>
                    <strong>{rec.title}</strong>
                    <div className="kpi-meta">{rec.sourceProvider}</div>
                  </td>
                  <td>
                    {rec.storeId.toUpperCase()} | {rec.accountLabel}
                  </td>
                  <td>
                    <div className="badge-row">
                      <span className="mono-num">
                        {formatMoneyCents(rec.verifiedPriceMinor, rec.currency, locale)}
                      </span>
                      <VerificationBadge status={rec.priceStatus} t={t} />
                    </div>
                  </td>
                  <td className="mono-num">
                    {rec.claimMode} / {rec.userDecision}
                  </td>
                  <td>
                    <OfferStatusBadge status={rec.actionResult} t={t} />
                    {rec.errorReason ? <div className="kpi-meta">{rec.errorReason}</div> : null}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}
