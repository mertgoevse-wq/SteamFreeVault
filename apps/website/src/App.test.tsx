import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { App } from './App';
import { TRANSLATIONS } from './i18n/translations';

const BANNED_WORDS = [
  'seamless',
  'robust',
  'comprehensive',
  'leverage',
  'supercharge',
  'revolutionary',
  'cutting-edge',
  'next-generation',
  'delve',
  'tapestry',
];

const RELEASES_URL = 'https://github.com/mertgoevse-wq/SteamFreeVault/releases';

function flattenStrings(value: unknown): string[] {
  if (typeof value === 'string') {
    return [value];
  }
  if (Array.isArray(value)) {
    return value.flatMap(flattenStrings);
  }
  if (value !== null && typeof value === 'object') {
    return Object.values(value).flatMap(flattenStrings);
  }
  return [];
}

describe('Project Aurora website', () => {
  it('renders all 15 showcase sections with semantic landmarks and skip link', () => {
    render(<App />);

    const skipLink = screen.getByRole('link', { name: /skip to main content/i });
    expect(skipLink).toHaveAttribute('href', '#main-content');

    expect(screen.getByRole('banner')).toBeInTheDocument();
    expect(screen.getByRole('navigation', { name: /primary/i })).toBeInTheDocument();
    expect(screen.getByRole('main')).toHaveAttribute('id', 'main-content');
    expect(screen.getByRole('contentinfo')).toBeInTheDocument();

    const sections = document.querySelectorAll('main > section[data-section-index]');
    expect(sections.length).toBe(14);
    expect(document.querySelector('footer[data-section-index="15"]')).toBeInTheDocument();
  });

  it('switches cleanly between English and German copy', async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(document.documentElement.lang).toBe('en');
    expect(screen.getByText(/Your games\. Your universe\. Your intelligence\./i)).toBeInTheDocument();

    const deButton = screen.getByRole('button', { name: 'DE' });
    await user.click(deButton);

    expect(document.documentElement.lang).toBe('de');
    expect(screen.getByText(/Deine Spiele\. Dein Universum\. Deine Intelligenz\./i)).toBeInTheDocument();

    const enButton = screen.getByRole('button', { name: 'EN' });
    await user.click(enButton);

    expect(document.documentElement.lang).toBe('en');
    expect(screen.getByText(/Your games\. Your universe\. Your intelligence\./i)).toBeInTheDocument();
  });

  it('renders automatic static architectural fallback when WebGL is unavailable and supports manual static toggle', async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(screen.getByTestId('vault-fallback')).toBeInTheDocument();

    const toggle = screen.getByRole('button', { name: /static mode|pause 3d/i });
    expect(toggle).toHaveAttribute('aria-pressed');
    const before = toggle.getAttribute('aria-pressed');
    await user.click(toggle);
    expect(toggle.getAttribute('aria-pressed')).not.toBe(before);
  });

  it('respects prefers-reduced-motion by defaulting to static vault presentation', () => {
    const matchMediaSpy = vi.spyOn(window, 'matchMedia').mockImplementation((query: string) => ({
      matches: query === '(prefers-reduced-motion: reduce)',
      media: query,
      onchange: null,
      addListener: () => undefined,
      removeListener: () => undefined,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
      dispatchEvent: () => false,
    }));

    render(<App />);
    const toggle = screen.getByRole('button', { name: /static mode|pause 3d|enable 3d/i });
    expect(toggle).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByTestId('vault-fallback')).toBeInTheDocument();

    matchMediaSpy.mockRestore();
  });

  it('supports interactive Game Wall mode switching between Grid, List, and Timeline', async () => {
    const user = userEvent.setup();
    render(<App />);

    const wallSection = screen.getByRole('region', {
      name: /inspect your library in grid, list, or timeline view/i,
    });
    const listBtn = within(wallSection).getByRole('button', { name: /^list$/i });
    const timelineBtn = within(wallSection).getByRole('button', { name: /^timeline$/i });
    const gridBtn = within(wallSection).getByRole('button', { name: /^grid$/i });

    expect(gridBtn).toHaveAttribute('aria-pressed', 'true');
    await user.click(listBtn);
    expect(listBtn).toHaveAttribute('aria-pressed', 'true');
    expect(within(wallSection).getByTestId('game-wall-list')).toBeInTheDocument();

    await user.click(timelineBtn);
    expect(timelineBtn).toHaveAttribute('aria-pressed', 'true');
    expect(within(wallSection).getByTestId('game-wall-timeline')).toBeInTheDocument();
  });

  it('exposes honest pre-release GitHub release links and AUTO_CLAIM_UNSUPPORTED posture', () => {
    render(<App />);

    const releaseLinks = screen
      .getAllByRole('link')
      .filter((link) => link.getAttribute('href') === RELEASES_URL);
    expect(releaseLinks.length).toBeGreaterThanOrEqual(2);

    expect(screen.getAllByText(/v2\.0\.0-beta\.1/i).length).toBeGreaterThanOrEqual(1);
    expect(screen.getAllByText(/AUTO_CLAIM_UNSUPPORTED/).length).toBeGreaterThanOrEqual(1);
  });

  it('contains zero banned hype words, zero em-dashes, and zero autoplay audio elements', () => {
    const allCopy = flattenStrings(TRANSLATIONS).join('\n');

    for (const word of BANNED_WORDS) {
      expect(allCopy.toLowerCase()).not.toContain(word);
    }

    expect(allCopy).not.toContain('\u2014');

    render(<App />);
    expect(document.querySelectorAll('audio[autoplay], video[autoplay]').length).toBe(0);
  });
});
