import { useEffect, useRef } from 'react';
import logoMark from '../assets/logo-mark.png';
import type { TranslationCatalog } from '../i18n';
import type { AppView } from '../types/vault';
import { Icon, type IconName } from './Icon';

interface NavEntry {
  view: AppView;
  label: string;
  icon: IconName;
  count?: number;
}

interface NavGroup {
  title: string;
  items: NavEntry[];
}

interface SidebarProps {
  activeView: AppView;
  onSelectView: (view: AppView) => void;
  collapsed: boolean;
  onToggleCollapse: () => void;
  mobileOpen: boolean;
  onCloseMobile: () => void;
  onOpenWizard: () => void;
  queueCount: number;
  freeToKeepCount: number;
  t: TranslationCatalog;
}

export function Sidebar({
  activeView,
  onSelectView,
  collapsed,
  onToggleCollapse,
  mobileOpen,
  onCloseMobile,
  onOpenWizard,
  queueCount,
  freeToKeepCount,
  t,
}: SidebarProps) {
  const closeButtonRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (!mobileOpen) return;
    closeButtonRef.current?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onCloseMobile();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => { window.removeEventListener('keydown', onKeyDown); };
  }, [mobileOpen, onCloseMobile]);

  const groups: NavGroup[] = [
    {
      title: t.nav.groupVault,
      items: [{ view: 'overview', label: t.nav.overview, icon: 'overview' }],
    },
    {
      title: t.nav.groupDiscovery,
      items: [
        { view: 'discover', label: t.nav.discover, icon: 'discover' },
        {
          view: 'free-to-keep',
          label: t.nav.freeToKeep,
          icon: 'freeToKeep',
          count: freeToKeepCount,
        },
        { view: 'dlcs', label: t.nav.dlcs, icon: 'dlcs' },
        { view: 'free-to-play', label: t.nav.freeToPlay, icon: 'freeToPlay' },
      ],
    },
    {
      title: t.nav.groupClaims,
      items: [
        { view: 'claim-queue', label: t.nav.claimQueue, icon: 'queue', count: queueCount },
        { view: 'library', label: t.nav.library, icon: 'library' },
        { view: 'history', label: t.nav.history, icon: 'history' },
        { view: 'statistics', label: t.nav.statistics, icon: 'statistics' },
      ],
    },
    {
      title: t.nav.groupSystem,
      items: [
        { view: 'providers', label: t.nav.providers, icon: 'providers' },
        { view: 'settings', label: t.nav.settings, icon: 'settings' },
      ],
    },
  ];

  const classes = [
    'sidebar',
    collapsed ? 'sidebar-collapsed' : '',
    mobileOpen ? 'sidebar-mobile-open' : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <>
      {mobileOpen ? (
        <button
          type="button"
          className="sidebar-backdrop"
          aria-label={t.nav.closeMenu}
          onClick={onCloseMobile}
        />
      ) : null}
      <aside className={classes} aria-label={t.app.name}>
        <div className="sidebar-brand">
          <button
            type="button"
            className="sidebar-brand-link"
            onClick={() => {
              onSelectView('overview');
              onCloseMobile();
            }}
            title={t.app.name}
          >
            <img
              src={logoMark}
              alt={t.app.name}
              width={28}
              height={28}
              className="sidebar-logo"
            />
            {!collapsed ? (
              <span className="sidebar-title-wrap">
                <span className="sidebar-title">{t.app.name}</span>
                <span className="sidebar-subtitle">{t.app.tagline}</span>
              </span>
            ) : null}
          </button>

          {mobileOpen ? (
            <button
              ref={closeButtonRef}
              type="button"
              className="btn btn-icon btn-ghost"
              aria-label={t.nav.closeMenu}
              onClick={onCloseMobile}
            >
              <Icon name="close" />
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-icon btn-ghost"
              aria-expanded={!collapsed}
              aria-label={collapsed ? t.nav.expandSidebar : t.nav.collapseSidebar}
              onClick={onToggleCollapse}
              title={collapsed ? t.nav.expandSidebar : t.nav.collapseSidebar}
            >
              <Icon name={collapsed ? 'chevronRight' : 'chevronLeft'} />
            </button>
          )}
        </div>

        <nav className="sidebar-nav" aria-label={t.nav.primaryNavigation}>
          {groups.map((group) => (
            <div key={group.title} className="nav-group">
              {!collapsed ? <div className="nav-group-title">{group.title}</div> : null}
              {group.items.map((item) => {
                const isActive = item.view === activeView;
                return (
                  <button
                    key={item.view}
                    type="button"
                    aria-current={isActive ? 'page' : undefined}
                    aria-label={item.label}
                    title={collapsed ? item.label : undefined}
                    className={isActive ? 'nav-item nav-item-active' : 'nav-item'}
                    onClick={() => {
                      onSelectView(item.view);
                      onCloseMobile();
                    }}
                  >
                    <Icon name={item.icon} />
                    {!collapsed ? (
                      <>
                        <span className="nav-item-label">{item.label}</span>
                        {item.count !== undefined ? (
                          <span className="nav-count">{item.count}</span>
                        ) : null}
                      </>
                    ) : null}
                  </button>
                );
              })}
            </div>
          ))}
        </nav>

        <div className="sidebar-footer">
          <button
            type="button"
            className="nav-item"
            aria-label={t.nav.runOnboarding}
            title={collapsed ? t.nav.runOnboarding : undefined}
            onClick={() => {
              onOpenWizard();
              onCloseMobile();
            }}
          >
            <Icon name="help" />
            {!collapsed ? <span className="nav-item-label">{t.nav.runOnboarding}</span> : null}
          </button>
        </div>
      </aside>
    </>
  );
}
