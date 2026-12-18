import { useMemo, useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { assessGamesForHardware } from '../lib/auroraHarness';
import type {
  GameWallEntry,
  HardwareCompatState,
  HardwareProfile,
  LinuxCompatMode,
} from '../types/aurora';

interface HardwareLabViewProps {
  profiles: HardwareProfile[];
  activeProfileId: string;
  games: GameWallEntry[];
  onSelectProfile: (profileId: string) => void;
  onAddProfile: (profile: HardwareProfile) => void;
  t: TranslationCatalog;
}

type HardwarePresetFilter = 'all' | 'laptop' | 'low_spec' | 'next_system';

const COMPAT_BADGE: Record<HardwareCompatState, { cls: string; label: string }> = {
  recommended: { cls: 'badge badge-success', label: 'Recommended' },
  low_spec_tuned: { cls: 'badge badge-accent', label: 'Low-spec tuned' },
  minimum: { cls: 'badge badge-warning', label: 'Minimum specs' },
  below_minimum: { cls: 'badge badge-danger', label: 'Below minimum' },
  unknown: { cls: 'badge', label: 'Unknown' },
};

export function HardwareLabView({
  profiles,
  activeProfileId,
  games,
  onSelectProfile,
  onAddProfile,
  t,
}: HardwareLabViewProps) {
  const [preset, setPreset] = useState<HardwarePresetFilter>('all');
  const [showAddForm, setShowAddForm] = useState(false);
  const [newName, setNewName] = useState('');
  const [newCpu, setNewCpu] = useState('AMD Ryzen 5 5600');
  const [newGpu, setNewGpu] = useState('AMD Radeon RX 6600 (8 GB)');
  const [newRamGb, setNewRamGb] = useState(16);
  const [newVramMb, setNewVramMb] = useState(8192);

  const activeProfile = profiles.find((p) => p.id === activeProfileId) ?? profiles[0] ?? null;

  const assessments = useMemo(() => {
    if (!activeProfile) return [];
    const raw = assessGamesForHardware(games, activeProfile);
    switch (preset) {
      case 'laptop':
        return raw.filter((a) => a.state === 'recommended' || a.state === 'low_spec_tuned');
      case 'low_spec':
        return raw.filter((a) => a.requiredRamMb <= 8192 && a.requiredStorageGb <= 10);
      case 'next_system':
        return raw.filter((a) => a.state === 'below_minimum');
      case 'all':
      default:
        return raw;
    }
  }, [games, activeProfile, preset]);

  const linuxBadge = (mode: LinuxCompatMode): string => {
    switch (mode) {
      case 'native':
        return t.aurora.hardware.linuxNative;
      case 'proton_layer':
        return t.aurora.hardware.linuxProton;
      case 'unsupported':
        return t.aurora.hardware.linuxUnsupported;
      case 'unknown':
        return t.aurora.hardware.linuxUnknown;
    }
  };

  const handleCreateProfile = () => {
    const trimmed = newName.trim();
    if (!trimmed) return;
    const profile: HardwareProfile = {
      id: `hw-custom-${Date.now()}`,
      name: trimmed,
      isDetectedHost: false,
      isPreset: false,
      os: 'Windows 11 / Linux',
      arch: 'x86_64',
      cpuModel: newCpu.trim() || 'Custom CPU',
      cpuCores: 6,
      gpuModel: newGpu.trim() || 'Custom GPU',
      dedicatedVramMb: Math.max(0, newVramMb),
      sharedMemoryMb: Math.round((newRamGb * 1024) / 2),
      ramMb: Math.max(4096, newRamGb * 1024),
      graphicsApis: ['DirectX 12', 'Vulkan 1.3'],
      freeStorageGb: 250,
    };
    onAddProfile(profile);
    onSelectProfile(profile.id);
    setNewName('');
    setShowAddForm(false);
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.hardware.heading}</h1>
          <p className="page-subtitle">{t.aurora.hardware.subtitle}</p>
        </div>
        <div className="page-actions">
          <button
            type="button"
            className="btn"
            onClick={() => {
              setShowAddForm((open) => !open);
            }}
          >
            <Icon name="cpu" />
            <span>{t.aurora.hardware.addProfile}</span>
          </button>
        </div>
      </div>

      <div className="notice-banner">
        <div className="notice-copy">
          <strong>Truthful compatibility policy</strong>
          <span>{t.aurora.hardware.noFakeFpsNotice}</span>
        </div>
      </div>

      <section className="surface-card">
        <div className="tier-grid">
          {profiles.map((profile) => {
            const active = profile.id === activeProfile?.id;
            return (
              <button
                key={profile.id}
                type="button"
                aria-pressed={active}
                className={active ? 'tier-item tier-item-selectable is-active' : 'tier-item tier-item-selectable'}
                onClick={() => {
                  onSelectProfile(profile.id);
                }}
              >
                <div className="toolbar">
                  <span className="tier-title">{profile.name}</span>
                  {profile.isPreset ? <span className="badge badge-accent">Built-in</span> : null}
                </div>
                <span className="kpi-meta">{profile.cpuModel}</span>
                <span className="kpi-meta">{profile.gpuModel}</span>
                <span className="kpi-meta mono-num">
                  {Math.round(profile.ramMb / 1024)} GB RAM | {profile.freeStorageGb} GB free
                </span>
              </button>
            );
          })}
        </div>

        {showAddForm ? (
          <div className="list-stack">
            <h3>{t.aurora.hardware.addProfile}</h3>
            <div className="toolbar-group">
              <input
                type="text"
                className="input"
                placeholder="Profile name (e.g. Travel Laptop)"
                aria-label="Profile name"
                value={newName}
                onChange={(e) => {
                  setNewName(e.target.value);
                }}
              />
              <input
                type="text"
                className="input"
                placeholder="CPU model"
                aria-label="CPU model"
                value={newCpu}
                onChange={(e) => {
                  setNewCpu(e.target.value);
                }}
              />
              <input
                type="text"
                className="input"
                placeholder="GPU model"
                aria-label="GPU model"
                value={newGpu}
                onChange={(e) => {
                  setNewGpu(e.target.value);
                }}
              />
              <input
                type="number"
                className="input mono-num"
                aria-label="RAM GB"
                value={newRamGb}
                onChange={(e) => {
                  setNewRamGb(Number(e.target.value));
                }}
              />
              <input
                type="number"
                className="input mono-num"
                aria-label="Dedicated VRAM MB"
                value={newVramMb}
                onChange={(e) => {
                  setNewVramMb(Number(e.target.value));
                }}
              />
              <button type="button" className="btn btn-primary" onClick={handleCreateProfile}>
                {t.app.save}
              </button>
            </div>
          </div>
        ) : null}
      </section>

      <div className="filter-bar">
        <button
          type="button"
          className={preset === 'all' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          onClick={() => {
            setPreset('all');
          }}
        >
          All library ({games.length})
        </button>
        <button
          type="button"
          className={preset === 'laptop' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          onClick={() => {
            setPreset('laptop');
          }}
        >
          {t.aurora.hardware.presetLaptop}
        </button>
        <button
          type="button"
          className={preset === 'low_spec' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          onClick={() => {
            setPreset('low_spec');
          }}
        >
          {t.aurora.hardware.presetLowSpec}
        </button>
        <button
          type="button"
          className={preset === 'next_system' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          onClick={() => {
            setPreset('next_system');
          }}
        >
          {t.aurora.hardware.presetNextSystem}
        </button>
      </div>

      <ViewStateBoundary state={assessments.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>Title</th>
                <th>Compatibility</th>
                <th>Linux runtime</th>
                <th>Min RAM / Storage</th>
                <th>Assessment</th>
              </tr>
            </thead>
            <tbody>
              {assessments.map((row) => (
                <tr key={row.gameId}>
                  <td>
                    <strong>{row.title}</strong>
                    <div className="kpi-meta">{row.store.toUpperCase()}</div>
                  </td>
                  <td>
                    <span className={COMPAT_BADGE[row.state].cls}>
                      {COMPAT_BADGE[row.state].label}
                    </span>
                  </td>
                  <td>
                    <span className="badge">{linuxBadge(row.linuxCompat)}</span>
                  </td>
                  <td className="mono-num">
                    {Math.round(row.requiredRamMb / 1024)} GB / {row.requiredStorageGb} GB
                  </td>
                  <td>{row.reason}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </ViewStateBoundary>
    </div>
  );
}
