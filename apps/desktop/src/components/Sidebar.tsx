import { useEffect, useMemo, useRef, useState } from 'react';
import logoMark from '../assets/logo-mark.png';
import type { TranslationCatalog } from '../i18n';
import { buildAuroraNavGroups, type AuroraNavEntry } from '../lib/navigation';
import type { AuroraView } from '../types/aurora';
import type { AppView } from '../types/vault';
import { Icon } from './Icon';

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
  unreadNotifications?: number;
  duplicatesCount?: number;
  favoriteViews: AuroraView[];
  recentViews: AuroraView[];
  onToggleFavoriteView: (view: AuroraView) => void;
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
  unreadNotifications = 0,
  duplicatesCount = 0,
  favoriteViews,
  recentViews,
  onToggleFavoriteView,
  t,
}: SidebarProps) {
  const closeButtonRef = useRef<HTMLButtonElement | null>(null);
  const [collapsedGroups, setCollapsedGroups] = useState<Record<string, boolean>>({});

  useEffect(() => {
    if (!mobileOpen) return;
    closeButtonRef.current?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onCloseMobile();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [mobileOpen, onCloseMobile]);

  const groups = useMemo(
    () =>
      buildAuroraNavGroups(t, {
        freeToKeepCount,
        queueCount,
        unreadNotifications,
        duplicatesCount,
      }),
    [t, freeToKeepCount, queueCount, unreadNotifications, duplicatesCount],
  );

  const entryByView = useMemo(() => {
    const map = new Map<AuroraView, AuroraNavEntry>();
    for (const group of groups) {
      for (const item of group.items) {
        map.set(item.view, item);
      }
    }
    return map;
  }, [groups]);

  const toggleGroup = (id: string) => {
    setCollapsedGroups((current) => ({ ...current, [id]: !current[id] }));
  };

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
                <span className="sidebar-title">{t.aurora.brandName}</span>
                <span className="sidebar-subtitle">{t.aurora.brandSubtitle}</span>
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
          {!collapsed && favoriteViews.length > 0 ? (
            <div className="nav-group">
              <div className="nav-group-title">{t.aurora.nav.favorites}</div>
              <div className="nav-chip-row">
                {favoriteViews.map((view) => {
                  const meta = entryByView.get(view);
                  if (!meta) return null;
                  return (
                    <button
                      key={`fav-${view}`}
                      type="button"
                      aria-label={`${t.aurora.nav.favorites}: ${meta.label}`}
                      className={activeView === view ? 'nav-pill nav-pill-active' : 'nav-pill'}
                      onClick={() => {
                        onSelectView(view);
                        onCloseMobile();
                      }}
                    >
                      <Icon name={meta.icon} size={14} />
                      <span>{meta.label}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          ) : null}

          {groups.map((group) => {
            const isGroupCollapsed = Boolean(collapsedGroups[group.id]);
            return (
              <div key={group.id} className="nav-group">
                {!collapsed ? (
                  <button
                    type="button"
                    className="nav-group-toggle"
                    aria-expanded={!isGroupCollapsed}
                    onClick={() => {
                      toggleGroup(group.id);
                    }}
                  >
                    <span>{group.title}</span>
                    <Icon name={isGroupCollapsed ? 'chevronRight' : 'chevronDown'} size={14} />
                  </button>
                ) : null}
                {!isGroupCollapsed || collapsed
                  ? group.items.map((item) => {
                      const isActive = item.view === activeView;
                      const isPinned = favoriteViews.includes(item.view);
                      return (
                        <div key={item.view} className="nav-item-row">
                          <button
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
                          {!collapsed ? (
                            <button
                              type="button"
                              className={isPinned ? 'nav-pin-btn is-pinned' : 'nav-pin-btn'}
                              aria-label={`${isPinned ? t.aurora.nav.unpinView : t.aurora.nav.pinView}: ${item.label}`}
                              title={isPinned ? t.aurora.nav.unpinView : t.aurora.nav.pinView}
                              onClick={() => {
                                onToggleFavoriteView(item.view);
                              }}
                            >
                              <Icon name="pin" size={12} />
                            </button>
                          ) : null}
                        </div>
                      );
                    })
                  : null}
              </div>
            );
          })}

          {!collapsed && recentViews.length > 1 ? (
            <div className="nav-group">
              <div className="nav-group-title">{t.aurora.nav.recent}</div>
              <div className="nav-chip-row">
                {recentViews.slice(0, 4).map((view) => {
                  const meta = entryByView.get(view);
                  if (!meta) return null;
                  return (
                    <button
                      key={`rec-${view}`}
                      type="button"
                      aria-label={`${t.aurora.nav.recent}: ${meta.label}`}
                      className="nav-pill"
                      onClick={() => {
                        onSelectView(view);
                        onCloseMobile();
                      }}
                    >
                      <span>{meta.label}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          ) : null}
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
