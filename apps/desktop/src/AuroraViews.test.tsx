import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';
import { App } from './App';
import { createHarnessClient } from './lib/ipc';

describe('Project Aurora Desktop Views Integration', () => {
  beforeEach(() => {
    window.localStorage.clear();
    window.history.replaceState({}, '', '/');
  });

  it('opens every single one of the 22 grouped sidebar views cleanly with zero dead links', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await screen.findByRole('heading', { name: 'Vault overview' });
    const nav = screen.getByRole('navigation', { name: 'Primary navigation' });

    const navChecks: ReadonlyArray<[string, string]> = [
      ['Vault Radar', 'Vault Radar'],
      ['Game Wall', 'Universal Game Wall 2.0'],
      ['Game Cinema', 'Aurora Game Cinema'],
      ['Deals', 'Deals and Deal Agent'],
      ['Bundles', 'Bundle Intelligence'],
      ['Wishlist', 'Unified Wishlist'],
      ['Duplicate Intelligence', 'Duplicate Intelligence'],
      ['DLC Guardian', 'DLC Guardian'],
      ['Hardware Lab', 'Hardware Lab'],
      ['PlayNext', 'PlayNext Studio'],
      ['Collection Atlas', 'Collection Atlas'],
      ['Vault Doctor', 'Vault Doctor'],
      ['Backlog Studio', 'Backlog Studio'],
      ['Game Journal', 'Game Journal'],
      ['Collections', 'Collections'],
      ['Vault Passport', 'Vault Passport'],
      ['Claim Sentinel', 'Claim Sentinel'],
      ['Activity', 'Activity and Analytics'],
      ['Notifications', 'Notification Center'],
      ['Store Doctor', 'Store Doctor'],
      ['Settings', 'Settings'],
    ];

    for (const [buttonName, expectedHeading] of navChecks) {
      const btn = within(nav).getByRole('button', { name: buttonName });
      await user.click(btn);
      expect(
        await screen.findByRole('heading', { name: expectedHeading, level: 1 }),
      ).toBeInTheDocument();
    }
  }, 30_000);

  it('supports Vault Radar 10 lenses, Offer Evidence popover, and GamerPower attribution', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Vault Radar' }));
    expect(await screen.findByRole('heading', { name: 'Vault Radar' })).toBeInTheDocument();

    const tabs = screen.getAllByRole('tab');
    expect(tabs.length).toBe(10);
    expect(screen.getByRole('link', { name: 'gamerpower.com' })).toHaveAttribute(
      'href',
      'https://www.gamerpower.com',
    );

    const evidenceBtns = screen.getAllByRole('button', { name: 'Offer Evidence' });
    await user.click(evidenceBtns[0] as HTMLElement);
    expect(screen.getByRole('region', { name: 'Offer Evidence Snapshot' })).toBeInTheDocument();
  });

  it('supports Aurora Game Cinema muted trailer queue, Theater Mode, and Media Cache clear', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Game Cinema' }));
    expect(await screen.findByRole('heading', { name: 'Aurora Game Cinema' })).toBeInTheDocument();

    expect(screen.getByRole('button', { name: 'Muted by default' })).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Theater Mode' }));
    expect(screen.getByRole('button', { name: 'Exit Theater Mode' })).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Clear cache' }));
    expect(await screen.findByRole('status')).toHaveTextContent('Media cache cleared.');
  });

  it('supports Deals Agent feedback, Time Machine coverage gaps, and Value Tracker non-resale notice', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Deals' }));
    expect(await screen.findByRole('heading', { name: 'Deals and Deal Agent' })).toBeInTheDocument();

    await user.click(screen.getByRole('tab', { name: 'Time Machine' }));
    expect(screen.getByText('Observed Price History (Time Machine)')).toBeInTheDocument();
    expect(screen.getByText('Coverage gap')).toBeInTheDocument();

    await user.click(screen.getByRole('tab', { name: 'Value Tracker' }));
    expect(screen.getByText('Non-resale disclosure')).toBeInTheDocument();
  });

  it('renders Hardware Lab Dell Latitude 5530 preset, Vault Doctor 11 checks with undoable fix, and Claim Sentinel 13 checks', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });

    await user.click(within(nav).getByRole('button', { name: 'Hardware Lab' }));
    expect(await screen.findByText('Dell Latitude 5530 (Built-in Preset)')).toBeInTheDocument();
    expect(screen.getByText(/Zero fabricated FPS numbers/)).toBeInTheDocument();

    await user.click(within(nav).getByRole('button', { name: 'Vault Doctor' }));
    expect(await screen.findByRole('heading', { name: 'Vault Doctor' })).toBeInTheDocument();
    const fixBtn = screen.getByRole('button', { name: 'Tag orphan DLCs for review' });
    await user.click(fixBtn);
    expect(await screen.findByRole('button', { name: 'Undo fix' })).toBeInTheDocument();

    await user.click(within(nav).getByRole('button', { name: 'Claim Sentinel' }));
    expect(await screen.findByText('AUTO_CLAIM_UNSUPPORTED')).toBeInTheDocument();
    expect(screen.getByText('13. Authorized auto-claim policy gate')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Run Dry Run check' }));
    expect(await screen.findByRole('status')).toHaveTextContent('Dry-run validation recorded');

    await user.click(within(nav).getByRole('button', { name: 'Store Doctor' }));
    expect(await screen.findByText('11-capability truthful matrix')).toBeInTheDocument();
    expect(screen.getByText('Outage isolated')).toBeInTheDocument();
  }, 15_000);

  it('supports Vault Passport manual JSON import and Game Journal entries with exports', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    const nav = await screen.findByRole('navigation', { name: 'Primary navigation' });
    await user.click(within(nav).getByRole('button', { name: 'Vault Passport' }));
    await user.click(await screen.findByRole('button', { name: 'Import JSON' }));
    expect(await screen.findByRole('status')).toHaveTextContent('Imported 1 library entries');

    await user.click(within(nav).getByRole('button', { name: 'Game Journal' }));
    await user.type(await screen.findByLabelText('Journal entry title'), 'Completed Chapter 2');
    await user.click(screen.getByRole('button', { name: 'Save' }));
    expect(await screen.findByText(/Completed Chapter 2/)).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Export Markdown' }));
    expect(await screen.findByRole('status')).toHaveTextContent('MD journal export');
  });

  it('supports Home Dashboard customization and Aurora Concierge queries in Command Palette', async () => {
    const user = userEvent.setup();
    const client = createHarnessClient();
    render(<App client={client} />);

    await screen.findByRole('heading', { name: 'Vault overview' });
    await user.click(screen.getByRole('button', { name: 'Customize home' }));
    expect(screen.getByText('Personalize Home Dashboard')).toBeInTheDocument();

    await user.keyboard('{Control>}k{/Control}');
    const palette = await screen.findByRole('dialog', { name: 'Command palette' });
    const search = within(palette).getByRole('textbox', { name: 'Search views' });
    await user.type(search, 'laptop');
    const options = within(palette).getAllByRole('option');
    expect(options[0]).toHaveTextContent('Dell Latitude 5530');
    await user.keyboard('{Enter}');
    expect(await screen.findByRole('heading', { name: 'Hardware Lab' })).toBeInTheDocument();
  });
});
