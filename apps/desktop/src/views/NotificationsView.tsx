import { useState } from 'react';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatDateTime } from '../lib/format';
import type { NotificationItem } from '../types/aurora';
import type { AppSettings } from '../types/vault';

interface NotificationsViewProps {
  items: NotificationItem[];
  settings: AppSettings;
  locale: string;
  onUpdateNotification: (
    id: number,
    patch: Partial<Pick<NotificationItem, 'isRead' | 'isArchived' | 'muted' | 'priority'>>,
  ) => Promise<void>;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  t: TranslationCatalog;
}

export function NotificationsView({
  items,
  settings,
  locale,
  onUpdateNotification,
  onUpdateSettings,
  t,
}: NotificationsViewProps) {
  const [showArchived, setShowArchived] = useState(false);

  const visible = items.filter((item) => (showArchived ? true : !item.isArchived));

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.notifications.heading}</h1>
          <p className="page-subtitle">{t.aurora.notifications.subtitle}</p>
        </div>
        <label className="checkbox-label">
          <input
            type="checkbox"
            checked={showArchived}
            onChange={(e) => {
              setShowArchived(e.target.checked);
            }}
          />
          <span>{t.aurora.notifications.showArchived}</span>
        </label>
      </div>

      <section className="surface-card surface-card-compact">
        <div className="toolbar">
          <label className="checkbox-label">
            <input
              type="checkbox"
              checked={settings.quiet_hours_enabled}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, quiet_hours_enabled: e.target.checked })
              }
            />
            <span>{t.settings.quietHoursEnabled}</span>
          </label>
          <div className="toolbar-group">
            <label htmlFor="notif-quiet-start">{t.settings.quietHoursStart}</label>
            <input
              id="notif-quiet-start"
              type="time"
              className="input"
              value={settings.quiet_hours_start}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, quiet_hours_start: e.target.value })
              }
            />
            <label htmlFor="notif-quiet-end">{t.settings.quietHoursEnd}</label>
            <input
              id="notif-quiet-end"
              type="time"
              className="input"
              value={settings.quiet_hours_end}
              onChange={(e) =>
                void onUpdateSettings({ ...settings, quiet_hours_end: e.target.value })
              }
            />
          </div>
        </div>
      </section>

      <ViewStateBoundary state={visible.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {visible.map((item) => (
            <article key={item.id} className="surface-card surface-card-compact">
              <div className="toolbar">
                <div className="row-main">
                  <h3>{item.title}</h3>
                  <span className="kpi-meta">
                    {item.category} | {formatDateTime(item.createdAt, locale, '')}
                  </span>
                </div>
                <div className="toolbar-group">
                  <select
                    aria-label={`Priority for ${item.title}`}
                    className="select"
                    value={item.priority}
                    onChange={(e) =>
                      void onUpdateNotification(item.id, {
                        priority: e.target.value as NotificationItem['priority'],
                      })
                    }
                  >
                    <option value="high">High</option>
                    <option value="normal">Normal</option>
                    <option value="low">Low</option>
                  </select>
                  {!item.isRead ? (
                    <button
                      type="button"
                      className="btn"
                      onClick={() => void onUpdateNotification(item.id, { isRead: true })}
                    >
                      {t.aurora.notifications.markRead}
                    </button>
                  ) : null}
                  <button
                    type="button"
                    className="btn btn-ghost"
                    onClick={() => void onUpdateNotification(item.id, { muted: !item.muted })}
                  >
                    {item.muted ? t.aurora.notifications.unmute : t.aurora.notifications.mute}
                  </button>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    onClick={() =>
                      void onUpdateNotification(item.id, { isArchived: !item.isArchived })
                    }
                  >
                    {item.isArchived ? 'Unarchive' : t.aurora.notifications.archive}
                  </button>
                </div>
              </div>
              <p className="page-subtitle">{item.body}</p>
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
