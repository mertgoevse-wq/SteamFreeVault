import { useEffect, useId, useMemo, useRef, useState } from 'react';
import type { TranslationCatalog } from '../i18n';
import { activateFocusTrap } from '../lib/keyboard';
import type { AppView } from '../types/vault';
import { Icon, type IconName } from './Icon';

interface CommandPaletteProps {
  onSelectView: (view: AppView) => void;
  onClose: () => void;
  t: TranslationCatalog;
}

interface PaletteEntry {
  view: AppView;
  label: string;
  icon: IconName;
}

export function CommandPalette({ onSelectView, onClose, t }: CommandPaletteProps) {
  const panelRef = useRef<HTMLDivElement | null>(null);
  const listRef = useRef<HTMLUListElement | null>(null);
  const [query, setQuery] = useState('');
  const [activeIndex, setActiveIndex] = useState(0);
  const titleId = useId();

  const entries = useMemo<PaletteEntry[]>(
    () => [
      { view: 'overview', label: t.nav.overview, icon: 'overview' },
      { view: 'discover', label: t.nav.discover, icon: 'discover' },
      { view: 'free-to-keep', label: t.nav.freeToKeep, icon: 'freeToKeep' },
      { view: 'dlcs', label: t.nav.dlcs, icon: 'dlcs' },
      { view: 'free-to-play', label: t.nav.freeToPlay, icon: 'freeToPlay' },
      { view: 'claim-queue', label: t.nav.claimQueue, icon: 'queue' },
      { view: 'library', label: t.nav.library, icon: 'library' },
      { view: 'history', label: t.nav.history, icon: 'history' },
      { view: 'statistics', label: t.nav.statistics, icon: 'statistics' },
      { view: 'providers', label: t.nav.providers, icon: 'providers' },
      { view: 'settings', label: t.nav.settings, icon: 'settings' },
    ],
    [t],
  );

  const filtered = useMemo<PaletteEntry[]>(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return entries;
    return entries.filter((entry) => entry.label.toLowerCase().includes(needle));
  }, [entries, query]);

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
        onClick={(event) => { event.stopPropagation(); }}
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
            onChange={(event) => { setQuery(event.target.value); }}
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
                key={entry.view}
                id={`${titleId}-option-${String(index)}`}
                role="option"
                aria-selected={index === activeIndex}
                className="command-item"
                onMouseEnter={() => { setActiveIndex(index); }}
                onClick={() => { commit(entry); }}
              >
                <Icon name={entry.icon} size={16} />
                <span>{entry.label}</span>
                {index === activeIndex ? <kbd className="kbd">Enter</kbd> : null}
              </li>
            ))}
          </ul>
        )}

        <p className="command-palette-hint">{t.palette.hint}</p>
      </div>
    </div>
  );
}
