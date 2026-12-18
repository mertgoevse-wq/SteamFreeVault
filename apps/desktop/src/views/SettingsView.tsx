import { useEffect, useRef, useState } from 'react';
import { Icon } from '../components/Icon';
import type { TranslationCatalog } from '../i18n';
import { formatMessage, listSupportedLocales } from '../i18n';
import { validateStudioThemeJson } from '../lib/auroraPreferences';
import { formatDateTime, formatIntervalLabel, isValidFeedUrl } from '../lib/format';
import { activateFocusTrap } from '../lib/keyboard';
import type {
  AmbientIntensity,
  AuroraUiPreferences,
  DensityMode,
  PerformanceMode,
} from '../types/aurora';
import {
  ALL_NOTIFICATION_CATEGORIES,
  ALL_OFFER_CATEGORIES,
  SCAN_INTERVAL_OPTIONS,
  SUPPORTED_GAMERPOWER_PLATFORMS,
  type AppSettings,
  type AppView,
  type AuthCapabilities,
  type BackupResult,
  type IntegrityCheckResult,
  type NotificationCategory,
  type OfferCategory,
  type RuntimeMode,
  type ThemePreference,
  type UpdateCheckResult,
} from '../types/vault';

interface SettingsViewProps {
  settings: AppSettings;
  auroraPrefs: AuroraUiPreferences;
  capabilities: AuthCapabilities;
  runtimeMode: RuntimeMode;
  lastScanAt: string | null;
  nextScanAt: string | null;
  schedulerError: string | null;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  onUpdateAuroraPrefs: (next: AuroraUiPreferences) => void;
  onStartSteamLogin: () => Promise<void>;
  onSyncSteamLibrary: () => Promise<void>;
  onDisconnectSteam: () => Promise<void>;
  onPurgeAuthData: () => Promise<void>;
  onCreateBackup: () => Promise<BackupResult>;
  onRestoreBackup: (path: string) => Promise<IntegrityCheckResult>;
  onCheckIntegrity: () => Promise<IntegrityCheckResult>;
  onCheckUpdates: () => Promise<UpdateCheckResult>;
  onResetApplication: () => Promise<void>;
  onOpenWizard: () => void;
  onNavigate: (view: AppView) => void;
  t: TranslationCatalog;
}

interface ThemeOption {
  value: ThemePreference;
  label: (t: TranslationCatalog) => string;
  hint?: (t: TranslationCatalog) => string;
}

const THEME_OPTIONS: readonly ThemeOption[] = [
  { value: 'dark', label: (t) => t.app.themeDark },
  { value: 'light', label: (t) => t.app.themeLight },
  {
    value: 'system',
    label: (t) => t.app.themeSystem,
    hint: (t) => t.app.themeSystemHint,
  },
  { value: 'midnight', label: (t) => t.app.themeMidnight },
  { value: 'forest', label: (t) => t.app.themeForest },
  { value: 'ember', label: (t) => t.app.themeEmber },
  { value: 'slate', label: (t) => t.app.themeSlate },
  { value: 'sand', label: (t) => t.app.themeSand },
  { value: 'nightshade', label: (t) => t.app.themeNightshade },
];

export function SettingsView({
  settings,
  auroraPrefs,
  capabilities,
  runtimeMode,
  lastScanAt,
  nextScanAt,
  schedulerError,
  onUpdateSettings,
  onUpdateAuroraPrefs,
  onStartSteamLogin,
  onSyncSteamLibrary,
  onDisconnectSteam,
  onPurgeAuthData,
  onCreateBackup,
  onRestoreBackup,
  onCheckIntegrity,
  onCheckUpdates,
  onResetApplication,
  onOpenWizard,
  onNavigate,
  t,
}: SettingsViewProps) {
  const [restorePath, setRestorePath] = useState('');
  const [dbFeedback, setDbFeedback] = useState<string | null>(null);
  const [updateFeedback, setUpdateFeedback] = useState<string | null>(null);
  const [confirmResetOpen, setConfirmResetOpen] = useState(false);
  const [feedDraft, setFeedDraft] = useState('');
  const [themeJsonDraft, setThemeJsonDraft] = useState(
    auroraPrefs.customThemeJson ??
      JSON.stringify(
        {
          name: 'Aurora Custom Steel',
          bgCanvas: '#0d1117',
          bgSurface: '#151b23',
          bgElevated: '#1c2430',
          textPrimary: '#e6edf3',
          textSecondary: '#9fb0c3',
          textMuted: '#8496ab',
          accent: '#38bdf8',
          accentInk: '#0d1117',
        },
        null,
        2,
      ),
  );
  const [themeFeedback, setThemeFeedback] = useState<string | null>(null);
  const resetDialogRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const dialog = resetDialogRef.current;
    if (!confirmResetOpen || !dialog) return;
    return activateFocusTrap(dialog, {
      onEscape: () => { setConfirmResetOpen(false); },
    });
  }, [confirmResetOpen]);

  const locales = listSupportedLocales();

  const toggleCategory = (category: OfferCategory) => {
    const exists = settings.enabled_categories.includes(category);
    const nextCategories = exists
      ? settings.enabled_categories.filter((c) => c !== category)
      : [...settings.enabled_categories, category];
    void onUpdateSettings({ ...settings, enabled_categories: nextCategories });
  };

  const toggleNotification = (category: NotificationCategory) => {
    const exists = settings.enabled_notifications.includes(category);
    const nextNotifications = exists
      ? settings.enabled_notifications.filter((c) => c !== category)
      : [...settings.enabled_notifications, category];
    void onUpdateSettings({ ...settings, enabled_notifications: nextNotifications });
  };

  const handleTheme = (theme: ThemePreference) => {
    void onUpdateSettings({ ...settings, theme });
  };

  const togglePlatform = (platform: string) => {
    const exists = settings.gamerpower_platforms.includes(platform);
    const nextPlatforms = exists
      ? settings.gamerpower_platforms.filter((p) => p !== platform)
      : [...settings.gamerpower_platforms, platform];
    void onUpdateSettings({ ...settings, gamerpower_platforms: nextPlatforms });
  };

  const addFeedUrl = () => {
    const candidate = feedDraft.trim();
    if (!candidate || !isValidFeedUrl(candidate)) {
      return;
    }
    if (!settings.feed_urls.includes(candidate)) {
      void onUpdateSettings({ ...settings, feed_urls: [...settings.feed_urls, candidate] });
    }
    setFeedDraft('');
  };

  const removeFeedUrl = (url: string) => {
    void onUpdateSettings({
      ...settings,
      feed_urls: settings.feed_urls.filter((entry) => entry !== url),
    });
  };

  const handleBackup = async () => {
    const res = await onCreateBackup();
    setDbFeedback(formatMessage(t.settings.backupCreated, { path: res.file_path }));
  };

  const handleRestore = async () => {
    if (!restorePath.trim()) return;
    await onRestoreBackup(restorePath.trim());
    setDbFeedback(formatMessage(t.settings.backupRestored, { path: restorePath.trim() }));
  };

  const handleIntegrity = async () => {
    const res = await onCheckIntegrity();
    setDbFeedback(
      formatMessage(t.settings.integrityResult, {
        status: res.status,
        version: res.schema_version,
      }),
    );
  };

  const handleUpdateCheck = async () => {
    const res = await onCheckUpdates();
    setUpdateFeedback(
      res.update_available
        ? formatMessage(t.settings.updateFound, {
            latest: res.latest_version,
            current: res.current_version,
          })
        : formatMessage(t.settings.upToDate, { version: res.current_version }),
    );
  };

  return (
    <div className="settings-grid">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.settings.heading}</h1>
          <p className="page-subtitle">{t.settings.subtitle}</p>
        </div>
      </div>

      <section className="surface-card">
        <h2>{t.settings.secSteamAccount}</h2>
        <div className="tier-grid">
          <div className="tier-item">
            <span className="tier-title">{t.overview.capabilityTierIdentity}</span>
            <span className="tier-status">
              {capabilities.identity_verified
                ? formatMessage(t.overview.capabilityVerifiedAs, {
                    name: capabilities.persona_name ?? capabilities.steam_id64 ?? 'Steam',
                  })
                : t.overview.capabilityNotSignedIn}
            </span>
          </div>
          <div className="tier-item">
            <span className="tier-title">{t.overview.capabilityTierLibrary}</span>
            <span className="tier-status">
              {capabilities.library_sync_available
                ? formatMessage(t.overview.capabilityLibraryAvailable, {
                    count: capabilities.library_owned_count ?? 0,
                  })
                : t.overview.capabilityLibraryMissing}
            </span>
          </div>
        </div>
        <div className="toolbar-group">
          <button type="button" className="btn btn-primary" onClick={() => void onStartSteamLogin()}>
            {t.settings.steamSignIn}
          </button>
          <button
            type="button"
            className="btn"
            disabled={!capabilities.identity_verified}
            onClick={() => void onSyncSteamLibrary()}
          >
            {t.settings.steamSyncLibrary}
          </button>
          <button
            type="button"
            className="btn"
            disabled={!capabilities.identity_verified}
            onClick={() => void onDisconnectSteam()}
          >
            {t.settings.steamDisconnect}
          </button>
          <button
            type="button"
            className="btn btn-danger"
            onClick={() => void onPurgeAuthData()}
          >
            <Icon name="trash" />
            <span>{t.settings.steamPurge}</span>
          </button>
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.settings.secOperatingMode}</h2>
        <div className="list-stack">
          <label className="checkbox-label">
            <input
              type="radio"
              name="operating_mode"
              checked={settings.operating_mode === 'MONITORING'}
              onChange={() => void onUpdateSettings({ ...settings, operating_mode: 'MONITORING' })}
            />
            <div className="row-main">
              <strong>{t.settings.modeMonitoringTitle}</strong>
              <span className="kpi-meta">{t.settings.modeMonitoringDesc}</span>
            </div>
          </label>
          <label className="checkbox-label">
            <input
              type="radio"
              name="operating_mode"
              checked={settings.operating_mode === 'ASSISTED_CLAIM'}
              onChange={() =>
                void onUpdateSettings({ ...settings, operating_mode: 'ASSISTED_CLAIM' })
              }
            />
            <div className="row-main">
              <strong>{t.settings.modeAssistedTitle}</strong>
              <span className="kpi-meta">{t.settings.modeAssistedDesc}</span>
            </div>
          </label>
          <label className="checkbox-label" aria-disabled="true">
            <input type="radio" name="operating_mode" disabled checked={false} readOnly />
            <div className="row-main">
              <strong>{t.settings.modeAutoTitle}</strong>
              <span className="kpi-meta">{t.settings.modeAutoDesc}</span>
            </div>
          </label>
        </div>
      </section>

      <section className="surface-card">
        <div className="settings-row">
          <label htmlFor="settings-interval">
            <h2>{t.settings.secScanInterval}</h2>
          </label>
          <select
            id="settings-interval"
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
        <div className="settings-row">
          <label htmlFor="settings-region">{t.settings.regionCodeLabel}</label>
          <input
            id="settings-region"
            type="text"
            maxLength={2}
            className="input"
            value={settings.region_code}
            onChange={(e) =>
              void onUpdateSettings({
                ...settings,
                region_code: e.target.value.toUpperCase(),
              })
            }
          />
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.settings.secAutostart}</h2>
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
      </section>

      <section className="surface-card">
        <h2>{t.settings.secBackgroundTray}</h2>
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
      </section>

      <section className="surface-card">
        <h2>{t.settings.secNotifications}</h2>
        <div className="checkbox-grid">
          {ALL_NOTIFICATION_CATEGORIES.map((category) => (
            <label key={category} className="checkbox-label">
              <input
                type="checkbox"
                checked={settings.enabled_notifications.includes(category)}
                onChange={() => { toggleNotification(category); }}
              />
              <span>{t.notifications[category]}</span>
            </label>
          ))}
        </div>
        <div className="toolbar">
          <label className="checkbox-label">
            <input
              type="checkbox"
              checked={settings.quiet_hours_enabled}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, quiet_hours_enabled: e.target.checked })
              }
            />
            <span>{t.settings.quietHoursEnabled}</span>
          </label>
          <div className="toolbar-group">
            <label htmlFor="quiet-start">{t.settings.quietHoursStart}</label>
            <input
              id="quiet-start"
              type="time"
              className="input"
              value={settings.quiet_hours_start}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, quiet_hours_start: e.target.value })
              }
            />
            <label htmlFor="quiet-end">{t.settings.quietHoursEnd}</label>
            <input
              id="quiet-end"
              type="time"
              className="input"
              value={settings.quiet_hours_end}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, quiet_hours_end: e.target.value })
              }
            />
          </div>
        </div>
        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={settings.notification_batching}
            onChange={(e) =>
              void onUpdateSettings({ ...settings, notification_batching: e.target.checked })
            }
          />
          <span>{t.settings.notificationBatching}</span>
        </label>
      </section>

      <section className="surface-card">
        <h2>{t.settings.secCategories}</h2>
        <p className="kpi-meta">{t.settings.defaultExcludedNote}</p>
        <div className="checkbox-grid">
          {ALL_OFFER_CATEGORIES.map((category) => (
            <label key={category} className="checkbox-label">
              <input
                type="checkbox"
                checked={settings.enabled_categories.includes(category)}
                onChange={() => { toggleCategory(category); }}
              />
              <span>{t.categories[category]}</span>
            </label>
          ))}
        </div>
      </section>

      <section className="surface-card">
        <div className="toolbar">
          <h2>{t.settings.secApiProviders}</h2>
          <button type="button" className="btn" onClick={() => { onNavigate('providers'); }}>
            <Icon name="providers" />
            <span>{t.settings.openProviders}</span>
          </button>
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.settings.secGiveawayFeeds}</h2>
        <p className="kpi-meta">{t.settings.giveawayFeedsDesc}</p>
        <div className="settings-row">
          <label htmlFor="settings-feed-url">{t.settings.feedUrlLabel}</label>
          <div className="toolbar-group">
            <input
              id="settings-feed-url"
              type="url"
              className="input"
              placeholder="https://example.com/giveaways.json"
              value={feedDraft}
              onChange={(e) => { setFeedDraft(e.target.value); }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  addFeedUrl();
                }
              }}
            />
            <button
              type="button"
              className="btn"
              disabled={!isValidFeedUrl(feedDraft)}
              onClick={addFeedUrl}
            >
              {t.settings.addFeedUrl}
            </button>
          </div>
        </div>
        {feedDraft.trim() !== '' && !isValidFeedUrl(feedDraft) ? (
          <p className="kpi-meta" role="alert">
            {t.settings.feedUrlInvalid}
          </p>
        ) : null}
        {settings.feed_urls.length > 0 ? (
          <ul className="list-stack" aria-label={t.settings.secGiveawayFeeds}>
            {settings.feed_urls.map((url) => (
              <li key={url} className="list-row">
                <span className="row-main">
                  <span>{url}</span>
                </span>
                <button
                  type="button"
                  className="btn"
                  onClick={() => { removeFeedUrl(url); }}
                >
                  <Icon name="trash" />
                  <span>{t.settings.removeFeedUrl}</span>
                </button>
              </li>
            ))}
          </ul>
        ) : (
          <p className="kpi-meta">{t.settings.feedUrlEmpty}</p>
        )}
        <h3>{t.settings.gamerpowerPlatformsLabel}</h3>
        <p className="kpi-meta">{t.settings.gamerpowerPlatformsDesc}</p>
        <div className="checkbox-grid">
          {SUPPORTED_GAMERPOWER_PLATFORMS.map((platform) => (
            <label key={platform} className="checkbox-label">
              <input
                type="checkbox"
                checked={settings.gamerpower_platforms.includes(platform)}
                onChange={() => { togglePlatform(platform); }}
              />
              <span>{t.platforms[platform as keyof TranslationCatalog['platforms']]}</span>
            </label>
          ))}
        </div>
      </section>

      <section className="surface-card">
        <div className="settings-row">
          <label htmlFor="settings-language">
            <h2>{t.settings.secLanguage}</h2>
          </label>
          <select
            id="settings-language"
            className="select"
            value={settings.language}
            onChange={(e) => void onUpdateSettings({ ...settings, language: e.target.value })}
          >
            {locales.map((loc) => (
              <option key={loc.code} value={loc.code}>
                {loc.label}
              </option>
            ))}
          </select>
        </div>
      </section>

      <section className="surface-card">
        <div className="settings-row">
          <h2>{t.settings.secTheme}</h2>
          <div className="theme-grid" role="group" aria-label={t.settings.secTheme}>
            {THEME_OPTIONS.map((option) => {
              const active = settings.theme === option.value;
              return (
                <button
                  key={option.value}
                  type="button"
                  className={active ? 'theme-option is-active' : 'theme-option'}
                  aria-pressed={active}
                  onClick={() => { handleTheme(option.value); }}
                >
                  <span
                    className="theme-swatch"
                    data-swatch={option.value}
                    aria-hidden="true"
                  />
                  <span className="theme-option-label">{option.label(t)}</span>
                  {option.hint ? (
                    <span className="theme-option-hint">{option.hint(t)}</span>
                  ) : null}
                </button>
              );
            })}
          </div>
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.settings.secBackupRestore}</h2>
        <div className="toolbar-group">
          <button type="button" className="btn btn-primary" onClick={() => void handleBackup()}>
            <Icon name="backup" />
            <span>{t.settings.createBackup}</span>
          </button>
          <button type="button" className="btn" onClick={() => void handleIntegrity()}>
            <Icon name="database" />
            <span>{t.settings.checkIntegrity}</span>
          </button>
        </div>
        <div className="toolbar-group">
          <label htmlFor="restore-backup-path" className="sr-only">
            {t.settings.restoreBackup}
          </label>
          <input
            id="restore-backup-path"
            type="text"
            className="input"
            value={restorePath}
            onChange={(e) => { setRestorePath(e.target.value); }}
            placeholder={t.settings.restorePlaceholder}
          />
          <button
            type="button"
            className="btn"
            disabled={restorePath.trim().length === 0}
            onClick={() => void handleRestore()}
          >
            {t.settings.restoreBackup}
          </button>
        </div>
        {dbFeedback ? (
          <p className="kpi-meta" role="status">
            {dbFeedback}
          </p>
        ) : null}
      </section>

      <section className="surface-card">
        <h2>{t.settings.secUpdates}</h2>
        <div className="toolbar">
          <label className="checkbox-label">
            <input
              type="checkbox"
              checked={settings.auto_check_updates}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, auto_check_updates: e.target.checked })
              }
            />
            <span>{t.settings.autoCheckUpdates}</span>
          </label>
          <button type="button" className="btn" onClick={() => void handleUpdateCheck()}>
            <Icon name="download" />
            <span>{t.settings.checkUpdatesNow}</span>
          </button>
        </div>
        {updateFeedback ? (
          <p className="kpi-meta" role="status">
            {updateFeedback}
          </p>
        ) : null}
      </section>

      <section className="surface-card">
        <h2>{t.settings.secPrivacy}</h2>
        <p className="page-subtitle">{t.settings.privacyStatement}</p>
      </section>

      <section className="surface-card">
        <h2>{t.settings.secDiagnostics}</h2>
        <div className="tier-grid">
          <div className="tier-item">
            <span className="tier-title">{t.settings.diagRuntime}</span>
            <span className="tier-status mono-num">{runtimeMode}</span>
          </div>
          <div className="tier-item">
            <span className="tier-title">{t.settings.diagBackend}</span>
            <span className="tier-status mono-num">{capabilities.storage_backend}</span>
          </div>
          <div className="tier-item">
            <span className="tier-title">{t.settings.diagLastScan}</span>
            <span className="tier-status">
              {formatDateTime(lastScanAt, settings.language, t.overview.neverScanned)}
            </span>
          </div>
          <div className="tier-item">
            <span className="tier-title">{t.settings.diagNextScan}</span>
            <span className="tier-status">
              {formatDateTime(nextScanAt, settings.language, t.overview.neverScanned)}
            </span>
          </div>
          <div className="tier-item">
            <span className="tier-title">{t.settings.diagErrors}</span>
            <span className="tier-status">{schedulerError ?? t.settings.diagNone}</span>
          </div>
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.aurora.studio.heading}</h2>
        <div className="two-col-grid">
          <div className="list-stack">
            <div className="settings-row">
              <label htmlFor="studio-ambient">{t.aurora.studio.ambientLabel}</label>
              <select
                id="studio-ambient"
                className="select"
                value={auroraPrefs.ambientIntensity}
                onChange={(e) => {
                  onUpdateAuroraPrefs({
                    ...auroraPrefs,
                    ambientIntensity: e.target.value as AmbientIntensity,
                  });
                }}
              >
                <option value="off">Off</option>
                <option value="low">Low</option>
                <option value="standard">Standard</option>
                <option value="high">High</option>
              </select>
            </div>
            <div className="settings-row">
              <label htmlFor="studio-performance">{t.aurora.studio.performanceLabel}</label>
              <select
                id="studio-performance"
                className="select"
                value={auroraPrefs.performanceMode}
                onChange={(e) => {
                  onUpdateAuroraPrefs({
                    ...auroraPrefs,
                    performanceMode: e.target.value as PerformanceMode,
                  });
                }}
              >
                <option value="eco">Eco (Dell Latitude 5530 default)</option>
                <option value="balanced">Balanced</option>
                <option value="immersive">Immersive</option>
              </select>
            </div>
            <div className="settings-row">
              <label htmlFor="studio-density">{t.aurora.studio.densityLabel}</label>
              <select
                id="studio-density"
                className="select"
                value={auroraPrefs.density}
                onChange={(e) => {
                  onUpdateAuroraPrefs({
                    ...auroraPrefs,
                    density: e.target.value as DensityMode,
                  });
                }}
              >
                <option value="compact">Compact</option>
                <option value="comfortable">Comfortable</option>
                <option value="spacious">Spacious</option>
              </select>
            </div>
          </div>

          <div className="list-stack">
            <div className="settings-row">
              <label htmlFor="studio-font-scale">
                {t.aurora.studio.fontScaleLabel} ({Math.round(auroraPrefs.fontScale * 100)}%)
              </label>
              <input
                id="studio-font-scale"
                type="range"
                min={0.9}
                max={1.15}
                step={0.05}
                value={auroraPrefs.fontScale}
                onChange={(e) => {
                  onUpdateAuroraPrefs({ ...auroraPrefs, fontScale: Number(e.target.value) });
                }}
              />
            </div>
            <div className="settings-row">
              <label htmlFor="studio-sidebar-width">
                {t.aurora.studio.sidebarWidthLabel} ({auroraPrefs.sidebarWidthPx}px)
              </label>
              <input
                id="studio-sidebar-width"
                type="range"
                min={216}
                max={300}
                step={4}
                value={auroraPrefs.sidebarWidthPx}
                onChange={(e) => {
                  onUpdateAuroraPrefs({ ...auroraPrefs, sidebarWidthPx: Number(e.target.value) });
                }}
              />
            </div>
            <div className="settings-row">
              <label htmlFor="studio-grid-size">
                {t.aurora.studio.gridSizeLabel} ({auroraPrefs.gridMinWidthPx}px)
              </label>
              <input
                id="studio-grid-size"
                type="range"
                min={240}
                max={360}
                step={10}
                value={auroraPrefs.gridMinWidthPx}
                onChange={(e) => {
                  onUpdateAuroraPrefs({ ...auroraPrefs, gridMinWidthPx: Number(e.target.value) });
                }}
              />
            </div>
            <label className="checkbox-label">
              <input
                type="checkbox"
                checked={auroraPrefs.highContrast}
                onChange={(e) => {
                  onUpdateAuroraPrefs({ ...auroraPrefs, highContrast: e.target.checked });
                }}
              />
              <span>{t.aurora.studio.highContrastLabel}</span>
            </label>
          </div>
        </div>

        <h3>{t.aurora.studio.themeImportExportTitle}</h3>
        <textarea
          aria-label="Aurora Studio theme JSON"
          className="input mono-num"
          rows={6}
          value={themeJsonDraft}
          onChange={(e) => {
            setThemeJsonDraft(e.target.value);
          }}
        />
        <div className="toolbar-group">
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => {
              const result = validateStudioThemeJson(themeJsonDraft);
              if (!result.ok || !result.theme) {
                setThemeFeedback(result.error ?? 'Theme validation failed. Fallback kept active.');
                return;
              }
              onUpdateAuroraPrefs({ ...auroraPrefs, customThemeJson: themeJsonDraft });
              setThemeFeedback(`Applied WCAG AA verified custom theme "${result.theme.name}".`);
            }}
          >
            {t.aurora.studio.importTheme}
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => {
              setThemeFeedback('Current theme JSON ready in editor above.');
            }}
          >
            {t.aurora.studio.exportTheme}
          </button>
          <button
            type="button"
            className="btn btn-ghost"
            onClick={() => {
              onUpdateAuroraPrefs({ ...auroraPrefs, customThemeJson: null });
              setThemeFeedback('Custom theme cleared. Built-in palette restored.');
            }}
          >
            {t.aurora.studio.resetTheme}
          </button>
        </div>
        {themeFeedback ? (
          <p className="kpi-meta" role="status">
            {themeFeedback}
          </p>
        ) : null}
      </section>

      <section className="surface-card">
        <h2>{t.settings.secReset}</h2>
        <div className="toolbar-group">
          <button type="button" className="btn" onClick={onOpenWizard}>
            <Icon name="help" />
            <span>{t.settings.rerunWizard}</span>
          </button>
          <button
            type="button"
            className="btn btn-danger"
            onClick={() => { setConfirmResetOpen(true); }}
          >
            <Icon name="trash" />
            <span>{t.settings.resetAppButton}</span>
          </button>
        </div>
      </section>

      {confirmResetOpen ? (
        <div className="modal-overlay" role="dialog" aria-modal="true" aria-labelledby="reset-dialog-title">
          <div className="modal-panel" ref={resetDialogRef}>
            <h2 id="reset-dialog-title">{t.settings.resetConfirmTitle}</h2>
            <p className="page-subtitle">{t.settings.resetConfirmBody}</p>
            <div className="toolbar-group">
              <button
                type="button"
                className="btn btn-danger"
                onClick={() => {
                  setConfirmResetOpen(false);
                  void onResetApplication();
                }}
              >
                {t.settings.resetConfirmAction}
              </button>
              <button type="button" className="btn" onClick={() => { setConfirmResetOpen(false); }}>
                {t.app.cancel}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
