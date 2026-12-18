import { useEffect, useRef, useState } from 'react';
import onboardingBackdrop from '../assets/onboarding-backdrop.webp';
import { Icon } from '../components/Icon';
import { ProviderHealthBadge } from '../components/StatusBadge';
import type { TranslationCatalog } from '../i18n';
import { formatMessage, listSupportedLocales } from '../i18n';
import { activateFocusTrap } from '../lib/keyboard';
import type { AuroraStoreId, AuroraUiPreferences, HardwareProfile } from '../types/aurora';
import {
  ALL_NOTIFICATION_CATEGORIES,
  type AppSettings,
  type AuthCapabilities,
  type NotificationCategory,
  type ProviderStat,
  type ScanSummary,
  type ThemePreference,
} from '../types/vault';

interface OnboardingWizardProps {
  settings: AppSettings;
  capabilities: AuthCapabilities;
  providers: ProviderStat[];
  auroraPrefs: AuroraUiPreferences;
  hardwareProfiles: HardwareProfile[];
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  onUpdateAuroraPrefs: (next: AuroraUiPreferences) => void;
  onStartSteamLogin: () => Promise<void>;
  onTestProvider: (providerId: string) => Promise<void>;
  onRunFirstScan: () => Promise<ScanSummary>;
  onFinish: (offline?: boolean) => Promise<void>;
  onClose: () => void;
  t: TranslationCatalog;
}

const TOTAL_STEPS = 10;

const STORE_CHOICES: ReadonlyArray<{ id: AuroraStoreId; label: string }> = [
  { id: 'steam', label: 'Steam' },
  { id: 'epic', label: 'Epic Games Store' },
  { id: 'gog', label: 'GOG' },
  { id: 'amazon_gaming', label: 'Amazon Prime Gaming' },
  { id: 'itch_io', label: 'itch.io' },
  { id: 'indiegala', label: 'IndieGala' },
];

const INTEREST_CHOICES = [
  'Strategy',
  'RPG',
  'Indie',
  'Puzzle',
  'Simulation',
  'Sci-Fi',
  'Action',
  'Co-op',
] as const;

const THEME_CHOICES: readonly ThemePreference[] = [
  'dark',
  'light',
  'midnight',
  'forest',
  'ember',
  'slate',
  'sand',
  'nightshade',
];

export function OnboardingWizard({
  settings,
  capabilities,
  providers,
  auroraPrefs,
  hardwareProfiles,
  onUpdateSettings,
  onUpdateAuroraPrefs,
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
    if (!panel) return;
    return activateFocusTrap(panel, {
      onEscape: settings.onboarding_completed ? onClose : undefined,
    });
  }, [settings.onboarding_completed, onClose]);

  const toggleStore = (store: AuroraStoreId) => {
    const exists = auroraPrefs.selectedStores.includes(store);
    const nextStores = exists
      ? auroraPrefs.selectedStores.filter((s) => s !== store)
      : [...auroraPrefs.selectedStores, store];
    onUpdateAuroraPrefs({ ...auroraPrefs, selectedStores: nextStores });
  };

  const toggleInterest = (genre: string) => {
    const exists = auroraPrefs.userInterests.includes(genre);
    const nextInterests = exists
      ? auroraPrefs.userInterests.filter((g) => g !== genre)
      : [...auroraPrefs.userInterests, genre];
    onUpdateAuroraPrefs({ ...auroraPrefs, userInterests: nextInterests });
  };

  const toggleNotification = (cat: NotificationCategory) => {
    const exists = settings.enabled_notifications.includes(cat);
    const next = exists
      ? settings.enabled_notifications.filter((c) => c !== cat)
      : [...settings.enabled_notifications, cat];
    void onUpdateSettings({ ...settings, enabled_notifications: next });
  };

  const titles: Record<number, string> = {
    1: t.aurora.onboarding10.step1Title,
    2: t.aurora.onboarding10.step2Title,
    3: t.aurora.onboarding10.step3Title,
    4: t.aurora.onboarding10.step4Title,
    5: t.aurora.onboarding10.step5Title,
    6: t.aurora.onboarding10.step6Title,
    7: t.aurora.onboarding10.step7Title,
    8: t.aurora.onboarding10.step8Title,
    9: t.aurora.onboarding10.step9Title,
    10: t.aurora.onboarding10.step10Title,
  };

  const bodies: Record<number, string> = {
    1: t.aurora.onboarding10.step1Body,
    2: t.aurora.onboarding10.step2Body,
    3: t.aurora.onboarding10.step3Body,
    4: t.aurora.onboarding10.step4Body,
    5: t.aurora.onboarding10.step5Body,
    6: t.aurora.onboarding10.step6Body,
    7: t.aurora.onboarding10.step7Body,
    8: t.aurora.onboarding10.step8Body,
    9: t.aurora.onboarding10.step9Body,
    10: t.aurora.onboarding10.step10Body,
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
          <div className="toolbar-group">
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() => void onFinish(true)}
            >
              {t.aurora.onboarding10.startOffline}
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() => void onFinish(false)}
            >
              {t.aurora.onboarding10.skipAll}
            </button>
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
        </div>

        {step === 1 ? (
          <img
            src={onboardingBackdrop}
            alt={t.aurora.onboarding10.step1Title}
            width={640}
            height={240}
            className="wizard-banner"
          />
        ) : null}

        <h2 id="wizard-title">{titles[step]}</h2>
        <p className="page-subtitle">{bodies[step]}</p>

        {step === 2 ? (
          <div className="list-stack">
            <div className="settings-row">
              <label htmlFor="wizard-lang">{t.settings.secLanguage}</label>
              <select
                id="wizard-lang"
                className="select"
                value={settings.language}
                onChange={(e) => void onUpdateSettings({ ...settings, language: e.target.value })}
              >
                {listSupportedLocales().map((loc) => (
                  <option key={loc.code} value={loc.code}>
                    {loc.label}
                  </option>
                ))}
              </select>
            </div>
            <div className="theme-grid">
              {THEME_CHOICES.map((theme) => (
                <button
                  key={theme}
                  type="button"
                  className={settings.theme === theme ? 'theme-option is-active' : 'theme-option'}
                  aria-pressed={settings.theme === theme}
                  onClick={() => void onUpdateSettings({ ...settings, theme })}
                >
                  <span className="theme-swatch" data-swatch={theme} aria-hidden="true" />
                  <span className="theme-option-label">{theme}</span>
                </button>
              ))}
            </div>
          </div>
        ) : null}

        {step === 3 ? (
          <div className="tier-grid">
            <div className="tier-item">
              <span className="tier-title">SQLite local vault</span>
              <span className="tier-status">Zero telemetry, zero cloud lock-in</span>
            </div>
            <div className="tier-item">
              <span className="tier-title">OS Keyring</span>
              <span className="tier-status">{capabilities.storage_backend}</span>
            </div>
          </div>
        ) : null}

        {step === 4 ? (
          <div className="checkbox-grid">
            {STORE_CHOICES.map((store) => (
              <label key={store.id} className="checkbox-label">
                <input
                  type="checkbox"
                  checked={auroraPrefs.selectedStores.includes(store.id)}
                  onChange={() => {
                    toggleStore(store.id);
                  }}
                />
                <span>{store.label}</span>
              </label>
            ))}
          </div>
        ) : null}

        {step === 5 ? (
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

        {step === 6 ? (
          <div className="list-stack">
            <div className="list-row">
              <div className="row-main">
                <strong>Steam Web API and Manual JSON Import</strong>
                <span className="kpi-meta">
                  Import Epic, GOG, itch.io, or local collections anytime in Vault Passport.
                </span>
              </div>
              <span className="badge">Optional</span>
            </div>
          </div>
        ) : null}

        {step === 7 ? (
          <div className="list-stack">
            {hardwareProfiles.map((hp) => (
              <div key={hp.id} className="list-row">
                <div className="row-main">
                  <strong>{hp.name}</strong>
                  <span className="kpi-meta">
                    {hp.cpuModel} | {hp.gpuModel} | {Math.round(hp.ramMb / 1024)} GB RAM
                  </span>
                </div>
                <span className="badge badge-accent">
                  {hp.isPreset ? 'Eco default' : 'Profile'}
                </span>
              </div>
            ))}
          </div>
        ) : null}

        {step === 8 ? (
          <div className="checkbox-grid">
            {ALL_NOTIFICATION_CATEGORIES.slice(0, 6).map((cat) => (
              <label key={cat} className="checkbox-label">
                <input
                  type="checkbox"
                  checked={settings.enabled_notifications.includes(cat)}
                  onChange={() => {
                    toggleNotification(cat);
                  }}
                />
                <span>{t.notifications[cat]}</span>
              </label>
            ))}
          </div>
        ) : null}

        {step === 9 ? (
          <div className="checkbox-grid">
            {INTEREST_CHOICES.map((genre) => (
              <label key={genre} className="checkbox-label">
                <input
                  type="checkbox"
                  checked={auroraPrefs.userInterests.includes(genre)}
                  onChange={() => {
                    toggleInterest(genre);
                  }}
                />
                <span>{genre}</span>
              </label>
            ))}
          </div>
        ) : null}

        {step === 10 ? (
          <div className="list-stack">
            {providers.slice(0, 2).map((p) => (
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
            onClick={() => {
              setStep((s) => Math.max(1, s - 1));
            }}
          >
            {t.wizard.back}
          </button>
          <div className="toolbar-group">
            {step < TOTAL_STEPS ? (
              <>
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    setStep((s) => Math.min(TOTAL_STEPS, s + 1));
                  }}
                >
                  {t.aurora.onboarding10.skipStep}
                </button>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => {
                    setStep((s) => Math.min(TOTAL_STEPS, s + 1));
                  }}
                >
                  {t.wizard.next}
                </button>
              </>
            ) : (
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => void onFinish(false)}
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
