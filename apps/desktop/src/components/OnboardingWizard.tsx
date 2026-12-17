import { useEffect, useRef, useState } from 'react';
import onboardingBackdrop from '../assets/onboarding-backdrop.webp';
import { Icon } from '../components/Icon';
import { ProviderHealthBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { formatIntervalLabel } from '../lib/format';
import { activateFocusTrap } from '../lib/keyboard';
import {
  ALL_NOTIFICATION_CATEGORIES,
  ALL_OFFER_CATEGORIES,
  SCAN_INTERVAL_OPTIONS,
  type AppSettings,
  type AuthCapabilities,
  type NotificationCategory,
  type OfferCategory,
  type ProviderStat,
  type ScanSummary,
} from '../types/vault';

interface OnboardingWizardProps {
  settings: AppSettings;
  capabilities: AuthCapabilities;
  providers: ProviderStat[];
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  onStartSteamLogin: () => Promise<void>;
  onTestProvider: (providerId: string) => Promise<void>;
  onRunFirstScan: () => Promise<ScanSummary>;
  onFinish: () => Promise<void>;
  onClose: () => void;
  t: TranslationCatalog;
}

const TOTAL_STEPS = 12;

export function OnboardingWizard({
  settings,
  capabilities,
  providers,
  onUpdateSettings,
  onStartSteamLogin,
  onTestProvider,
  onRunFirstScan,
  onFinish,
  onClose,
  t,
}: OnboardingWizardProps) {
  const [step, setStep] = useState(1);
  const [scanResult, setScanResult] = useState<ScanSummary | null>(null);
  const [scanning, setScanning] = useState(false);
  const panelRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const panel = panelRef.current;
    if (!panel) {
      return;
    }
    return activateFocusTrap(panel, {
      onEscape: settings.onboarding_completed ? onClose : undefined,
    });
  }, [settings.onboarding_completed, onClose]);

  const toggleCategory = (cat: OfferCategory) => {
    const exists = settings.enabled_categories.includes(cat);
    const next = exists
      ? settings.enabled_categories.filter((c) => c !== cat)
      : [...settings.enabled_categories, cat];
    void onUpdateSettings({ ...settings, enabled_categories: next });
  };

  const toggleNotification = (cat: NotificationCategory) => {
    const exists = settings.enabled_notifications.includes(cat);
    const next = exists
      ? settings.enabled_notifications.filter((c) => c !== cat)
      : [...settings.enabled_notifications, cat];
    void onUpdateSettings({ ...settings, enabled_notifications: next });
  };

  const titles: Record<number, string> = {
    1: t.wizard.step1Title,
    2: t.wizard.step2Title,
    3: t.wizard.step3Title,
    4: t.wizard.step4Title,
    5: t.wizard.step5Title,
    6: t.wizard.step6Title,
    7: t.wizard.step7Title,
    8: t.wizard.step8Title,
    9: t.wizard.step9Title,
    10: t.wizard.step10Title,
    11: t.wizard.step11Title,
    12: t.wizard.step12Title,
  };

  const bodies: Record<number, string> = {
    1: t.wizard.step1Body,
    2: t.wizard.step2Body,
    3: t.wizard.step3Body,
    4: t.wizard.step4Body,
    5: t.wizard.step5Body,
    6: t.wizard.step6Body,
    7: t.wizard.step7Body,
    8: t.wizard.step8Body,
    9: t.wizard.step9Body,
    10: t.wizard.step10Body,
    11: t.wizard.step11Body,
    12: t.wizard.step12Body,
  };

  const handleFirstScan = async () => {
    setScanning(true);
    try {
      const result = await onRunFirstScan();
      setScanResult(result);
    } finally {
      setScanning(false);
    }
  };

  return (
    <div className="modal-overlay" role="dialog" aria-modal="true" aria-labelledby="wizard-title">
      <div className="modal-panel" ref={panelRef}>
        <div className="toolbar">
          <span className="badge mono-num">
            {formatMessage(t.wizard.progressLabel, { current: step, total: TOTAL_STEPS })}
          </span>
          {settings.onboarding_completed ? (
            <button
              type="button"
              className="btn btn-icon"
              aria-label={t.app.close}
              onClick={onClose}
            >
              <Icon name="close" />
            </button>
          ) : null}
        </div>

        {step === 1 ? (
          <img
            src={onboardingBackdrop}
            alt={t.wizard.step1Title}
            width={640}
            height={240}
            className="wizard-banner"
          />
        ) : null}

        <h2 id="wizard-title">{titles[step]}</h2>
        <p className="page-subtitle">{bodies[step]}</p>

        {step === 3 ? (
          <div className="list-stack">
            <div className="list-row">
              <span>
                {capabilities.identity_verified
                  ? formatMessage(t.overview.capabilityVerifiedAs, {
                      name: capabilities.persona_name ?? capabilities.steam_id64 ?? 'Steam',
                    })
                  : t.overview.capabilityNotSignedIn}
              </span>
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => void onStartSteamLogin()}
              >
                {t.settings.steamSignIn}
              </button>
            </div>
          </div>
        ) : null}

        {step === 5 ? (
          <div className="checkbox-grid">
            {ALL_OFFER_CATEGORIES.slice(0, 6).map((cat) => (
              <label key={cat} className="checkbox-label">
                <input
                  type="checkbox"
                  checked={settings.enabled_categories.includes(cat)}
                  onChange={() => { toggleCategory(cat); }}
                />
                <span>{t.categories[cat]}</span>
              </label>
            ))}
          </div>
        ) : null}

        {step === 6 ? (
          <div className="settings-row">
            <label htmlFor="wizard-interval">{t.settings.secScanInterval}</label>
            <select
              id="wizard-interval"
              className="select"
              value={settings.scan_interval_minutes}
              onChange={(e) =>
                void onUpdateSettings({
                  ...settings,
                  scan_interval_minutes: Number(e.target.value),
                })
              }
            >
              {SCAN_INTERVAL_OPTIONS.map((minutes) => (
                <option key={minutes} value={minutes}>
                  {formatIntervalLabel(
                    minutes,
                    t.settings.intervalMinutes,
                    t.settings.intervalHours,
                  )}
                </option>
              ))}
            </select>
          </div>
        ) : null}

        {step === 7 ? (
          <div className="list-stack">
            <label className="checkbox-label">
              <input
                type="radio"
                name="wizard_mode"
                checked={settings.operating_mode === 'MONITORING'}
                onChange={() => void onUpdateSettings({ ...settings, operating_mode: 'MONITORING' })}
              />
              <span>{t.settings.modeMonitoringTitle}</span>
            </label>
            <label className="checkbox-label">
              <input
                type="radio"
                name="wizard_mode"
                checked={settings.operating_mode === 'ASSISTED_CLAIM'}
                onChange={() =>
                  void onUpdateSettings({ ...settings, operating_mode: 'ASSISTED_CLAIM' })
                }
              />
              <span>{t.settings.modeAssistedTitle}</span>
            </label>
            <label className="checkbox-label" aria-disabled="true">
              <input type="radio" name="wizard_mode" disabled checked={false} readOnly />
              <span>{t.settings.modeAutoTitle}</span>
            </label>
          </div>
        ) : null}

        {step === 8 ? (
          <div className="list-stack">
            <label className="checkbox-label">
              <input
                type="checkbox"
                checked={settings.autostart_enabled}
                onChange={(e) =>
                  void onUpdateSettings({ ...settings, autostart_enabled: e.target.checked })
                }
              />
              <span>{t.settings.autostartDesc}</span>
            </label>
            <label className="checkbox-label">
              <input
                type="checkbox"
                checked={settings.background_mode_enabled}
                onChange={(e) =>
                  void onUpdateSettings({ ...settings, background_mode_enabled: e.target.checked })
                }
              />
              <span>{t.settings.backgroundTrayDesc}</span>
            </label>
          </div>
        ) : null}

        {step === 9 ? (
          <div className="checkbox-grid">
            {ALL_NOTIFICATION_CATEGORIES.slice(0, 6).map((cat) => (
              <label key={cat} className="checkbox-label">
                <input
                  type="checkbox"
                  checked={settings.enabled_notifications.includes(cat)}
                  onChange={() => { toggleNotification(cat); }}
                />
                <span>{t.notifications[cat]}</span>
              </label>
            ))}
          </div>
        ) : null}

        {step === 10 ? (
          <div className="list-stack">
            {providers.map((p) => (
              <div key={p.provider_id} className="list-row">
                <div className="toolbar-group">
                  <strong>{p.display_name}</strong>
                  <ProviderHealthBadge health={p.health} t={t} />
                </div>
                <button
                  type="button"
                  className="btn"
                  onClick={() => void onTestProvider(p.provider_id)}
                >
                  {t.providers.testAction}
                </button>
              </div>
            ))}
          </div>
        ) : null}

        {step === 11 ? (
          <div className="list-stack">
            <button
              type="button"
              className="btn btn-primary"
              disabled={scanning}
              onClick={() => void handleFirstScan()}
            >
              <Icon name="scan" />
              <span>{scanning ? t.nav.scanning : t.nav.scanNow}</span>
            </button>
            {scanResult ? (
              <p className="kpi-meta mono-num">
                {formatMessage(t.wizard.scanSummary, {
                  providers: scanResult.providers_succeeded,
                  offers: scanResult.total_fetched,
                })}
              </p>
            ) : null}
          </div>
        ) : null}

        <div className="toolbar">
          <button
            type="button"
            className="btn"
            disabled={step === 1}
            onClick={() => { setStep((s) => Math.max(1, s - 1)); }}
          >
            {t.wizard.back}
          </button>
          <div className="toolbar-group">
            {step < TOTAL_STEPS ? (
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => { setStep((s) => Math.min(TOTAL_STEPS, s + 1)); }}
              >
                {t.wizard.next}
              </button>
            ) : (
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => void onFinish()}
              >
                {t.wizard.finish}
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
