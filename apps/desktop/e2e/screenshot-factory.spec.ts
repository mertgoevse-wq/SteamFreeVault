import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, test } from '@playwright/test';

const SCREENSHOT_DIR = resolve(process.cwd(), '..', '..', 'assets', 'screenshots');

const RESOLUTIONS = [
  { label: '1280x800', width: 1280, height: 800 },
  { label: '1920x1080', width: 1920, height: 1080 },
  { label: '2560x1440', width: 2560, height: 1440 },
] as const;

const KEY_VIEWS = [
  { slug: 'home', view: 'overview', heading: 'Vault overview' },
  { slug: 'game-wall', view: 'game-wall', heading: 'Universal Game Wall 2.0' },
  { slug: 'cinema', view: 'game-cinema', heading: 'Aurora Game Cinema' },
  { slug: 'radar', view: 'vault-radar', heading: 'Vault Radar' },
  { slug: 'vault-passport', view: 'vault-passport', heading: 'Vault Passport' },
  { slug: 'duplicates', view: 'duplicates', heading: 'Duplicate Intelligence' },
  { slug: 'dlc-guardian', view: 'dlc-guardian', heading: 'DLC Guardian' },
  { slug: 'bundles', view: 'bundles', heading: 'Bundle Intelligence' },
  { slug: 'hardware-lab', view: 'hardware-lab', heading: 'Hardware Lab' },
  { slug: 'backlog-playnext', view: 'play-next', heading: 'PlayNext Studio' },
  { slug: 'collection-atlas', view: 'collection-atlas', heading: 'Collection Atlas' },
  { slug: 'vault-doctor', view: 'vault-doctor', heading: 'Vault Doctor' },
  { slug: 'claim-sentinel', view: 'claim-sentinel', heading: 'Claim Sentinel' },
  { slug: 'settings-studio', view: 'settings', heading: 'Settings' },
] as const;

test.describe('Aurora Screenshot Factory (demo dataset, zero private account data)', () => {
  test.skip(
    process.env['AURORA_CAPTURE_SCREENSHOTS'] !== '1',
    'Set AURORA_CAPTURE_SCREENSHOTS=1 to regenerate assets/screenshots deterministically.',
  );

  test.beforeAll(() => {
    mkdirSync(SCREENSHOT_DIR, { recursive: true });
  });

  for (const res of RESOLUTIONS) {
    for (const target of KEY_VIEWS) {
      test(`captures ${target.slug} at ${res.label}`, async ({ page }) => {
        await page.setViewportSize({ width: res.width, height: res.height });
        await page.goto(`/?harness=1&view=${target.view}`);

        await expect(page.getByRole('heading', { name: target.heading, level: 1 })).toBeVisible();
        await expect(page.getByText('Demo dataset (not live ownership)')).toBeVisible();

        const hasOverflow = await page.evaluate(
          () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
        );
        expect(hasOverflow).toBe(false);

        const outPath = resolve(SCREENSHOT_DIR, `aurora-${target.slug}-${res.label}.png`);
        await page.screenshot({ path: outPath, fullPage: false });
      });
    }
  }
});
