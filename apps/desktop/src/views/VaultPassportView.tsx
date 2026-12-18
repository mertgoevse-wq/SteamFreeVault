import { useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatDateTime } from '../lib/format';
import type { AuroraProfile, AuroraStoreId, StoreAccountProfile } from '../types/aurora';

interface VaultPassportViewProps {
  profiles: AuroraProfile[];
  activeProfileId: string;
  accounts: StoreAccountProfile[];
  locale: string;
  onSwitchProfile: (profileId: string) => Promise<void>;
  onUpsertAccount: (account: StoreAccountProfile) => Promise<void>;
  onRemoveAccount: (accountId: string) => Promise<void>;
  onImportJson: (store: AuroraStoreId, rawJson: string) => Promise<{ imported: number }>;
  t: TranslationCatalog;
}

export function VaultPassportView({
  profiles,
  activeProfileId,
  accounts,
  locale,
  onSwitchProfile,
  onUpsertAccount,
  onRemoveAccount,
  onImportJson,
  t,
}: VaultPassportViewProps) {
  const [newStore, setNewStore] = useState<AuroraStoreId>('steam');
  const [newLabel, setNewLabel] = useState('');
  const [newGroup, setNewGroup] = useState('Primary');
  const [importStore, setImportStore] = useState<AuroraStoreId>('gog');
  const [importJson, setImportJson] = useState(
    '[{"title":"Polar Telemetry","edition":"Standard Edition","genres":["Strategy"]}]',
  );
  const [feedback, setFeedback] = useState<string | null>(null);
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');

  const handleAddAccount = async () => {
    const label = newLabel.trim();
    if (!label) return;
    await onUpsertAccount({
      id: `acc-${newStore}-${Date.now()}`,
      profileId: activeProfileId,
      store: newStore,
      displayLabel: label,
      accountGroup: newGroup.trim() || 'Primary',
      authState: newStore === 'steam' ? 'connected' : 'import_only',
      ownedCount: 0,
      lastSyncedAt: new Date().toISOString(),
      importSource: newStore === 'steam' ? 'Steam OpenID 2.0' : 'Manual JSON Export',
      missingPermissions: [],
    });
    setNewLabel('');
    setFeedback(`Added store account "${label}".`);
  };

  const handleImport = async () => {
    try {
      const res = await onImportJson(importStore, importJson);
      setFeedback(`Imported ${res.imported} library entries for ${importStore.toUpperCase()}.`);
    } catch (err) {
      setFeedback(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.passport.heading}</h1>
          <p className="page-subtitle">{t.aurora.passport.subtitle}</p>
        </div>
      </div>

      {feedback ? (
        <p className="kpi-meta" role="status">
          {feedback}
        </p>
      ) : null}

      <section className="surface-card">
        <h2>{t.aurora.passport.profilesTitle}</h2>
        <div className="toolbar-group">
          {profiles.map((profile) => (
            <button
              key={profile.id}
              type="button"
              aria-pressed={profile.id === activeProfileId}
              className={
                profile.id === activeProfileId ? 'filter-chip filter-chip-active' : 'filter-chip'
              }
              onClick={() => void onSwitchProfile(profile.id)}
            >
              <Icon name="users" size={14} />
              <span>{profile.name}</span>
            </button>
          ))}
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.aurora.passport.accountsTitle}</h2>
        <div className="toolbar-group">
          <select
            aria-label="New account store"
            className="select"
            value={newStore}
            onChange={(e) => {
              setNewStore(e.target.value as AuroraStoreId);
            }}
          >
            <option value="steam">Steam</option>
            <option value="epic">Epic Games Store</option>
            <option value="gog">GOG</option>
            <option value="amazon_gaming">Amazon Prime Gaming</option>
            <option value="itch_io">itch.io</option>
            <option value="indiegala">IndieGala</option>
          </select>
          <input
            type="text"
            className="input"
            placeholder="Account label (e.g. Steam Alt)"
            aria-label="Account label"
            value={newLabel}
            onChange={(e) => {
              setNewLabel(e.target.value);
            }}
          />
          <input
            type="text"
            className="input"
            placeholder="Group"
            aria-label="Account group"
            value={newGroup}
            onChange={(e) => {
              setNewGroup(e.target.value);
            }}
          />
          <button
            type="button"
            className="btn btn-primary"
            disabled={newLabel.trim().length === 0}
            onClick={() => void handleAddAccount()}
          >
            {t.aurora.passport.addAccount}
          </button>
        </div>

        <ViewStateBoundary state={accounts.length === 0 ? 'empty' : 'ready'} t={t}>
          <div className="list-stack">
            {accounts.map((acc) => (
              <div key={acc.id} className="list-row">
                <div className="row-main">
                  {renamingId === acc.id ? (
                    <div className="toolbar-group">
                      <input
                        type="text"
                        className="input"
                        value={renameDraft}
                        onChange={(e) => {
                          setRenameDraft(e.target.value);
                        }}
                      />
                      <button
                        type="button"
                        className="btn btn-primary"
                        onClick={() => {
                          void onUpsertAccount({ ...acc, displayLabel: renameDraft.trim() || acc.displayLabel });
                          setRenamingId(null);
                        }}
                      >
                        {t.app.save}
                      </button>
                    </div>
                  ) : (
                    <strong>{acc.displayLabel}</strong>
                  )}
                  <span className="kpi-meta">
                    {acc.store.toUpperCase()} | Group: {acc.accountGroup} | {acc.ownedCount} titles |{' '}
                    Last synced: {formatDateTime(acc.lastSyncedAt, locale, 'Never')} |{' '}
                    {acc.importSource}
                  </span>
                </div>
                <div className="toolbar-group">
                  <span
                    className={
                      acc.authState === 'connected'
                        ? 'badge badge-success'
                        : acc.authState === 'import_only'
                          ? 'badge badge-accent'
                          : 'badge badge-warning'
                    }
                  >
                    {acc.authState}
                  </span>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    onClick={() => {
                      setRenamingId(acc.id);
                      setRenameDraft(acc.displayLabel);
                    }}
                  >
                    {t.aurora.passport.renameAccount}
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      void onUpsertAccount({ ...acc, lastSyncedAt: new Date().toISOString() });
                      setFeedback(`Refreshed sync metadata for ${acc.displayLabel}.`);
                    }}
                  >
                    {t.aurora.passport.syncAccount}
                  </button>
                  <button
                    type="button"
                    className="btn btn-danger"
                    onClick={() => void onRemoveAccount(acc.id)}
                  >
                    {t.aurora.passport.removeAccount}
                  </button>
                </div>
              </div>
            ))}
          </div>
        </ViewStateBoundary>
      </section>

      <section className="surface-card">
        <h2>{t.aurora.passport.importTitle}</h2>
        <p className="kpi-meta">{t.aurora.passport.importHint}</p>
        <div className="toolbar-group">
          <select
            aria-label="Import target store"
            className="select"
            value={importStore}
            onChange={(e) => {
              setImportStore(e.target.value as AuroraStoreId);
            }}
          >
            <option value="gog">GOG</option>
            <option value="epic">Epic Games Store</option>
            <option value="itch_io">itch.io</option>
            <option value="steam">Steam</option>
            <option value="amazon_gaming">Amazon Prime Gaming</option>
          </select>
          <button type="button" className="btn btn-primary" onClick={() => void handleImport()}>
            <Icon name="json" />
            <span>{t.aurora.passport.importButton}</span>
          </button>
        </div>
        <textarea
          className="input mono-num"
          rows={4}
          aria-label="Manual JSON library payload"
          value={importJson}
          onChange={(e) => {
            setImportJson(e.target.value);
          }}
        />
      </section>
    </div>
  );
}
