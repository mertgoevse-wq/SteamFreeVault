import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { en } from '../i18n';
import {
  createAuroraDemoSnapshot,
  generateSyntheticGameWallEntries,
} from '../lib/auroraHarness';
import type { GameWallEntry } from '../types/aurora';
import { GameWallView } from './GameWallView';

describe('Universal Game Wall 2.0 and virtualization benchmark', () => {
  it('switches across all 7 view modes, filters entries, and supports undo on reversible edits', async () => {
    const user = userEvent.setup();
    const snapshot = createAuroraDemoSnapshot();
    const updatedGames: GameWallEntry[] = [];

    render(
      <GameWallView
        games={snapshot.games}
        collections={snapshot.collections}
        savedFilters={snapshot.savedFilters}
        onUpdateGame={(entry) => {
          updatedGames.push(entry);
        }}
        onBatchUpdateGames={vi.fn()}
        onSaveFilter={vi.fn()}
        onOpenCinema={vi.fn()}
        onOpenStore={vi.fn()}
        t={en}
      />,
    );

    const modes = [
      'Cinematic Grid',
      'Compact Grid',
      'List View',
      'Cover Wall',
      'Poster View',
      'Timeline View',
      'Collections View',
    ];
    for (const label of modes) {
      const tab = screen.getByRole('tab', { name: label });
      await user.click(tab);
      expect(tab).toHaveAttribute('aria-selected', 'true');
    }

    await user.click(screen.getByRole('button', { name: 'DRM-free' }));
    expect(screen.getByText('Harbor Signal: Maritime Logistics')).toBeInTheDocument();
    expect(screen.queryByText('Iron Spire: Siege Chronicles')).not.toBeInTheDocument();

    const favButtons = screen.getAllByRole('button', { name: 'Favorite' });
    await user.click(favButtons[0] as HTMLElement);
    expect(updatedGames.length).toBe(1);

    const undoButton = screen.getByRole('button', { name: 'Undo last edit' });
    await user.click(undoButton);
    expect(updatedGames.length).toBe(2);
  });

  it('keeps virtualized DOM node count strictly below 120 for 100 / 1,000 / 5,000 / 10,000 / 50,000 synthetic entries', () => {
    const sizes = [100, 1_000, 5_000, 10_000, 50_000] as const;

    for (const size of sizes) {
      const synthetic = generateSyntheticGameWallEntries(size);
      const { unmount } = render(
        <GameWallView
          games={synthetic}
          collections={[]}
          savedFilters={[]}
          onUpdateGame={vi.fn()}
          onBatchUpdateGames={vi.fn()}
          onSaveFilter={vi.fn()}
          onOpenCinema={vi.fn()}
          onOpenStore={vi.fn()}
          t={en}
        />,
      );

      const renderedItems = screen.getAllByTestId('game-wall-item');
      expect(renderedItems.length, `rendered DOM items for ${size} entries`).toBeGreaterThan(0);
      expect(renderedItems.length, `rendered DOM items for ${size} entries`).toBeLessThan(120);
      expect(screen.getByTestId('wall-virtual-metrics')).toHaveTextContent(String(size));

      // Verify scrolling shifts the virtual window without bloating DOM nodes.
      const viewport = screen.getByLabelText('Virtualized game wall');
      fireEvent.scroll(viewport, { target: { scrollTop: 3200 } });
      const afterScroll = screen.getAllByTestId('game-wall-item');
      expect(afterScroll.length).toBeLessThan(120);

      unmount();
    }
  });
});
