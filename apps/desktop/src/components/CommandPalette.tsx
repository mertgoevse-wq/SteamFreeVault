import { useEffect, useId, useMemo, useRef, useState } from 'react';
import type { TranslationCatalog } from '../i18n';
import { activateFocusTrap } from '../lib/keyboard';
import type { AuroraView, GameWallEntry } from '../types/aurora';
import type { AppView } from '../types/vault';
import { Icon, type IconName } from './Icon';
import { buildAuroraNavGroups } from '../lib/navigation';

interface CommandPaletteProps {
  onSelectView: (view: AppView) => void;
  onSelectGameForCinema?: (gameId: string) => void;
  games?: readonly GameWallEntry[];
  onClose: () => void;
  t: TranslationCatalog;
}

interface PaletteEntry {
  id: string;
  view: AuroraView;
  label: string;
  hint?: string;
  icon: IconName;
  gameId?: string;
}

function buildConciergeMatches(query: string, t: TranslationCatalog): PaletteEntry[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const hits: PaletteEntry[] = [];

  if (q.includes('free') || q.includes('gratis') || q.includes('giveaway') || q.includes('radar')) {
    hits.push({
      id: 'concierge-free',
      view: 'vault-radar',
      label: t.aurora.concierge.freeGamesResult,
      hint: t.aurora.concierge.sectionTitle,
      icon: 'radar',
    });
  }
  if (q.includes('laptop') || q.includes('5530') || q.includes('iris') || q.includes('spec') || q.includes('hardware')) {
    hits.push({
      id: 'concierge-laptop',
      view: 'hardware-lab',
      label: t.aurora.concierge.laptopGamesResult,
      hint: t.aurora.concierge.sectionTitle,
      icon: 'cpu',
    });
  }
  if (q.includes('dup') || q.includes('overlap')) {
    hits.push({
      id: 'concierge-dup',
      view: 'duplicates',
      label: t.aurora.concierge.duplicatesResult,
      hint: t.aurora.concierge.sectionTitle,
      icon: 'copy',
    });
  }
  if (q.includes('expir') || q.includes('deadline') || q.includes('soon')) {
    hits.push({
      id: 'concierge-expiring',
      view: 'vault-radar',
      label: t.aurora.concierge.expiringResult,
      hint: t.aurora.concierge.sectionTitle,
      icon: 'clock',
    });
  }
  if (q.includes('30m') || q.includes('play') || q.includes('short') || q.includes('tonight')) {
    hits.push({
      id: 'concierge-playnext',
      view: 'play-next',
      label: t.aurora.concierge.playShortResult,
      hint: t.aurora.concierge.sectionTitle,
      icon: 'shuffle',
    });
  }
  if (q.includes('dlc') || q.includes('orphan') || q.includes('base game')) {
    hits.push({
      id: 'concierge-dlc',
      view: 'dlc-guardian',
      label: t.aurora.concierge.orphanDlcResult,
      hint: t.aurora.concierge.sectionTitle,
      icon: 'shieldAlert',
    });
  }
  return hits;
}

export function CommandPalette({
  onSelectView,
  onSelectGameForCinema,
  games = [],
  onClose,
  t,
}: CommandPaletteProps) {
  const panelRef = useRef<HTMLDivElement | null>(null);
  const listRef = useRef<HTMLUListElement | null>(null);
  const [query, setQuery] = useState('');
  const [activeIndex, setActiveIndex] = useState(0);
  const titleId = useId();

  const viewEntries = useMemo<PaletteEntry[]>(() => {
    const groups = buildAuroraNavGroups(t, {
      freeToKeepCount: 0,
      queueCount: 0,
      unreadNotifications: 0,
      duplicatesCount: 0,
    });
    const flat: PaletteEntry[] = [];
    for (const group of groups) {
      for (const item of group.items) {
        flat.push({
          id: `view-${item.view}`,
          view: item.view,
          label: item.label,
          hint: group.title,
          icon: item.icon,
        });
      }
    }
    return flat;
  }, [t]);

  const filtered = useMemo<PaletteEntry[]>(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return viewEntries;

    const directViews = viewEntries.filter(
      (entry) =>
        entry.label.toLowerCase().includes(needle) ||
        entry.view.toLowerCase().includes(needle) ||
        (entry.hint?.toLowerCase().includes(needle) ?? false),
    );
    const concierge = buildConciergeMatches(needle, t);
    const gameMatches: PaletteEntry[] = games
      .filter((game) => game.title.toLowerCase().includes(needle))
      .slice(0, 5)
      .map((game) => ({
        id: `game-${game.id}`,
        view: 'game-cinema',
        label: `${game.title} (${game.store.toUpperCase()})`,
        hint: t.aurora.nav.gameCinema,
        icon: 'film',
        gameId: game.id,
      }));

    return [...concierge, ...directViews, ...gameMatches];
  }, [viewEntries, query, games, t]);

  useEffect(() => {
    if (!panelRef.current) return;
    return activateFocusTrap(panelRef.current, { onEscape: onClose });
  }, [onClose]);

  useEffect(() => {
    setActiveIndex(0);
  }, [query]);

  useEffect(() => {
    const list = listRef.current;
    const active = list?.querySelector<HTMLElement>('[aria-selected="true"]');
    if (active && typeof active.scrollIntoView === 'function') {
      active.scrollIntoView({ block: 'nearest' });
    }
  }, [activeIndex]);

  const commit = (entry: PaletteEntry | undefined) => {
    if (!entry) return;
    if (entry.gameId && onSelectGameForCinema) {
      onSelectGameForCinema(entry.gameId);
    }
    onSelectView(entry.view);
    onClose();
  };

  const move = (delta: number) => {
    if (filtered.length === 0) return;
    setActiveIndex((current) => (current + delta + filtered.length) % filtered.length);
  };

  const handleKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      move(1);
      return;
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault();
      move(-1);
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      commit(filtered[activeIndex]);
    }
  };

  return (
    <div className="modal-overlay command-overlay" onClick={onClose}>
      <div
        className="modal-panel command-palette"
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onClick={(event) => {
          event.stopPropagation();
        }}
      >
        <div className="command-palette-search">
          <Icon name="search" size={16} className="command-palette-icon" />
          <input
            type="text"
            className="command-palette-input"
            placeholder={t.palette.placeholder}
            aria-label={t.palette.placeholder}
            aria-controls={`${titleId}-list`}
            autoFocus
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
            }}
            onKeyDown={handleKeyDown}
          />
          <kbd className="kbd">Esc</kbd>
        </div>

        <h2 id={titleId} className="sr-only">
          {t.palette.title}
        </h2>

        {filtered.length === 0 ? (
          <p className="command-palette-empty">{t.palette.empty}</p>
        ) : (
          <ul
            className="command-palette-list"
            role="listbox"
            id={`${titleId}-list`}
            aria-label={t.palette.title}
            ref={listRef}
          >
            {filtered.map((entry, index) => (
              <li
                key={entry.id}
                id={`${titleId}-option-${String(index)}`}
                role="option"
                aria-selected={index === activeIndex}
                className="command-item"
                onMouseEnter={() => {
                  setActiveIndex(index);
                }}
                onClick={() => {
                  commit(entry);
                }}
              >
                <Icon name={entry.icon} size={16} />
                <span>{entry.label}</span>
                {entry.hint ? <span className="kpi-meta">{entry.hint}</span> : null}
                {index === activeIndex ? <kbd className="kbd">Enter</kbd> : null}
              </li>
            ))}
          </ul>
        )}

        <p className="command-palette-hint">
          {t.palette.hint} | {t.aurora.concierge.hint}
        </p>
      </div>
    </div>
  );
}
