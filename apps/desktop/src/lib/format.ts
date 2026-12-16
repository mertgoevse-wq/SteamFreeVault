import type { Offer } from '../types/vault';

const ALLOWED_HTTPS_HOSTS = new Set([
  'store.steampowered.com',
  'steamcommunity.com',
  'www.gamerpower.com',
  'gamerpower.com',
  'isthereanydeal.com',
  'steamdb.info',
  'github.com',
]);

export function isValidExternalUrl(raw: string): boolean {
  const trimmed = raw.trim();
  if (!trimmed || trimmed.length > 2048) {
    return false;
  }

  if (trimmed.startsWith('steam://')) {
    const rest = trimmed.slice('steam://'.length);
    if (!rest.startsWith('store/')) {
      return false;
    }
    const appId = rest.slice('store/'.length);
    return appId.length > 0 && /^\d+$/.test(appId);
  }

  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    return false;
  }

  if (parsed.protocol !== 'https:') {
    return false;
  }
  if (parsed.username !== '' || parsed.password !== '') {
    return false;
  }
  const host = parsed.hostname.toLowerCase();
  if (!ALLOWED_HTTPS_HOSTS.has(host)) {
    return false;
  }
  if (parsed.pathname.includes('..')) {
    return false;
  }
  if (host === 'store.steampowered.com') {
    const segments = parsed.pathname.split('/').filter(Boolean);
    if (segments[0] === 'account' && segments[1] === 'licenses') {
      return true;
    }
    if (
      (segments[0] === 'app' || segments[0] === 'sub' || segments[0] === 'bundle') &&
      segments[1] !== undefined &&
      /^\d+$/.test(segments[1])
    ) {
      return true;
    }
    return false;
  }
  return true;
}

export function formatMoneyCents(
  cents: number | null,
  currency: string | null,
  locale: string,
): string {
  if (cents === null) {
    return '0.00';
  }
  const code = (currency ?? 'USD').toUpperCase();
  const amount = cents / 100;
  try {
    return new Intl.NumberFormat(locale === 'de' ? 'de-DE' : 'en-US', {
      style: 'currency',
      currency: code,
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    }).format(amount);
  } catch {
    return `${amount.toFixed(2)} ${code}`;
  }
}

export function formatDateTime(
  iso: string | null,
  locale: string,
  fallback: string,
): string {
  if (!iso) {
    return fallback;
  }
  const dt = new Date(iso);
  if (Number.isNaN(dt.getTime())) {
    return fallback;
  }
  return new Intl.DateTimeFormat(locale === 'de' ? 'de-DE' : 'en-US', {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(dt);
}

export function formatCountdown(
  expiresAt: string | null,
  nowMs: number,
  expiredLabel: string,
  noneLabel: string,
  template: string,
): string {
  if (!expiresAt) {
    return noneLabel;
  }
  const endMs = Date.parse(expiresAt);
  if (Number.isNaN(endMs)) {
    return noneLabel;
  }
  const diffMs = endMs - nowMs;
  if (diffMs <= 0) {
    return expiredLabel;
  }
  const totalMinutes = Math.floor(diffMs / 60_000);
  const days = Math.floor(totalMinutes / (60 * 24));
  const hours = Math.floor((totalMinutes % (60 * 24)) / 60);
  const minutes = totalMinutes % 60;

  let span: string;
  if (days > 0) {
    span = `${days}d ${hours}h`;
  } else if (hours > 0) {
    span = `${hours}h ${minutes}m`;
  } else {
    span = `${Math.max(1, minutes)}m`;
  }
  return template.replace('{time}', span);
}

export function isExpiringSoon(expiresAt: string | null, nowMs: number, hours = 48): boolean {
  if (!expiresAt) {
    return false;
  }
  const endMs = Date.parse(expiresAt);
  if (Number.isNaN(endMs)) {
    return false;
  }
  const diff = endMs - nowMs;
  return diff > 0 && diff <= hours * 3_600_000;
}

export function resolveOfferCoverUrl(offer: Pick<Offer, 'image_url' | 'steam_app_id'>): string | null {
  if (offer.image_url && offer.image_url.trim().length > 0) {
    return offer.image_url.trim();
  }
  if (offer.steam_app_id !== null) {
    return `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/${offer.steam_app_id}/header.jpg`;
  }
  return null;
}

export function isOfferRegionAvailable(offer: Offer, regionCode: string): boolean {
  const normalized = regionCode.trim().toUpperCase();
  const avail = offer.regional_availability;
  switch (avail.kind) {
    case 'GLOBAL':
      return true;
    case 'UNKNOWN':
      return true;
    case 'RESTRICTED':
      return avail.regions.map((r) => r.toUpperCase()).includes(normalized);
    case 'UNAVAILABLE_IN_REGION':
      return avail.regions.toUpperCase() !== normalized;
  }
}

export function formatIntervalLabel(
  minutes: number,
  minutesTemplate: string,
  hoursTemplate: string,
): string {
  if (minutes < 60) {
    return minutesTemplate.replace('{minutes}', String(minutes));
  }
  const hours = Math.round(minutes / 60);
  return hoursTemplate.replace('{hours}', String(hours));
}
