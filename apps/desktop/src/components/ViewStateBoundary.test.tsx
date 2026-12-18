import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { en } from '../i18n';
import type { ViewBoundaryState } from '../types/aurora';
import { ViewStateBoundary } from './ViewStateBoundary';

describe('ViewStateBoundary', () => {
  const states: readonly ViewBoundaryState[] = [
    'loading',
    'empty',
    'error',
    'offline',
    'partial',
    'permission-required',
    'ready',
  ];

  for (const state of states) {
    it(`renders ${state} state cleanly with explicit feedback`, () => {
      const { container } = render(
        <ViewStateBoundary
          state={state}
          t={en}
          onRetry={vi.fn()}
          onPrimaryAction={vi.fn()}
          primaryActionLabel="Take action"
        >
          <div>Live child content</div>
        </ViewStateBoundary>,
      );

      expect(container.querySelector(`[data-view-state="${state}"]`)).not.toBeNull();
      if (state === 'ready' || state === 'offline' || state === 'partial') {
        expect(screen.getByText('Live child content')).toBeInTheDocument();
      } else {
        expect(screen.queryByText('Live child content')).not.toBeInTheDocument();
      }
    });
  }
});
