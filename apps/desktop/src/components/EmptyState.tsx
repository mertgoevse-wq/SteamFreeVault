import emptyVaultIllustration from '../assets/empty-vault-illustration.webp';
import { Icon } from './Icon';

interface EmptyStateProps {
  title: string;
  body: string;
  actionLabel?: string;
  onAction?: () => void;
}

export function EmptyState({ title, body, actionLabel, onAction }: EmptyStateProps) {
  return (
    <div className="empty-state">
      <img
        src={emptyVaultIllustration}
        alt={title}
        width={160}
        height={120}
        className="empty-illustration"
      />
      <h2>{title}</h2>
      <p className="empty-copy">{body}</p>
      {actionLabel && onAction ? (
        <button type="button" className="btn btn-primary" onClick={onAction}>
          <Icon name="scan" />
          <span>{actionLabel}</span>
        </button>
      ) : null}
    </div>
  );
}
