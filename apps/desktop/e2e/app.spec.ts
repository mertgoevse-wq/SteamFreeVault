import { expect, test } from '@playwright/test';

const VIEWPORTS = [
  { name: 'laptop-1280', width: 1280, height: 720 },
  { name: 'laptop-1366', width: 1366, height: 768 },
  { name: 'desktop-1920', width: 1920, height: 1080 },
  { name: 'ultrawide-2560', width: 2560, height: 1440 },
] as const;

const TABLET_VIEWPORTS = [
  { name: 'tablet-1024', width: 1024, height: 768 },
  { name: 'tablet-1199', width: 1199, height: 900 },
] as const;

const ULTRAWIDE_VIEWPORTS = [
  { name: 'ultrawide-1920', width: 1920, height: 1080 },
  { name: 'ultrawide-2560', width: 2560, height: 1440 },
] as const;

test.describe('SteamFreeVault desktop UI', () => {
  for (const vp of VIEWPORTS) {
    test(`renders cleanly at ${vp.name} (${vp.width}x${vp.height}) without overflow`, async ({
      page,
    }) => {
      const pageErrors: string[] = [];
      page.on('pageerror', (err) => pageErrors.push(err.message));

      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto('/?harness=1');

      await expect(page.getByRole('heading', { name: 'Vault overview' })).toBeVisible();
      await expect(page.getByText('Steam account capabilities')).toBeVisible();
      await expect(page.getByText('Unavailable (no authorized Valve third-party API)')).toBeVisible();

      const hasHorizontalOverflow = await page.evaluate(
        () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
      );
      expect(hasHorizontalOverflow).toBe(false);
      expect(pageErrors).toEqual([]);
    });
  }

  for (const vp of TABLET_VIEWPORTS) {
    test(`keeps the persistent sidebar and compacts the layout at ${vp.name} (${vp.width}x${vp.height})`, async ({
      page,
    }) => {
      const pageErrors: string[] = [];
      page.on('pageerror', (err) => pageErrors.push(err.message));

      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto('/?harness=1');

      await expect(page.getByRole('heading', { name: 'Vault overview' })).toBeVisible();

      // Above the 960px drawer threshold the sidebar stays in flow and labelled,
      // so the compact band must not silently borrow the phone treatment.
      const sidebar = page.getByRole('complementary', { name: 'SteamFreeVault' });
      await expect(sidebar).toBeVisible();
      await expect(page.getByRole('button', { name: 'Menu' })).toBeHidden();

      const sidebarBox = await sidebar.boundingBox();
      expect(sidebarBox).not.toBeNull();
      expect(sidebarBox?.width).toBe(212);

      // The overview actions have to stay on one row with the primary button
      // reachable, which is what the narrower masthead padding buys.
      const scanButton = page.getByRole('banner').getByRole('button', { name: 'Scan now' });
      await expect(scanButton).toBeEnabled();

      const hasHorizontalOverflow = await page.evaluate(
        () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
      );
      expect(hasHorizontalOverflow).toBe(false);
      expect(pageErrors).toEqual([]);
    });
  }

  for (const vp of ULTRAWIDE_VIEWPORTS) {
    test(`grows the content band and centres it at ${vp.name} (${vp.width}x${vp.height})`, async ({
      page,
    }) => {
      const pageErrors: string[] = [];
      page.on('pageerror', (err) => pageErrors.push(err.message));

      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.goto('/?harness=1');

      await expect(page.getByRole('heading', { name: 'Vault overview' })).toBeVisible();

      // Below the widened-canvas band the 1440px cap left the column hugging the
      // sidebar with unused room on the right. Above it the cards have to breathe
      // and the leftover space has to sit symmetrically instead of piling up on
      // one side.
      const geometry = await page.evaluate(() => {
        const main = document.querySelector('.page-main');
        const column = document.querySelector('.main-column');
        if (!(main instanceof HTMLElement) || !(column instanceof HTMLElement)) {
          return null;
        }
        const mainBox = main.getBoundingClientRect();
        const columnBox = column.getBoundingClientRect();
        return {
          mainWidth: mainBox.width,
          leftGap: mainBox.left - columnBox.left,
          rightGap: columnBox.right - mainBox.right,
        };
      });

      expect(geometry).not.toBeNull();
      expect(geometry?.mainWidth).toBeGreaterThan(1440);

      // A 2px tolerance absorbs sub-pixel rounding from the flex column.
      expect(Math.abs((geometry?.leftGap ?? 0) - (geometry?.rightGap ?? 0))).toBeLessThanOrEqual(2);

      const hasHorizontalOverflow = await page.evaluate(
        () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
      );
      expect(hasHorizontalOverflow).toBe(false);
      expect(pageErrors).toEqual([]);
    });
  }

  test('supports Discover view, long titles, broken cover fallback, and GamerPower attribution', async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto('/?harness=1');

    await page.getByRole('button', { name: 'Discover', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Discover offers' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'gamerpower.com' })).toHaveAttribute(
      'href',
      'https://www.gamerpower.com',
    );

    await expect(
      page.getByText(
        'Harbor Signal: Extended Maritime Logistics Collector Archive Edition (Steam 100% Giveaway)',
      ),
    ).toBeVisible();

    await expect(page.getByTestId('cover-fallback').first()).toBeVisible();

    const hasOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
    );
    expect(hasOverflow).toBe(false);
  });

  test('switches between Dark and Light themes and EN and DE languages', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 768 });
    await page.goto('/?harness=1');

    await page.getByRole('button', { name: 'Settings' }).click();
    await expect(page.getByRole('heading', { name: 'Settings' })).toBeVisible();

    await page.getByRole('button', { name: 'Light' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');

    await page.getByLabel('10. Language').selectOption('de');
    await expect(page.getByRole('heading', { name: 'Einstellungen' })).toBeVisible();

    await page.getByRole('button', { name: 'Dunkel' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');

    await page.getByRole('button', { name: 'Mitternacht' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'midnight');

    await page.getByRole('button', { name: 'Hell' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  });

  test('validates, adds, and removes giveaway feed URLs in settings', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 900 });
    await page.goto('/?harness=1');

    await page.getByRole('button', { name: 'Settings' }).click();
    await expect(page.getByRole('heading', { name: 'Settings' })).toBeVisible();

    const feedInput = page.getByLabel('Feed URL');
    const addFeed = page.getByRole('button', { name: 'Add feed' });
    const feedList = page.getByRole('list', { name: '9. Giveaway feeds and platforms' });

    await expect(page.getByText('No custom feeds configured yet.')).toBeVisible();

    // A non-https scheme is rejected before any request is attempted, so the
    // submit button stays disabled and the inline alert explains why.
    await feedInput.fill('ftp://feeds.example.com/giveaways.json');
    await expect(
      page.getByRole('alert').filter({
        hasText: 'Enter a valid https URL that is not a local or private network address.',
      }),
    ).toBeVisible();
    await expect(addFeed).toBeDisabled();

    // Loopback targets fail the same validator even though the scheme is right.
    await feedInput.fill('https://127.0.0.1/giveaways.json');
    await expect(addFeed).toBeDisabled();

    // A public https feed is accepted, saved, and rendered back while the
    // draft field is cleared again.
    await feedInput.fill('https://feeds.example.com/giveaways.json');
    await expect(page.getByRole('alert')).toHaveCount(0);
    await expect(addFeed).toBeEnabled();
    await addFeed.click();

    await expect(feedList).toBeVisible();
    await expect(feedList.getByText('https://feeds.example.com/giveaways.json')).toBeVisible();
    await expect(feedInput).toHaveValue('');
    await expect(page.getByText('No custom feeds configured yet.')).toBeHidden();

    await feedList.getByRole('button', { name: 'Remove' }).click();
    await expect(feedList).toBeHidden();
    await expect(page.getByText('No custom feeds configured yet.')).toBeVisible();
  });

  test('keeps at least one GamerPower platform enabled', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 900 });
    await page.goto('/?harness=1');

    await page.getByRole('button', { name: 'Settings' }).click();
    await expect(page.getByRole('heading', { name: 'Settings' })).toBeVisible();

    // The harness seeds `steam` as the only enabled platform, so every other
    // checkbox starts unchecked.
    const steam = page.getByRole('checkbox', { name: 'Steam', exact: true });
    const switchPlatform = page.getByRole('checkbox', { name: 'Nintendo Switch', exact: true });
    await expect(steam).toBeChecked();
    await expect(switchPlatform).not.toBeChecked();

    await switchPlatform.check();
    await expect(switchPlatform).toBeChecked();

    // Dropping `steam` while another platform is active simply leaves that one.
    await steam.uncheck();
    await expect(steam).not.toBeChecked();
    await expect(switchPlatform).toBeChecked();

    // Unchecking the last remaining platform may not empty the set, so the
    // normalizer falls back to `steam`.
    await switchPlatform.uncheck();
    await expect(switchPlatform).not.toBeChecked();
    await expect(steam).toBeChecked();
  });

  test('renders mobile drawer below 960px without horizontal overflow', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/?harness=1');

    await expect(page.getByRole('heading', { name: 'Vault overview' })).toBeVisible();
    await page.getByRole('button', { name: 'Menu' }).click();
    await page.getByRole('button', { name: 'Providers', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Discovery providers' })).toBeVisible();
    await expect(page.getByText('Not configured').first()).toBeVisible();

    const hasOverflow = await page.evaluate(
      () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
    );
    expect(hasOverflow).toBe(false);
  });

  test('displays empty state, error state, and browser runtime notice cleanly', async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 720 });

    await page.goto('/');
    await expect(page.getByText('Native desktop runtime required')).toBeVisible();

    await page.goto('/?harness=1&fixture=empty');
    await page.getByRole('button', { name: 'Discover', exact: true }).click();
    await expect(page.getByText('No matching offers found')).toBeVisible();

    await page.goto('/?harness=1&fixture=error');
    await expect(page.getByRole('alert')).toBeVisible();
    await expect(page.getByText('Action failed')).toBeVisible();
  });
});
