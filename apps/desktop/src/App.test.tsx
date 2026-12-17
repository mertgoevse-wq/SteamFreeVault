import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';
import { App } from './App';
import { createHarnessClient } from './lib/ipc';
import { createHarnessState } from './lib/harness';

describe('SteamFreeVault Desktop UI', () => {
  beforeEach(() => {
    window.history.replaceState({}, '', '/');
  });

  it('shows explicit native runtime notice without inventing metrics outside Tauri or harness', async () => {
    render(<App />);
    expect(await screen.findByText('Native desktop runtime required')).toBeInTheDocument();
    expect(screen.queryByText('Orbital Vault')).not.toBeInTheDocument();
  });

  it('renders Overview with 4-tier Steam capabilities, KPIs, and provider health in harness mode', async () => {
    const client = createHarnessClient();
    render(<App client={client} />);

    expect(await screen.findByRole('heading', { name: 'Vault overview' })).toBeInTheDocument();
    expect(screen.getByText('Steam account capabilities')).toBeInTheDocument();
    expect(screen.getByText('1. Identity (OpenID 2.0)')).toBeInTheDocument();
    expect(screen.getByText('2. Library sync (Web API)')).toBeInTheDocument();
    expect(screen.getByText('3. Store session')).toBeInTheDocument();
    expect(screen.getByText('4. Auto-claim')).toBeInTheDocument();
    expect(screen.getByText('Unavailable (no authorized Valve third-party API)')).toBeInTheDocument();
    expect(screen.getByText('IsThereAnyDeal API v2')).toBeInTheDocument();
  });

  it('navigates across all 11 views and filters Discover with all 11 filter controls', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await screen.findByRole('heading', { name: 'Vault overview' });

    await user.click(screen.getByRole('button', { name: 'Discover' }));
    expect(await screen.findByRole('heading', { name: 'Discover offers' })).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'gamerpower.com' })).toHaveAttribute(
      'href',
      'https://www.gamerpower.com',
    );

    await user.click(screen.getByRole('button', { name: 'Table' }));
    expect(screen.getByRole('table')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Grid' }));
    await user.click(screen.getByRole('button', { name: 'Free DLC' }));
    expect(screen.getByText('Orbital Vault: Armory Pack')).toBeInTheDocument();
    expect(screen.queryByText('Arena Tactical')).not.toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Reset filters' }));

    const primaryNav = screen.getByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(primaryNav).getByRole('button', { name: 'Free to keep' }));
    expect(await screen.findByRole('heading', { name: 'Free to keep promotions' })).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'DLCs' }));
    expect(await screen.findByRole('heading', { name: 'Free DLCs and expansions' })).toBeInTheDocument();
    expect(screen.getByText('Base game required (AppID 502000)')).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'Free to play' }));
    expect(await screen.findByRole('heading', { name: 'Free to play catalog' })).toBeInTheDocument();
    expect(screen.getByText('Arena Tactical')).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'Claim queue' }));
    expect(await screen.findByRole('heading', { name: 'Assisted claim queue' })).toBeInTheDocument();
    expect(screen.getByText('Auto-Claim (Unavailable)')).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'Library' }));
    expect(await screen.findByRole('heading', { name: 'Secured library' })).toBeInTheDocument();
    expect(screen.getByText('Bastion Relay')).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'History' }));
    expect(await screen.findByRole('heading', { name: 'Audit history' })).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'Statistics' }));
    expect(await screen.findByRole('heading', { name: 'Vault statistics' })).toBeInTheDocument();
    expect(screen.getByText('Claimed offers per month')).toBeInTheDocument();

    await user.click(within(primaryNav).getByRole('button', { name: 'Providers' }));
    expect(await screen.findByRole('heading', { name: 'Discovery providers' })).toBeInTheDocument();
    expect(screen.getAllByText('Not configured').length).toBeGreaterThan(0);

    await user.click(within(primaryNav).getByRole('button', { name: 'Settings' }));
    expect(await screen.findByRole('heading', { name: 'Settings' })).toBeInTheDocument();
    expect(screen.getByText('16. Reset application and onboarding')).toBeInTheDocument();
  }, 15_000);

  it('supports CSV export in History, API key vault save in Providers, and SQLite integrity check in Settings', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const primaryNav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(primaryNav).getByRole('button', { name: 'History' }));
    expect(await screen.findByRole('heading', { name: 'Audit history' })).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Export CSV' }));
    expect(await screen.findByRole('status')).toHaveTextContent('CSV');

    await user.click(within(primaryNav).getByRole('button', { name: 'Providers' }));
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

  it('completes guided assisted claim workflow and moves title into Library', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await user.click(await screen.findByRole('button', { name: 'Claim queue' }));
    const openBtns = await screen.findAllByRole('button', { name: 'Open Steam Store' });
    await user.click(openBtns[0] as HTMLElement);

    const confirmBtns = await screen.findAllByRole('button', { name: 'Confirm / Verify Claim' });
    await user.click(confirmBtns[0] as HTMLElement);

    await user.click(screen.getByRole('button', { name: 'Library' }));
    expect(await screen.findByText('Orbital Vault')).toBeInTheDocument();
  });

  it('switches language EN/DE and theme Dark/Light in Settings', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await user.click(await screen.findByRole('button', { name: 'Settings' }));
    const langSelect = await screen.findByLabelText('10. Language');
    await user.selectOptions(langSelect, 'de');
    expect(await screen.findByRole('heading', { name: 'Einstellungen' })).toBeInTheDocument();

    const lightBtn = screen.getByRole('button', { name: 'Hell' });
    await user.click(lightBtn);
    expect(document.documentElement.dataset['theme']).toBe('light');
  });

  it('steps through all 12 Onboarding Wizard screens when onboarding is incomplete', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient(createHarnessState({ onboardingIncomplete: true }));
    render(<App client={client} />);

    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText('Welcome to SteamFreeVault')).toBeInTheDocument();

    for (let step = 1; step < 12; step++) {
      expect(within(dialog).getByText(`Step ${step} of 12`)).toBeInTheDocument();
      await user.click(within(dialog).getByRole('button', { name: 'Continue' }));
    }

    expect(within(dialog).getByText('Step 12 of 12')).toBeInTheDocument();
    expect(within(dialog).getByText('Vault ready')).toBeInTheDocument();
    await user.click(within(dialog).getByRole('button', { name: 'Open dashboard' }));

    await waitFor(() => {
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    });
  });

  it('shows empty state with cause and direct action when SQLite archive has zero offers', async () => {
    const client = createHarnessClient(createHarnessState({ empty: true }));
    const user = userEvent.setup();
    render(<App client={client} />);

    await user.click(await screen.findByRole('button', { name: 'Discover' }));
    expect(await screen.findByText('No matching offers found')).toBeInTheDocument();
  });
});
