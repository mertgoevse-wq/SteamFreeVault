import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';
import { App } from './App';
import { createHarnessClient } from './lib/ipc';
import { createHarnessState } from './lib/harness';

describe('SteamFreeVault / Project Aurora Desktop UI', () => {
  beforeEach(() => {
    window.localStorage.clear();
    window.history.replaceState({}, '', '/');
  });

  it('shows explicit native runtime notice without inventing metrics outside Tauri or harness', async () => {
    render(<App />);
    expect(await screen.findByText('Native desktop runtime required')).toBeInTheDocument();
    expect(screen.queryByText('Orbital Vault')).not.toBeInTheDocument();
  });

  it('renders Overview with 4-tier Steam capabilities, KPIs, demo badge, and provider health in harness mode', async () => {
    const client = createHarnessClient();
    render(<App client={client} />);

    expect(await screen.findByRole('heading', { name: 'Vault overview' })).toBeInTheDocument();
    expect(screen.getByText('Demo dataset (not live ownership)')).toBeInTheDocument();
    expect(screen.getByText('Steam account capabilities')).toBeInTheDocument();
    expect(screen.getByText('1. Identity (OpenID 2.0)')).toBeInTheDocument();
    expect(screen.getByText('2. Library sync (Web API)')).toBeInTheDocument();
    expect(screen.getByText('3. Store session')).toBeInTheDocument();
    expect(screen.getByText('4. Auto-claim')).toBeInTheDocument();
    expect(screen.getByText('Unavailable (no authorized Valve third-party API)')).toBeInTheDocument();
    expect(screen.getByText('IsThereAnyDeal API v2')).toBeInTheDocument();
  });

  it('supports CSV export in Activity, API key vault save in Store Doctor, and SQLite integrity check in Settings', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const primaryNav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(primaryNav).getByRole('button', { name: 'Activity' }));
    expect(await screen.findByRole('heading', { name: 'Activity and Analytics' })).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Export CSV' }));
    expect(await screen.findByRole('status')).toHaveTextContent('CSV');

    await user.click(within(primaryNav).getByRole('button', { name: 'Store Doctor' }));
    await user.click(screen.getByRole('button', { name: 'Configure API key' }));
    await user.type(screen.getByLabelText('API key'), 'test-itad-key');
    await user.click(screen.getByRole('button', { name: 'Save to keyring' }));
    await waitFor(() => {
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });

    await user.click(within(primaryNav).getByRole('button', { name: 'Settings' }));
    await user.click(screen.getByRole('button', { name: 'Run PRAGMA integrity_check' }));
    expect(await screen.findByRole('status')).toHaveTextContent('ok');
  }, 15_000);

  it('completes guided assisted claim workflow in Claim Sentinel', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Claim Sentinel' }));
    const openBtns = await screen.findAllByRole('button', { name: 'Open Steam Store' });
    await user.click(openBtns[0] as HTMLElement);

    const confirmBtns = await screen.findAllByRole('button', { name: 'Confirm / Verify Claim' });
    await user.click(confirmBtns[0] as HTMLElement);
    expect(await screen.findByRole('heading', { name: 'Claim Sentinel' })).toBeInTheDocument();
  });

  it('switches language EN/DE and theme Dark/Light/Midnight in Settings', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Settings' }));
    const langSelect = await screen.findByLabelText('10. Language');
    await user.selectOptions(langSelect, 'de');
    expect(await screen.findByRole('heading', { name: 'Einstellungen' })).toBeInTheDocument();

    const lightBtn = screen.getByRole('button', { name: 'Hell' });
    await user.click(lightBtn);
    expect(document.documentElement.dataset['theme']).toBe('light');
    expect(lightBtn).toHaveAttribute('aria-pressed', 'true');

    const midnightBtn = screen.getByRole('button', { name: 'Mitternacht' });
    await user.click(midnightBtn);
    expect(document.documentElement.dataset['theme']).toBe('midnight');
    expect(midnightBtn).toHaveAttribute('aria-pressed', 'true');
    expect(lightBtn).toHaveAttribute('aria-pressed', 'false');
  });

  it('exposes every supported theme plus Aurora Studio section in Settings', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Settings' }));
    const group = await screen.findByRole('group', { name: '11. Appearance theme' });
    const labels = within(group)
      .getAllByRole('button')
      .map((button) => button.textContent.trim());
    expect(labels).toEqual([
      'Dark',
      'Light',
      'SystemFollows your operating system',
      'Midnight',
      'Forest',
      'Ember',
      'Slate',
      'Sand',
      'Nightshade',
    ]);
    expect(screen.getByText('17. Aurora Studio, Ambient, and Performance')).toBeInTheDocument();
  });

  it('steps through all 10 refactored Onboarding Wizard screens with Skip Step / Skip All / Start Offline', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient(createHarnessState({ onboardingIncomplete: true }));
    render(<App client={client} />);

    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText('Welcome to Project Aurora')).toBeInTheDocument();
    expect(within(dialog).getByRole('button', { name: 'Skip all' })).toBeInTheDocument();
    expect(within(dialog).getByRole('button', { name: 'Start offline' })).toBeInTheDocument();

    for (let step = 1; step < 10; step++) {
      expect(within(dialog).getByText(`Step ${step} of 10`)).toBeInTheDocument();
      await user.click(within(dialog).getByRole('button', { name: 'Continue' }));
    }

    expect(within(dialog).getByText('Step 10 of 10')).toBeInTheDocument();
    expect(within(dialog).getByText('First discovery and launch')).toBeInTheDocument();
    await user.click(within(dialog).getByRole('button', { name: 'Open dashboard' }));

    await waitFor(() => {
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });
  });

  it('shows empty state with cause and direct action when SQLite archive has zero offers', async () => {
    const client = createHarnessClient(createHarnessState({ empty: true }));
    const user = userEvent.setup();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Vault Radar' }));
    expect(await screen.findByText('No matching offers found')).toBeInTheDocument();
  });

  it('closes the provider key dialog on Escape and restores focus to the trigger', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Store Doctor' }));
    const trigger = await screen.findByRole('button', { name: 'Configure API key' });
    await user.click(trigger);
    const dialog = await screen.findByRole('dialog');
    expect(dialog).toBeInTheDocument();
    expect(dialog.contains(document.activeElement)).toBe(true);

    await user.keyboard('{Escape}');
    await waitFor(() => {
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });
    expect(trigger).toHaveFocus();
  });

  it('closes the reset confirmation dialog on Escape without resetting data', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Settings' }));
    await user.click(screen.getByRole('button', { name: 'Reset application data' }));
    expect(await screen.findByRole('dialog')).toBeInTheDocument();

    await user.keyboard('{Escape}');
    await waitFor(() => {
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });
  });

  it('opens the command palette with Ctrl+K, filters views, navigates on Enter, and closes on Escape', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await screen.findByRole('heading', { name: 'Vault overview' });
    await user.keyboard('{Control>}k{/Control}');
    const palette = await screen.findByRole('dialog', { name: 'Command palette' });
    expect(palette.contains(document.activeElement)).toBe(true);

    const search = within(palette).getByRole('textbox', { name: 'Search views' });
    await user.type(search, 'passport');
    const options = within(palette).getAllByRole('option');
    expect(options[0]).toHaveTextContent('Vault Passport');

    await user.keyboard('{Enter}');
    expect(await screen.findByRole('heading', { name: 'Vault Passport' })).toBeInTheDocument();
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

    await user.keyboard('{Control>}k{/Control}');
    await screen.findByRole('dialog', { name: 'Command palette' });
    await user.keyboard('{Escape}');
    await waitFor(() => {
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });
  });

  it('confirms a completed scan with a transient toast that does not replace the error banner', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await screen.findByRole('heading', { name: 'Vault overview' });
    const topbar = screen.getByRole('banner');
    await user.click(within(topbar).getByRole('button', { name: 'Scan now' }));

    const toast = await screen.findByRole('status');
    expect(toast).toHaveTextContent('Scan finished');
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();

    await user.click(within(toast).getByRole('button', { name: 'Dismiss' }));
    await waitFor(() => {
      expect(screen.queryByRole('status')).not.toBeInTheDocument();
    });
  });

  it('confirms a saved setting with a toast and keeps the success message out of the error banner', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Settings' }));
    await user.click(screen.getByRole('button', { name: 'Light' }));

    const toast = await screen.findByRole('status');
    expect(toast).toHaveTextContent('Settings saved');
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('keeps the incomplete onboarding dialog open on Escape', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient(createHarnessState({ onboardingIncomplete: true }));
    render(<App client={client} />);

    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText('Welcome to Project Aurora')).toBeInTheDocument();

    await user.keyboard('{Escape}');
    expect(screen.getByRole('dialog')).toBeInTheDocument();
  });
});
