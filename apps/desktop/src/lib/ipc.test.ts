import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke, isTauri } from '@tauri-apps/api/core';
import {
  createHarnessClient,
  createVaultClient,
  detectRuntimeMode,
  RuntimeRequiredError,
} from './ipc';
import {
  isValidExternalUrl,
  isValidFeedUrl,
  normalizeFeedUrls,
  normalizeGamerpowerPlatforms,
} from './format';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  isTauri: vi.fn(() => false),
}));

describe('IPC runtime boundary and safety gates', () => {
  beforeEach(() => {
    vi.mocked(isTauri).mockReturnValue(false);
    vi.mocked(invoke).mockReset();
  });

  it('requires native Tauri runtime when neither Tauri nor ?harness=1 is active', async () => {
    expect(detectRuntimeMode('')).toBe('runtime-required');
    const client = createVaultClient('');
    expect(client.runtimeMode).toBe('runtime-required');
    await expect(client.getDashboardSummary()).rejects.toBeInstanceOf(RuntimeRequiredError);
  });

  it('serves deterministic fixture state only when ?harness=1 is set', async () => {
    expect(detectRuntimeMode('?harness=1')).toBe('harness');
    const client = createVaultClient('?harness=1');
    const summary = await client.getDashboardSummary();
    expect(summary.capabilities.auto_claim_supported).toBe(false);
    expect(summary.providers.find((p) => p.provider_id === 'isthereanydeal')?.health).toBe(
      'NOT_CONFIGURED',
    );
  });

  it('enforces external URL allowlist and rejects steam://install and javascript URLs', async () => {
    expect(isValidExternalUrl('https://store.steampowered.com/app/245600/')).toBe(true);
    expect(isValidExternalUrl('https://www.gamerpower.com')).toBe(true);
    expect(isValidExternalUrl('steam://store/440')).toBe(true);
    expect(isValidExternalUrl('steam://install/245600')).toBe(false);
    expect(isValidExternalUrl('steam://run/245600')).toBe(false);
    expect(isValidExternalUrl('javascript:alert(1)')).toBe(false);
    expect(isValidExternalUrl('https://store.steampowered.com/checkout/addfreelicense/1')).toBe(
      false,
    );

    const client = createHarnessClient();
    await expect(client.openVerifiedUrl('steam://install/730')).rejects.toThrow();
    await expect(
      client.openVerifiedUrl('https://store.steampowered.com/app/245600/'),
    ).resolves.toBe('https://store.steampowered.com/app/245600/');
  });

  it('invokes exact Tauri command names when Tauri runtime is active', async () => {
    vi.mocked(isTauri).mockReturnValue(true);
    vi.mocked(invoke).mockResolvedValue([]);

    const client = createVaultClient('');
    expect(client.runtimeMode).toBe('tauri');

    await client.listOffers({ category: 'FREE_TO_KEEP' });
    expect(invoke).toHaveBeenCalledWith('list_offers', {
      filter: { category: 'FREE_TO_KEEP' },
    });

    await client.runManualScan('gamerpower');
    expect(invoke).toHaveBeenCalledWith('run_manual_scan', {
      providerId: 'gamerpower',
    });

    await client.completeOnboarding();
    expect(invoke).toHaveBeenCalledWith('complete_onboarding', undefined);

    await client.getAuroraSnapshot();
    expect(invoke).toHaveBeenCalledWith('get_aurora_snapshot', undefined);

    await client.clearMediaCache();
    expect(invoke).toHaveBeenCalledWith('clear_media_cache', undefined);

    await client.applyVaultDoctorFix('vd-2', false);
    expect(invoke).toHaveBeenCalledWith('apply_vault_doctor_fix', {
      checkId: 'vd-2',
      undo: false,
    });

    await client.runClaimSentinelDryRun('gp-9001');
    expect(invoke).toHaveBeenCalledWith('run_claim_sentinel_dry_run', {
      offerId: 'gp-9001',
    });

    await client.recheckStoreProvider('steam');
    expect(invoke).toHaveBeenCalledWith('recheck_store_provider', {
      providerId: 'steam',
    });
  });

  it('sanitizes AutoClaim updates back to AssistedClaim and marks assisted claims in library', async () => {
    const client = createHarnessClient();
    const current = await client.getSettings();
    const updated = await client.updateSettings({ ...current, operating_mode: 'AUTO_CLAIM' });
    expect(updated.operating_mode).toBe('ASSISTED_CLAIM');

    const step = await client.advanceAssistedClaim('gp-9001');
    expect(step.item.status).toBe('MANUAL_ACTION_REQUIRED');
    expect(step.opened_url).toBe('https://store.steampowered.com/app/245600/');

    const claimed = await client.verifyAssistedClaim('gp-9001', true);
    expect(claimed.status).toBe('CLAIMED');
    const library = await client.listLibrary();
    expect(library.some((entry) => entry.offer_id === 'gp-9001')).toBe(true);
  });

  it('accepts only https feed URLs and blocks loopback, local, and private hosts', () => {
    expect(isValidFeedUrl('https://example.com/feed.xml')).toBe(true);
    expect(isValidFeedUrl('  https://feeds.example.org/rss?tag=free  ')).toBe(true);
    expect(isValidFeedUrl('http://example.com/feed.xml')).toBe(false);
    expect(isValidFeedUrl('ftp://example.com/feed.xml')).toBe(false);
    expect(isValidFeedUrl('file:///etc/passwd')).toBe(false);
    expect(isValidFeedUrl('not a url')).toBe(false);
    expect(isValidFeedUrl('')).toBe(false);
    expect(isValidFeedUrl('https://user:pass@example.com/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://localhost/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://127.0.0.1/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://[::1]/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://printer.local/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://10.0.0.5/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://192.168.1.20/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://169.254.10.1/feed.xml')).toBe(false);
    expect(isValidFeedUrl('https://172.20.0.1/feed.xml')).toBe(false);
    // Dot segments are normalised away by the URL parser on both sides, so the
    // resulting path is a plain https path and stays accepted.
    expect(isValidFeedUrl('https://example.com/../etc/passwd')).toBe(true);
    expect(new URL('https://example.com/../etc/passwd').pathname).toBe('/etc/passwd');
  });

  it('normalizes feed URLs by trimming, dropping invalid entries, and deduplicating', () => {
    expect(
      normalizeFeedUrls([
        ' https://example.com/feed.xml ',
        'https://example.com/feed.xml',
        'http://insecure.example/feed.xml',
        '',
        'https://localhost/feed.xml',
        'https://second.example.org/rss',
      ]),
    ).toEqual(['https://example.com/feed.xml', 'https://second.example.org/rss']);
    expect(normalizeFeedUrls([])).toEqual([]);
  });

  it('normalizes GamerPower platforms against the supported slug allowlist', () => {
    expect(normalizeGamerpowerPlatforms(['Steam', ' epic ', 'steam', 'nintendo'])).toEqual([
      'steam',
      'epic',
    ]);
    expect(normalizeGamerpowerPlatforms(['ps5', 'gog', 'xbox-series-xs'])).toEqual([
      'ps5',
      'gog',
      'xbox-series-xs',
    ]);
    expect(normalizeGamerpowerPlatforms([])).toEqual(['steam']);
    expect(normalizeGamerpowerPlatforms(['unknown-platform'])).toEqual(['steam']);
  });
});
