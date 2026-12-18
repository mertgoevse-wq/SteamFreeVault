import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import type { VaultDoctorCheck } from '../types/aurora';

interface VaultDoctorViewProps {
  checks: VaultDoctorCheck[];
  onApplyFix: (checkId: string, undo?: boolean) => Promise<void>;
  t: TranslationCatalog;
}

export function VaultDoctorView({ checks, onApplyFix, t }: VaultDoctorViewProps) {
  const healthyCount = checks.filter((c) => c.status === 'healthy').length;
  const attentionCount = checks.filter((c) => c.status === 'attention').length;
  const actionCount = checks.filter((c) => c.status === 'action_needed').length;

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.doctor.heading}</h1>
          <p className="page-subtitle">{t.aurora.doctor.subtitle}</p>
        </div>
      </div>

      <div className="notice-banner">
        <div className="notice-copy">
          <strong>Factual diagnostics only</strong>
          <span>{t.aurora.doctor.noPercentNotice}</span>
        </div>
      </div>

      <section className="kpi-grid">
        <div className="kpi-card">
          <span className="kpi-label">Healthy checks</span>
          <span className="kpi-value">{healthyCount}</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Attention findings</span>
          <span className="kpi-value">{attentionCount}</span>
        </div>
        <div className="kpi-card">
          <span className="kpi-label">Action needed</span>
          <span className="kpi-value">{actionCount}</span>
        </div>
      </section>

      <ViewStateBoundary state={checks.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {checks.map((check) => (
            <article key={check.id} className="surface-card surface-card-compact">
              <div className="toolbar">
                <div className="row-main">
                  <h3>{check.title}</h3>
                  <span className="kpi-meta">{check.summary}</span>
                </div>
                <div className="toolbar-group">
                  <span className="badge mono-num">{check.findingCount} findings</span>
                  <span
                    className={
                      check.status === 'healthy'
                        ? 'badge badge-success'
                        : check.status === 'action_needed'
                          ? 'badge badge-danger'
                          : 'badge badge-warning'
                    }
                  >
                    {check.status.replace('_', ' ')}
                  </span>
                  {check.actionableFixLabel ? (
                    check.fixed && check.reversible ? (
                      <button
                        type="button"
                        className="btn"
                        onClick={() => void onApplyFix(check.id, true)}
                      >
                        <Icon name="undo" size={14} />
                        <span>{t.aurora.doctor.undoFix}</span>
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="btn btn-primary"
                        onClick={() => void onApplyFix(check.id, false)}
                      >
                        <span>{check.actionableFixLabel}</span>
                      </button>
                    )
                  ) : null}
                </div>
              </div>
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
