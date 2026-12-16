import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke, isTauri } from '@tauri-apps/api/core';
import {
  createHarnessClient,
  createVaultClient,
  detectRuntimeMode,
  RuntimeRequiredError,
} from './ipc';
import { isValidExternalUrl } from './format';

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
});
