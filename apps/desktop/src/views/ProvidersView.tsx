import { useEffect, useRef, useState } from 'react';
import { Icon } from '../components/Icon';
import { ProviderHealthBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { formatDateTime } from '../lib/format';
import { activateFocusTrap } from '../lib/keyboard';
import type { ProviderStat, ProviderTestResult } from '../types/vault';

interface ProvidersViewProps {
  providers: ProviderStat[];
  locale: string;
  onToggleProvider: (providerId: string, enabled: boolean) => void;
  onTestProvider: (providerId: string) => Promise<ProviderTestResult>;
  onSaveApiKey: (providerId: string, apiKey: string) => Promise<void>;
  t: TranslationCatalog;
}

export function ProvidersView({
  providers,
  locale,
  onToggleProvider,
  onTestProvider,
  onSaveApiKey,
  t,
}: ProvidersViewProps) {
  const [testingId, setTestingId] = useState<string | null>(null);
  const [testMessages, setTestMessages] = useState<Record<string, string>>({});
  const [keyModalTarget, setKeyModalTarget] = useState<{ id: string; label: string } | null>(null);
  const [apiKeyInput, setApiKeyInput] = useState('');
  const modalRef = useRef<HTMLFormElement | null>(null);

  useEffect(() => {
    const modal = modalRef.current;
    if (!modal) return;
    return activateFocusTrap(modal, {
      onEscape: () => { setKeyModalTarget(null); },
    });
  }, [keyModalTarget]);

  const handleTest = async (providerId: string) => {
    setTestingId(providerId);
    try {
      const result = await onTestProvider(providerId);
      const message = result.ok
        ? formatMessage(t.providers.testSuccess, {
            latency: result.latency_ms,
            message: result.message,
          })
        : formatMessage(t.providers.testFailed, { message: result.message });
      setTestMessages((prev) => ({ ...prev, [providerId]: message }));
    } finally {
      setTestingId(null);
    }
  };

  const handleSaveKey = async (event: React.SyntheticEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!keyModalTarget) return;
    await onSaveApiKey(keyModalTarget.id, apiKeyInput);
    setApiKeyInput('');
    setKeyModalTarget(null);
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.providers.heading}</h1>
          <p className="page-subtitle">{t.providers.subtitle}</p>
        </div>
        <button
          type="button"
          className="btn"
          onClick={() => { setKeyModalTarget({ id: 'steam_web_api', label: t.providers.steamKeyTitle }); }
          }
        >
          <Icon name="key" />
          <span>{t.providers.steamKeyTitle}</span>
        </button>
      </div>

      <div className="list-stack">
        {providers.map((provider) => {
          const isTesting = testingId === provider.provider_id;
          const statusMsg = testMessages[provider.provider_id];
          return (
            <section key={provider.provider_id} className="surface-card">
              <div className="toolbar">
                <div className="toolbar-group">
                  <h2>{provider.display_name}</h2>
                  <ProviderHealthBadge health={provider.health} t={t} />
                  <span className="badge">
                    {provider.enabled ? t.providers.enabledLabel : t.providers.disabledLabel}
                  </span>
                </div>
                <div className="toolbar-group">
                  <button
                    type="button"
                    className="btn"
                    onClick={() => { onToggleProvider(provider.provider_id, !provider.enabled); }}
                  >
                    {provider.enabled ? t.providers.disableAction : t.providers.enableAction}
                  </button>
                  <button
                    type="button"
                    className="btn"
                    disabled={isTesting}
                    onClick={() => void handleTest(provider.provider_id)}
                  >
                    <Icon name="scan" />
                    <span>{isTesting ? t.providers.testingAction : t.providers.testAction}</span>
                  </button>
                  {provider.requires_api_key ? (
                    <button
                      type="button"
                      className="btn btn-primary"
                      onClick={() => { setKeyModalTarget({
                          id: provider.provider_id,
                          label: provider.display_name,
                        }); }
                      }
                    >
                      <Icon name="key" />
                      <span>{t.providers.configureKeyAction}</span>
                    </button>
                  ) : null}
                </div>
              </div>

              <div className="tier-grid">
                <div className="tier-item">
                  <span className="tier-title">{t.providers.offersFoundLabel}</span>
                  <span className="tier-status mono-num">
                    {provider.configured ? provider.offers_found : t.providers.notConfiguredValue}
                  </span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.providers.successCountLabel}</span>
                  <span className="tier-status mono-num">
                    {provider.configured ? provider.success_count : t.providers.notConfiguredValue}
                  </span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.providers.errorCountLabel}</span>
                  <span className="tier-status mono-num">
                    {provider.configured ? provider.error_count : t.providers.notConfiguredValue}
                  </span>
                </div>
                <div className="tier-item">
                  <span className="tier-title">{t.providers.lastSuccessLabel}</span>
                  <span className="tier-status">
                    {provider.configured
                      ? formatDateTime(provider.last_success_at, locale, t.providers.neverLabel)
                      : t.providers.notConfiguredValue}
                  </span>
                </div>
              </div>

              <p className="kpi-meta">
                {t.providers.rateLimitLabel}: {provider.rate_limit_note}
              </p>

              {provider.last_error ? (
                <p className="kpi-meta">{provider.last_error}</p>
              ) : null}
              {statusMsg ? (
                <p className="kpi-meta" role="status">
                  {statusMsg}
                </p>
              ) : null}
            </section>
          );
        })}
      </div>

      {keyModalTarget ? (
        <div className="modal-overlay" role="dialog" aria-modal="true" aria-labelledby="key-modal-title">
          <form ref={modalRef} className="modal-panel" onSubmit={(e) => void handleSaveKey(e)}>
            <div className="toolbar">
              <h2 id="key-modal-title">{t.providers.keyModalTitle}</h2>
              <button
                type="button"
                className="btn btn-icon"
                aria-label={t.app.close}
                onClick={() => { setKeyModalTarget(null); }}
              >
                <Icon name="close" />
              </button>
            </div>
            <p className="page-subtitle">{t.providers.keyModalDescription}</p>
            <p className="kpi-meta">
              {t.providers.keyProviderLabel}: {keyModalTarget.label}
            </p>
            <label htmlFor="provider-api-key-input">{t.providers.keyInputLabel}</label>
            <input
              id="provider-api-key-input"
              type="password"
              className="input"
              autoComplete="off"
              value={apiKeyInput}
              onChange={(e) => { setApiKeyInput(e.target.value); }}
              placeholder={t.providers.keyPlaceholder}
            />
            <div className="toolbar-group">
              <button type="submit" className="btn btn-primary">
                <Icon name="lock" />
                <span>{t.providers.keySave}</span>
              </button>
              <button type="button" className="btn" onClick={() => { setKeyModalTarget(null); }}>
                {t.app.cancel}
              </button>
            </div>
          </form>
        </div>
      ) : null}
    </div>
  );
}
