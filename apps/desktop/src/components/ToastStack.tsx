import { useEffect, useRef } from 'react';
import { Icon, type IconName } from './Icon';

export type ToastTone = 'success' | 'danger' | 'info';

export interface ToastItem {
  /** Stable identifier used for the React key and the dismiss callback. */
  id: number;
  message: string;
  tone: ToastTone;
}

interface ToastStackProps {
  toasts: readonly ToastItem[];
  onDismiss: (id: number) => void;
  /** Accessible name of the dismiss button, supplied by the active locale. */
  dismissLabel: string;
  /** Time until a toast dismisses itself. Set to 0 to keep it until cancelled. */
  durationMs?: number;
}

const TONE_ICON: Record<ToastTone, IconName> = {
  success: 'checkSquare',
  danger: 'error',
  info: 'info',
};

const DEFAULT_DURATION_MS = 6000;

/**
 * Bounded queue of transient confirmations. Toasts are announced politely so a
 * screen reader does not interrupt the current task, and each toast owns its
 * own timer: adding a second toast never restarts the countdown of the first.
 */
export function ToastStack({
  toasts,
  onDismiss,
  dismissLabel,
  durationMs = DEFAULT_DURATION_MS,
}: ToastStackProps) {
  if (toasts.length === 0) {
    return null;
  }

  return (
    <div className="toast-region" role="status" aria-live="polite">
      <ul className="toast-stack">
        {toasts.map((toast) => (
          <ToastRow
            key={toast.id}
            toast={toast}
            onDismiss={onDismiss}
            dismissLabel={dismissLabel}
            durationMs={durationMs}
          />
        ))}
      </ul>
    </div>
  );
}

interface ToastRowProps {
  toast: ToastItem;
  onDismiss: (id: number) => void;
  dismissLabel: string;
  durationMs: number;
}

function ToastRow({ toast, onDismiss, dismissLabel, durationMs }: ToastRowProps) {
  const { id } = toast;
  const dismissRef = useRef(onDismiss);

  useEffect(() => {
    dismissRef.current = onDismiss;
  }, [onDismiss]);

  // The countdown belongs to this toast id; a new callback identity must not
  // grant an extra full duration.
  useEffect(() => {
    if (durationMs <= 0) {
      return undefined;
    }
    const timer = window.setTimeout(() => {
      dismissRef.current(id);
    }, durationMs);
    return () => {
      window.clearTimeout(timer);
    };
  }, [id, durationMs]);

  return (
    <li className={`toast toast-${toast.tone}`}>
      <Icon name={TONE_ICON[toast.tone]} className="toast-icon" />
      <span className="toast-message">{toast.message}</span>
      <button
        type="button"
        className="btn btn-ghost toast-dismiss"
        aria-label={dismissLabel}
        onClick={() => { onDismiss(id); }}
      >
        <Icon name="close" size={14} />
      </button>
    </li>
  );
}
