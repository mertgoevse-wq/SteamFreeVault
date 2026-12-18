import type { IconName } from '../components/Icon';
import type { TranslationCatalog } from '../i18n';
import type { AuroraView } from '../types/aurora';

export interface AuroraNavEntry {
  view: AuroraView;
  label: string;
  icon: IconName;
  count?: number;
}

export interface AuroraNavGroup {
  id: 'home' | 'discover' | 'intelligence' | 'personal' | 'system';
  title: string;
  items: AuroraNavEntry[];
}

export function buildAuroraNavGroups(
  t: TranslationCatalog,
  counts: {
    freeToKeepCount: number;
    queueCount: number;
    unreadNotifications: number;
    duplicatesCount: number;
  },
): AuroraNavGroup[] {
  return [
    {
      id: 'home',
      title: t.aurora.groups.home,
      items: [
        { view: 'overview', label: t.aurora.nav.overview, icon: 'overview' },
        {
          view: 'vault-radar',
          label: t.aurora.nav.vaultRadar,
          icon: 'radar',
          count: counts.freeToKeepCount,
        },
        { view: 'game-wall', label: t.aurora.nav.gameWall, icon: 'library' },
      ],
    },
    {
      id: 'discover',
      title: t.aurora.groups.discover,
      items: [
        { view: 'game-cinema', label: t.aurora.nav.gameCinema, icon: 'film' },
        { view: 'deals', label: t.aurora.nav.deals, icon: 'tag' },
        { view: 'bundles', label: t.aurora.nav.bundles, icon: 'bundles' },
        { view: 'wishlist', label: t.aurora.nav.wishlist, icon: 'heart' },
      ],
    },
    {
      id: 'intelligence',
      title: t.aurora.groups.intelligence,
      items: [
        {
          view: 'duplicates',
          label: t.aurora.nav.duplicates,
          icon: 'copy',
          count: counts.duplicatesCount,
        },
        { view: 'dlc-guardian', label: t.aurora.nav.dlcGuardian, icon: 'shieldAlert' },
        { view: 'hardware-lab', label: t.aurora.nav.hardwareLab, icon: 'cpu' },
        { view: 'play-next', label: t.aurora.nav.playNext, icon: 'shuffle' },
        { view: 'collection-atlas', label: t.aurora.nav.collectionAtlas, icon: 'network' },
        { view: 'vault-doctor', label: t.aurora.nav.vaultDoctor, icon: 'stethoscope' },
      ],
    },
    {
      id: 'personal',
      title: t.aurora.groups.personal,
      items: [
        { view: 'backlog-studio', label: t.aurora.nav.backlogStudio, icon: 'listTodo' },
        { view: 'game-journal', label: t.aurora.nav.gameJournal, icon: 'bookOpen' },
        { view: 'collections', label: t.aurora.nav.collections, icon: 'folders' },
        { view: 'vault-passport', label: t.aurora.nav.vaultPassport, icon: 'users' },
      ],
    },
    {
      id: 'system',
      title: t.aurora.groups.system,
      items: [
        {
          view: 'claim-sentinel',
          label: t.aurora.nav.claimSentinel,
          icon: 'shieldCheck',
          count: counts.queueCount,
        },
        { view: 'activity', label: t.aurora.nav.activity, icon: 'statistics' },
        {
          view: 'notifications',
          label: t.aurora.nav.notifications,
          icon: 'bell',
          count: counts.unreadNotifications > 0 ? counts.unreadNotifications : undefined,
        },
        { view: 'store-doctor', label: t.aurora.nav.storeDoctor, icon: 'server' },
        { view: 'settings', label: t.aurora.nav.settings, icon: 'settings' },
      ],
    },
  ];
}
