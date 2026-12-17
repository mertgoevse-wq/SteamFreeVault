import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { LoadingSkeleton } from './Skeleton';

describe('LoadingSkeleton', () => {
  it('exposes exactly one polite status message and marks the container busy', () => {
    const { container } = render(<LoadingSkeleton label="Loading vault data..." />);

    const statuses = screen.getAllByRole('status');
    expect(statuses).toHaveLength(1);
    expect(statuses[0]).toHaveAttribute('aria-live', 'polite');
    expect(statuses[0]).toHaveTextContent('Loading vault data...');

    const shell = container.querySelector('.skeleton-shell');
    expect(shell).toHaveAttribute('aria-busy', 'true');
  });

  it('hides every placeholder shape from assistive technology', () => {
    const { container } = render(<LoadingSkeleton label="Loading vault data..." />);

    const shapes = container.querySelectorAll('.skeleton-block');
    expect(shapes.length).toBeGreaterThan(0);
    for (const shape of shapes) {
      expect(shape).toHaveAttribute('aria-hidden', 'true');
    }
  });

  it('mirrors the overview layout so the first paint matches the final card grid', () => {
    const { container } = render(<LoadingSkeleton label="Loading vault data..." />);

    expect(container.querySelector('.kpi-grid')).toBeInTheDocument();
    expect(container.querySelectorAll('.kpi-grid > *')).toHaveLength(4);
    expect(container.querySelector('.tier-grid')).toBeInTheDocument();
    expect(container.querySelectorAll('.tier-grid > *')).toHaveLength(4);
    expect(container.querySelector('.two-col-grid')).toBeInTheDocument();
  });

  it('renders the label only once so a screen reader announces the load a single time', () => {
    render(<LoadingSkeleton label="Loading vault data..." />);

    expect(screen.getAllByText('Loading vault data...')).toHaveLength(1);
  });
});
