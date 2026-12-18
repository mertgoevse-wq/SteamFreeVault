import type { ReactNode } from 'react';
import type { TranslationCatalog } from '../i18n';
import type { ViewBoundaryState } from '../types/aurora';
import { EmptyState } from './EmptyState';
import { Icon } from './Icon';
import { LoadingSkeleton } from './Skeleton';

interface ViewStateBoundaryProps {
  state: ViewBoundaryState;
  t: TranslationCatalog;
  title?: string;
  message?: string;
  onRetry?: () => void;
  onPrimaryAction?: () => void;
  primaryActionLabel?: string;
  children: ReactNode;
}

export function ViewStateBoundary({
  state,
  t,
  title,
  message,
  onRetry,
  onPrimaryAction,
  primaryActionLabel,
  children,
}: ViewStateBoundaryProps) {
  if (state === 'loading') {
    return (
      <div data-view-state="loading">
        <LoadingSkeleton label={title ?? t.aurora.states.loadingTitle} />
      </div>
    );
  }

  if (state === 'empty') {
    return (
      <div data-view-state="empty">
        <EmptyState
          title={title ?? t.aurora.states.emptyTitle}
          body={message ?? t.aurora.states.emptyBody}
          actionLabel={primaryActionLabel}
          onAction={onPrimaryAction}
        />
      </div>
    );
  }

  if (state === 'error') {
    return (
      <section className="notice-banner notice-banner-danger" role="alert" data-view-state="error">
        <div className="notice-copy">
          <div className="toolbar-group">
            <Icon name="error" />
            <strong>{title ?? t.aurora.states.errorTitle}</strong>
          </div>
          <span>{message ?? t.aurora.states.errorBody}</span>
        </div>
        {onRetry ? (
          <button type="button" className="btn" onClick={onRetry}>
            <Icon name="scan" />
            <span>{t.aurora.states.retryAction}</span>
          </button>
        ) : null}
      </section>
    );
  }

  if (state === 'permission-required') {
    return (
      <section className="surface-card" data-view-state="permission-required">
        <div className="toolbar">
          <div className="toolbar-group">
            <Icon name="lock" />
            <h2>{title ?? t.aurora.states.permissionTitle}</h2>
          </div>
          {onPrimaryAction ? (
            <button type="button" className="btn btn-primary" onClick={onPrimaryAction}>
              <Icon name="settings" />
              <span>{primaryActionLabel ?? t.aurora.states.configureAction}</span>
            </button>
          ) : null}
        </div>
        <p className="page-subtitle">{message ?? t.aurora.states.permissionBody}</p>
      </section>
    );
  }

  return (
    <div className="list-stack" data-view-state={state}>
      {state === 'offline' ? (
        <div className="notice-banner notice-banner-warning" role="status">
          <div className="notice-copy">
            <div className="toolbar-group">
              <Icon name="wifiOff" />
              <strong>{title ?? t.aurora.states.offlineTitle}</strong>
            </div>
            <span>{message ?? t.aurora.states.offlineBody}</span>
          </div>
          {onRetry ? (
            <button type="button" className="btn" onClick={onRetry}>
              {t.aurora.states.retryAction}
            </button>
          ) : null}
        </div>
      ) : null}

      {state === 'partial' ? (
        <div className="notice-banner" role="status">
          <div className="notice-copy">
            <div className="toolbar-group">
              <Icon name="info" />
              <strong>{title ?? t.aurora.states.partialTitle}</strong>
            </div>
            <span>{message ?? t.aurora.states.partialBody}</span>
          </div>
          {onPrimaryAction ? (
            <button type="button" className="btn" onClick={onPrimaryAction}>
              {primaryActionLabel ?? t.aurora.states.configureAction}
            </button>
          ) : null}
        </div>
      ) : null}

      {children}
    </div>
  );
}
