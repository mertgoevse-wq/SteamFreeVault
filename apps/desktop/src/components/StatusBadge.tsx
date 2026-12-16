import type { TranslationCatalog } from '../i18n';
import type {
  OfferStatus,
  OwnershipStatus,
  ProviderHealthStatus,
  VerificationStatus,
} from '../types/vault';
import { Icon, type IconName } from './Icon';

function statusTone(status: OfferStatus): { cls: string; icon: IconName } {
  switch (status) {
    case 'CLAIMED':
    case 'ALREADY_OWNED':
      return { cls: 'badge badge-success', icon: 'shieldCheck' };
    case 'NEW':
    case 'AVAILABLE':
    case 'PENDING':
      return { cls: 'badge badge-accent', icon: 'tag' };
    case 'MANUAL_ACTION_REQUIRED':
    case 'AUTH_REQUIRED':
    case 'RATE_LIMITED':
    case 'UNVERIFIED':
      return { cls: 'badge badge-warning', icon: 'clock' };
    case 'BASE_GAME_REQUIRED':
    case 'REGION_UNAVAILABLE':
    case 'EXPIRED':
    case 'FAILED':
    case 'PROVIDER_UNAVAILABLE':
    case 'AUTO_CLAIM_UNSUPPORTED':
    case 'SKIPPED':
      return { cls: 'badge badge-danger', icon: 'warning' };
  }
}

function verificationTone(status: VerificationStatus): { cls: string; icon: IconName } {
  switch (status) {
    case 'VERIFIED':
      return { cls: 'badge badge-success', icon: 'shieldCheck' };
    case 'UNVERIFIED':
    case 'AMBIGUOUS_LICENSE':
      return { cls: 'badge badge-warning', icon: 'info' };
    case 'PRICE_MISMATCH':
    case 'REGION_BLOCKED':
    case 'BASE_GAME_MISSING':
      return { cls: 'badge badge-danger', icon: 'error' };
  }
}

function providerTone(status: ProviderHealthStatus): { cls: string; icon: IconName } {
  switch (status) {
    case 'HEALTHY':
      return { cls: 'badge badge-success', icon: 'shieldCheck' };
    case 'DEGRADED':
    case 'RATE_LIMITED':
      return { cls: 'badge badge-warning', icon: 'warning' };
    case 'UNREACHABLE':
      return { cls: 'badge badge-danger', icon: 'error' };
    case 'NOT_CONFIGURED':
      return { cls: 'badge', icon: 'key' };
  }
}

export function OfferStatusBadge({
  status,
  t,
}: {
  status: OfferStatus;
  t: TranslationCatalog;
}) {
  const tone = statusTone(status);
  return (
    <span className={tone.cls}>
      <Icon name={tone.icon} size={14} />
      <span>{t.statuses[status]}</span>
    </span>
  );
}

export function VerificationBadge({
  status,
  t,
}: {
  status: VerificationStatus;
  t: TranslationCatalog;
}) {
  const tone = verificationTone(status);
  return (
    <span className={tone.cls}>
      <Icon name={tone.icon} size={14} />
      <span>{t.verification[status]}</span>
    </span>
  );
}

export function OwnershipBadge({
  ownership,
  t,
}: {
  ownership: OwnershipStatus;
  t: TranslationCatalog;
}) {
  const cls =
    ownership === 'OWNED'
      ? 'badge badge-success'
      : ownership === 'NOT_OWNED'
        ? 'badge'
        : 'badge badge-warning';
  return <span className={cls}>{t.ownership[ownership]}</span>;
}

export function ProviderHealthBadge({
  health,
  t,
}: {
  health: ProviderHealthStatus;
  t: TranslationCatalog;
}) {
  const tone = providerTone(health);
  return (
    <span className={tone.cls}>
      <Icon name={tone.icon} size={14} />
      <span>{t.providerHealth[health]}</span>
    </span>
  );
}
