import { useState } from 'react';
import { Icon } from '../components/Icon';
import { ProviderHealthBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatDateTime } from '../lib/format';
import {
  ALL_STORE_CAPABILITIES,
  type StoreCapabilityKey,
  type StoreCapabilityState,
  type StoreDoctorProvider,
} from '../types/aurora';
import type { ProviderStat, ProviderTestResult } from '../types/vault';
import { ProvidersView } from './ProvidersView';

interface StoreDoctorViewProps {
  doctorProviders: StoreDoctorProvider[];
  legacyProviders: ProviderStat[];
  locale: string;
  onRecheckProvider: (providerId: string) => Promise<void>;
  onToggleProvider: (providerId: string, enabled: boolean) => void;
  onTestProvider: (providerId: string) => Promise<ProviderTestResult>;
  onSaveApiKey: (providerId: string, apiKey: string) => Promise<void>;
  t: TranslationCatalog;
}

const CAP_LABELS: Record<StoreCapabilityKey, string> = {
  offer_discovery: 'Discovery',
  library_import: 'Library',
  account_authentication: 'Auth',
  metadata: 'Metadata',
  price_history: 'Prices',
  wishlist: 'Wishlist',
  assisted_claim: 'Assisted',
  authorized_auto_claim: 'Auto-Claim',
  dlc_information: 'DLC',
  bundle_information: 'Bundles',
  ownership_verification: 'Ownership',
};

function capBadgeClass(state: StoreCapabilityState): string {
  switch (state) {
    case 'supported':
      return 'badge badge-success';
    case 'partial':
    case 'experimental':
    case 'requires_authorization':
      return 'badge badge-warning';
    case 'temporarily_unavailable':
    case 'unsupported':
      return 'badge badge-danger';
  }
}

export function StoreDoctorView({
  doctorProviders,
  legacyProviders,
  locale,
  onRecheckProvider,
  onToggleProvider,
  onTestProvider,
  onSaveApiKey,
  t,
}: StoreDoctorViewProps) {
  const [checkingId, setCheckingId] = useState<string | null>(null);

  const handleRecheck = async (id: string) => {
    setCheckingId(id);
    try {
      await onRecheckProvider(id);
    } finally {
      setCheckingId(null);
    }
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.storeDoctor.heading}</h1>
          <p className="page-subtitle">{t.aurora.storeDoctor.subtitle}</p>
        </div>
      </div>

      <section className="surface-card">
        <h2>{t.aurora.storeDoctor.capabilityMatrixTitle}</h2>
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>Provider ({doctorProviders.length})</th>
                <th>Health</th>
                {ALL_STORE_CAPABILITIES.map((cap) => (
                  <th key={cap}>{CAP_LABELS[cap]}</th>
                ))}
                <th>Check</th>
              </tr>
            </thead>
            <tbody>
              {doctorProviders.map((prov) => (
                <tr key={prov.id}>
                  <td>
                    <strong>{prov.displayName}</strong>
                    <div className="kpi-meta mono-num">
                      {prov.latencyMs !== null ? `${prov.latencyMs} ms` : 'N/A'} |{' '}
                      {formatDateTime(prov.lastCheckedAt, locale, 'Never')}
                    </div>
                    {prov.outageIsolated ? (
                      <span className="badge badge-warning">
                        {t.aurora.storeDoctor.outageIsolated}
                      </span>
                    ) : null}
                  </td>
                  <td>
                    <ProviderHealthBadge health={prov.health} t={t} />
                  </td>
                  {ALL_STORE_CAPABILITIES.map((cap) => {
                    const info = prov.capabilities[cap];
                    return (
                      <td key={cap} title={info.note}>
                        <span className={capBadgeClass(info.state)}>
                          {info.state === 'requires_authorization'
                            ? 'Auth'
                            : info.state === 'temporarily_unavailable'
                              ? 'Temp off'
                              : info.state}
                        </span>
                      </td>
                    );
                  })}
                  <td>
                    <button
                      type="button"
                      className="btn"
                      disabled={checkingId === prov.id}
                      onClick={() => void handleRecheck(prov.id)}
                    >
                      <Icon name="scan" size={14} />
                      <span>{t.aurora.storeDoctor.recheck}</span>
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <ProvidersView
        providers={legacyProviders}
        locale={locale}
        onToggleProvider={onToggleProvider}
        onTestProvider={onTestProvider}
        onSaveApiKey={onSaveApiKey}
        t={t}
      />
    </div>
  );
}
