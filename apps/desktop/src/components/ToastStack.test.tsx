import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ToastStack, type ToastItem } from './ToastStack';

function toast(id: number, message: string): ToastItem {
  return { id, message, tone: 'success' };
}

describe('ToastStack', () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  it('renders nothing while no toast is active', () => {
    const { container } = render(
      <ToastStack toasts={[]} onDismiss={() => { /* no toast to dismiss */ }} dismissLabel="Dismiss" />,
    );
    expect(container).toBeEmptyDOMElement();
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
  });

  it('announces active toasts politely and removes them through the dismiss button', async () => {
    const user = userEvent.setup();
    const onDismiss = vi.fn();
    render(
      <ToastStack
        toasts={[toast(1, 'Scan finished')]}
        onDismiss={onDismiss}
        dismissLabel="Dismiss"
      />,
    );

    const region = screen.getByRole('status');
    expect(region).toHaveAttribute('aria-live', 'polite');
    expect(region).toHaveTextContent('Scan finished');

    await user.click(screen.getByRole('button', { name: 'Dismiss' }));
    expect(onDismiss).toHaveBeenCalledWith(1);
  });

  it('dismisses a toast automatically after the given duration', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    render(
      <ToastStack
        toasts={[toast(7, 'Settings saved')]}
        onDismiss={onDismiss}
        dismissLabel="Dismiss"
        durationMs={4000}
      />,
    );

    act(() => {
      vi.advanceTimersByTime(3999);
    });
    expect(onDismiss).not.toHaveBeenCalled();

    act(() => {
      vi.advanceTimersByTime(1);
    });
    expect(onDismiss).toHaveBeenCalledWith(7);
  });

  it('keeps the dismiss timer of one toast alive when another toast is added', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    const { rerender } = render(
      <ToastStack
        toasts={[toast(1, 'First')]}
        onDismiss={onDismiss}
        dismissLabel="Dismiss"
        durationMs={1000}
      />,
    );

    act(() => {
      vi.advanceTimersByTime(600);
    });
    rerender(
      <ToastStack
        toasts={[toast(1, 'First'), toast(2, 'Second')]}
        onDismiss={onDismiss}
        dismissLabel="Dismiss"
        durationMs={1000}
      />,
    );

    act(() => {
      vi.advanceTimersByTime(400);
    });
    expect(onDismiss).toHaveBeenCalledWith(1);
    expect(onDismiss).not.toHaveBeenCalledWith(2);
  });
});
