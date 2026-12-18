import { useMemo, useRef, useState } from 'react';
import { Icon } from '../components/Icon';
import { OwnershipBadge } from '../components/StatusBadge';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatMessage } from '../i18n';
import { generateSyntheticGameWallEntries } from '../lib/auroraHarness';
import type {
  AuroraStoreId,
  GameCollection,
  GameWallEntry,
  GameWallFilterState,
  GameWallViewMode,
  HardwareCompatState,
  InstallStatus,
  OsPlatform,
  PlayStatus,
  ReversibleEdit,
  SavedFilter,
} from '../types/aurora';
import type { OwnershipStatus } from '../types/vault';

interface GameWallViewProps {
  games: GameWallEntry[];
  collections: GameCollection[];
  savedFilters: SavedFilter[];
  initialCollectionId?: string;
  onUpdateGame: (entry: GameWallEntry) => void;
  onBatchUpdateGames: (ids: string[], patch: Partial<GameWallEntry>) => void;
  onSaveFilter: (filter: SavedFilter) => void;
  onOpenCinema: (gameId: string) => void;
  onOpenStore: (url: string) => void;
  t: TranslationCatalog;
}

const DEFAULT_FILTER: GameWallFilterState = {
  search: '',
  store: 'all',
  accountId: 'all',
  genre: 'all',
  os: 'all',
  hardwareFit: 'all',
  installStatus: 'all',
  ownership: 'all',
  dlcFilter: 'all',
  edition: '',
  franchise: '',
  subscriptionOnly: false,
  drmFreeOnly: false,
  playStatus: 'all',
  favoritesOnly: false,
  collectionId: 'all',
};

type SortKey = 'title' | 'releaseYear' | 'rating' | 'addedAt' | 'store';

const VIEW_MODES: ReadonlyArray<{ id: GameWallViewMode; labelKey: keyof TranslationCatalog['aurora']['wall'] }> = [
  { id: 'cinematic', labelKey: 'modeCinematic' },
  { id: 'compact', labelKey: 'modeCompact' },
  { id: 'list', labelKey: 'modeList' },
  { id: 'cover', labelKey: 'modeCover' },
  { id: 'poster', labelKey: 'modePoster' },
  { id: 'timeline', labelKey: 'modeTimeline' },
  { id: 'collections', labelKey: 'modeCollections' },
];

const VIEWPORT_HEIGHT = 640;

function getVirtualMetrics(mode: GameWallViewMode): { columns: number; rowHeight: number } {
  switch (mode) {
    case 'list':
      return { columns: 1, rowHeight: 72 };
    case 'timeline':
      return { columns: 1, rowHeight: 112 };
    case 'compact':
      return { columns: 4, rowHeight: 196 };
    case 'cover':
      return { columns: 5, rowHeight: 184 };
    case 'poster':
      return { columns: 4, rowHeight: 280 };
    case 'collections':
      return { columns: 3, rowHeight: 248 };
    case 'cinematic':
    default:
      return { columns: 3, rowHeight: 292 };
  }
}

export function GameWallView({
  games,
  collections,
  savedFilters,
  initialCollectionId = 'all',
  onUpdateGame,
  onBatchUpdateGames,
  onSaveFilter,
  onOpenCinema,
  onOpenStore,
  t,
}: GameWallViewProps) {
  const [viewMode, setViewMode] = useState<GameWallViewMode>('cinematic');
  const [filters, setFilters] = useState<GameWallFilterState>({
    ...DEFAULT_FILTER,
    collectionId: initialCollectionId,
  });
  const [sortBy, setSortBy] = useState<SortKey>('title');
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [focusedIndex, setFocusedIndex] = useState<number>(0);
  const [contextMenuGameId, setContextMenuGameId] = useState<string | null>(null);
  const [undoStack, setUndoStack] = useState<ReversibleEdit[]>([]);
  const [filterNameDraft, setFilterNameDraft] = useState('');
  const [syntheticCount, setSyntheticCount] = useState<number>(0);
  const [scrollTop, setScrollTop] = useState(0);
  const scrollerRef = useRef<HTMLDivElement | null>(null);

  const combinedGames = useMemo(() => {
    if (syntheticCount <= 0) return games;
    return [...games, ...generateSyntheticGameWallEntries(syntheticCount)];
  }, [games, syntheticCount]);

  const distinctGenres = useMemo(() => {
    const set = new Set<string>();
    for (const g of combinedGames.slice(0, 500)) {
      for (const genre of g.genres) set.add(genre);
    }
    return [...set].sort();
  }, [combinedGames]);

  const distinctAccounts = useMemo(() => {
    const map = new Map<string, string>();
    for (const g of combinedGames.slice(0, 500)) {
      map.set(g.accountId, g.accountLabel);
    }
    return [...map.entries()];
  }, [combinedGames]);

  const filteredGames = useMemo(() => {
    const needle = filters.search.trim().toLowerCase();
    const editionNeedle = filters.edition.trim().toLowerCase();
    const franchiseNeedle = filters.franchise.trim().toLowerCase();

    const matched = combinedGames.filter((game) => {
      if (filters.store !== 'all' && game.store !== filters.store) return false;
      if (filters.accountId !== 'all' && game.accountId !== filters.accountId) return false;
      if (filters.genre !== 'all' && !game.genres.includes(filters.genre)) return false;
      if (filters.os !== 'all' && !game.osCompatibility.includes(filters.os)) return false;
      if (filters.hardwareFit !== 'all' && game.hardwareFit !== filters.hardwareFit) return false;
      if (filters.installStatus !== 'all' && game.installStatus !== filters.installStatus) return false;
      if (filters.ownership !== 'all' && game.ownershipStatus !== filters.ownership) return false;
      if (filters.dlcFilter === 'has_dlc' && !game.hasDlc) return false;
      if (filters.dlcFilter === 'no_dlc' && game.hasDlc) return false;
      if (editionNeedle && !game.edition.toLowerCase().includes(editionNeedle)) return false;
      if (franchiseNeedle && !(game.franchise ?? '').toLowerCase().includes(franchiseNeedle)) {
        return false;
      }
      if (filters.subscriptionOnly && game.licenseType !== 'subscription') return false;
      if (filters.drmFreeOnly && !game.drmFree) return false;
      if (filters.playStatus !== 'all' && game.playStatus !== filters.playStatus) return false;
      if (filters.favoritesOnly && !game.favorite) return false;
      if (filters.collectionId !== 'all' && !game.collectionIds.includes(filters.collectionId)) {
        return false;
      }
      if (needle) {
        const hay =
          `${game.title} ${game.developer} ${game.edition} ${game.franchise ?? ''} ${game.tags.join(' ')}`.toLowerCase();
        if (!hay.includes(needle)) return false;
      }
      return true;
    });

    return [...matched].sort((a, b) => {
      switch (sortBy) {
        case 'releaseYear':
          return b.releaseYear - a.releaseYear || a.title.localeCompare(b.title);
        case 'rating':
          return (b.personalRating ?? 0) - (a.personalRating ?? 0) || a.title.localeCompare(b.title);
        case 'addedAt':
          return b.addedAt.localeCompare(a.addedAt);
        case 'store':
          return a.store.localeCompare(b.store) || a.title.localeCompare(b.title);
        case 'title':
        default:
          return a.title.localeCompare(b.title);
      }
    });
  }, [combinedGames, filters, sortBy]);

  // True DOM windowing: calculate exact visible row slice so 50,000 items mount < 120 DOM nodes.
  const metrics = getVirtualMetrics(viewMode);
  const totalRows = Math.ceil(filteredGames.length / metrics.columns);
  const totalHeight = Math.max(metrics.rowHeight, totalRows * metrics.rowHeight);
  const overscanRows = 2;
  const startRow = Math.max(0, Math.floor(scrollTop / metrics.rowHeight) - overscanRows);
  const visibleRowCount = Math.ceil(VIEWPORT_HEIGHT / metrics.rowHeight) + overscanRows * 2;
  const endRow = Math.min(totalRows, startRow + visibleRowCount);
  const startIndex = startRow * metrics.columns;
  const endIndex = Math.min(filteredGames.length, endRow * metrics.columns);
  const visibleSlice = filteredGames.slice(startIndex, endIndex);
  const offsetY = startRow * metrics.rowHeight;

  const toggleSelect = (id: string) => {
    setSelectedIds((current) =>
      current.includes(id) ? current.filter((x) => x !== id) : [...current, id],
    );
  };

  const applySingleEdit = (game: GameWallEntry, patch: Partial<GameWallEntry>, label: string) => {
    const before: Partial<GameWallEntry> = {
      favorite: game.favorite,
      playStatus: game.playStatus,
      collectionIds: [...game.collectionIds],
    };
    const next: GameWallEntry = { ...game, ...patch };
    setUndoStack((stack) => [
      {
        id: `undo-${Date.now()}`,
        label,
        entryId: game.id,
        before,
        after: patch,
        createdAt: new Date().toISOString(),
      },
      ...stack.slice(0, 19),
    ]);
    onUpdateGame(next);
  };

  const handleUndo = () => {
    const latest = undoStack[0];
    if (!latest) return;
    const target = games.find((g) => g.id === latest.entryId);
    if (target) {
      onUpdateGame({ ...target, ...latest.before });
    }
    setUndoStack((stack) => stack.slice(1));
  };

  const handleSaveCurrentFilter = () => {
    const name = filterNameDraft.trim();
    if (!name) return;
    onSaveFilter({
      id: `sf-${Date.now()}`,
      name,
      filter: { ...filters },
      createdAt: new Date().toISOString(),
    });
    setFilterNameDraft('');
  };

  const handleWallKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (filteredGames.length === 0) return;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      setFocusedIndex((idx) => Math.min(filteredGames.length - 1, idx + 1));
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      setFocusedIndex((idx) => Math.max(0, idx - 1));
    } else if (event.key === 'Enter') {
      const target = filteredGames[focusedIndex];
      if (target) {
        onOpenCinema(target.id);
      }
    }
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.wall.heading}</h1>
          <p className="page-subtitle">{t.aurora.wall.subtitle}</p>
        </div>
        <div className="page-actions">
          {undoStack.length > 0 ? (
            <button type="button" className="btn" onClick={handleUndo}>
              <Icon name="undo" />
              <span>{t.aurora.wall.undoAction}</span>
            </button>
          ) : null}
          <label className="toolbar-group">
            <span className="kpi-meta">{t.aurora.wall.loadSynthetic}</span>
            <select
              aria-label={t.aurora.wall.loadSynthetic}
              className="select"
              value={syntheticCount}
              onChange={(e) => {
                setSyntheticCount(Number(e.target.value));
                setScrollTop(0);
              }}
            >
              <option value={0}>Vault ({games.length})</option>
              <option value={100}>+100</option>
              <option value={1000}>+1,000</option>
              <option value={5000}>+5,000</option>
              <option value={10000}>+10,000</option>
              <option value={50000}>+50,000</option>
            </select>
          </label>
        </div>
      </div>

      <div className="filter-bar" role="tablist" aria-label="Game Wall view modes">
        {VIEW_MODES.map((mode) => (
          <button
            key={mode.id}
            type="button"
            role="tab"
            aria-selected={viewMode === mode.id}
            className={viewMode === mode.id ? 'filter-chip filter-chip-active' : 'filter-chip'}
            onClick={() => {
              setViewMode(mode.id);
              setScrollTop(0);
            }}
          >
            {t.aurora.wall[mode.labelKey]}
          </button>
        ))}
      </div>

      <section className="surface-card surface-card-compact">
        <div className="toolbar">
          <div className="toolbar-group">
            <input
              type="search"
              className="input search-input"
              placeholder={t.aurora.wall.searchPlaceholder}
              aria-label={t.aurora.wall.searchPlaceholder}
              value={filters.search}
              onChange={(e) => {
                setFilters((f) => ({ ...f, search: e.target.value }));
              }}
            />
            <select
              aria-label="Store filter"
              className="select"
              value={filters.store}
              onChange={(e) => {
                setFilters((f) => ({ ...f, store: e.target.value as AuroraStoreId | 'all' }));
              }}
            >
              <option value="all">All stores</option>
              <option value="steam">Steam</option>
              <option value="epic">Epic</option>
              <option value="gog">GOG</option>
              <option value="itch_io">itch.io</option>
              <option value="indiegala">IndieGala</option>
              <option value="xbox">Subscription / Xbox</option>
            </select>
            <select
              aria-label="Account filter"
              className="select"
              value={filters.accountId}
              onChange={(e) => {
                setFilters((f) => ({ ...f, accountId: e.target.value }));
              }}
            >
              <option value="all">All accounts</option>
              {distinctAccounts.map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
            <select
              aria-label="Genre filter"
              className="select"
              value={filters.genre}
              onChange={(e) => {
                setFilters((f) => ({ ...f, genre: e.target.value }));
              }}
            >
              <option value="all">All genres</option>
              {distinctGenres.map((genre) => (
                <option key={genre} value={genre}>
                  {genre}
                </option>
              ))}
            </select>
            <select
              aria-label="OS filter"
              className="select"
              value={filters.os}
              onChange={(e) => {
                setFilters((f) => ({ ...f, os: e.target.value as OsPlatform | 'all' }));
              }}
            >
              <option value="all">All OS</option>
              <option value="windows">Windows</option>
              <option value="linux">Linux</option>
              <option value="macos">macOS</option>
              <option value="steam_deck">Steam Deck</option>
            </select>
            <select
              aria-label="Hardware fit filter"
              className="select"
              value={filters.hardwareFit}
              onChange={(e) => {
                setFilters((f) => ({
                  ...f,
                  hardwareFit: e.target.value as HardwareCompatState | 'all',
                }));
              }}
            >
              <option value="all">All hardware fit</option>
              <option value="recommended">Recommended</option>
              <option value="low_spec_tuned">Low-spec tuned</option>
              <option value="minimum">Minimum</option>
              <option value="below_minimum">Below minimum</option>
              <option value="unknown">Unknown</option>
            </select>
            <select
              aria-label="Play status filter"
              className="select"
              value={filters.playStatus}
              onChange={(e) => {
                setFilters((f) => ({ ...f, playStatus: e.target.value as PlayStatus | 'all' }));
              }}
            >
              <option value="all">All play states</option>
              <option value="unplayed">{t.aurora.backlog.statusUnplayed}</option>
              <option value="playing">{t.aurora.backlog.statusPlaying}</option>
              <option value="on_hold">{t.aurora.backlog.statusOnHold}</option>
              <option value="completed">{t.aurora.backlog.statusCompleted}</option>
              <option value="100_percent">{t.aurora.backlog.status100}</option>
              <option value="dropped">{t.aurora.backlog.statusDropped}</option>
              <option value="replay">{t.aurora.backlog.statusReplay}</option>
            </select>
          </div>

          <div className="toolbar-group">
            <select
              aria-label="Install status filter"
              className="select"
              value={filters.installStatus}
              onChange={(e) => {
                setFilters((f) => ({
                  ...f,
                  installStatus: e.target.value as InstallStatus | 'all',
                }));
              }}
            >
              <option value="all">All install states</option>
              <option value="installed">Installed</option>
              <option value="not_installed">Not installed</option>
              <option value="external">External launcher</option>
            </select>
            <select
              aria-label="Ownership filter"
              className="select"
              value={filters.ownership}
              onChange={(e) => {
                setFilters((f) => ({
                  ...f,
                  ownership: e.target.value as OwnershipStatus | 'all',
                }));
              }}
            >
              <option value="all">All ownership</option>
              <option value="OWNED">Owned</option>
              <option value="NOT_OWNED">Not owned</option>
              <option value="UNKNOWN">Unknown</option>
            </select>
            <select
              aria-label="DLC filter"
              className="select"
              value={filters.dlcFilter}
              onChange={(e) => {
                setFilters((f) => ({
                  ...f,
                  dlcFilter: e.target.value as 'all' | 'has_dlc' | 'no_dlc',
                }));
              }}
            >
              <option value="all">DLC: All</option>
              <option value="has_dlc">Has DLC</option>
              <option value="no_dlc">No DLC</option>
            </select>
            <select
              aria-label="Sort games"
              className="select"
              value={sortBy}
              onChange={(e) => {
                setSortBy(e.target.value as SortKey);
              }}
            >
              <option value="title">Sort: Title A-Z</option>
              <option value="releaseYear">Sort: Release year</option>
              <option value="rating">Sort: Personal rating</option>
              <option value="addedAt">Sort: Recently added</option>
              <option value="store">Sort: Store</option>
            </select>
          </div>
        </div>

        <div className="toolbar">
          <div className="toolbar-group">
            <button
              type="button"
              className={filters.drmFreeOnly ? 'filter-chip filter-chip-active' : 'filter-chip'}
              onClick={() => {
                setFilters((f) => ({ ...f, drmFreeOnly: !f.drmFreeOnly }));
              }}
            >
              DRM-free
            </button>
            <button
              type="button"
              className={
                filters.subscriptionOnly ? 'filter-chip filter-chip-active' : 'filter-chip'
              }
              onClick={() => {
                setFilters((f) => ({ ...f, subscriptionOnly: !f.subscriptionOnly }));
              }}
            >
              Subscription
            </button>
            <button
              type="button"
              className={filters.favoritesOnly ? 'filter-chip filter-chip-active' : 'filter-chip'}
              onClick={() => {
                setFilters((f) => ({ ...f, favoritesOnly: !f.favoritesOnly }));
              }}
            >
              Favorites
            </button>
            {collections.map((col) => (
              <button
                key={col.id}
                type="button"
                className={
                  filters.collectionId === col.id ? 'filter-chip filter-chip-active' : 'filter-chip'
                }
                onClick={() => {
                  setFilters((f) => ({
                    ...f,
                    collectionId: f.collectionId === col.id ? 'all' : col.id,
                  }));
                }}
              >
                {col.name}
              </button>
            ))}
            {savedFilters.map((sf) => (
              <button
                key={sf.id}
                type="button"
                className="filter-chip"
                onClick={() => {
                  setFilters({ ...DEFAULT_FILTER, ...sf.filter });
                }}
              >
                {sf.name}
              </button>
            ))}
          </div>

          <div className="toolbar-group">
            <input
              type="text"
              className="input"
              placeholder="Filter preset name"
              aria-label="Filter preset name"
              value={filterNameDraft}
              onChange={(e) => {
                setFilterNameDraft(e.target.value);
              }}
            />
            <button
              type="button"
              className="btn"
              disabled={filterNameDraft.trim().length === 0}
              onClick={handleSaveCurrentFilter}
            >
              {t.aurora.wall.saveFilter}
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() => {
                setFilters(DEFAULT_FILTER);
              }}
            >
              {t.discover.clearFilters}
            </button>
          </div>
        </div>
      </section>

      <div className="toolbar">
        <span className="kpi-meta mono-num" data-testid="wall-virtual-metrics">
          {formatMessage(t.aurora.wall.renderedCount, {
            rendered: visibleSlice.length,
            total: filteredGames.length,
          })}
        </span>
        <div className="toolbar-group">
          {selectedIds.length > 0 ? (
            <>
              <span className="badge badge-accent mono-num">
                {formatMessage(t.aurora.wall.selectedCount, { count: selectedIds.length })}
              </span>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onBatchUpdateGames(selectedIds, { favorite: true });
                }}
              >
                {t.aurora.wall.batchFavorite}
              </button>
              <button
                type="button"
                className="btn"
                onClick={() => {
                  onBatchUpdateGames(selectedIds, { playStatus: 'completed' });
                }}
              >
                {t.aurora.wall.batchStatus}: {t.aurora.backlog.statusCompleted}
              </button>
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => {
                  setSelectedIds([]);
                }}
              >
                {t.aurora.wall.clearSelection}
              </button>
            </>
          ) : (
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() => {
                setSelectedIds(visibleSlice.map((g) => g.id));
              }}
            >
              {t.aurora.wall.selectAllVisible}
            </button>
          )}
        </div>
      </div>

      <ViewStateBoundary
        state={filteredGames.length === 0 ? 'empty' : 'ready'}
        t={t}
        title={t.aurora.states.emptyTitle}
        message={t.aurora.states.emptyBody}
        primaryActionLabel={t.discover.clearFilters}
        onPrimaryAction={() => {
          setFilters(DEFAULT_FILTER);
        }}
      >
        <div
          ref={scrollerRef}
          className="virtual-wall-viewport"
          style={{ height: `${VIEWPORT_HEIGHT}px` }}
          tabIndex={0}
          aria-label="Virtualized game wall"
          onKeyDown={handleWallKeyDown}
          onScroll={(e) => {
            setScrollTop(e.currentTarget.scrollTop);
          }}
        >
          <div className="virtual-wall-spacer" style={{ height: `${totalHeight}px` }}>
            <div
              className={`virtual-wall-window wall-mode-${viewMode}`}
              style={{
                transform: `translateY(${offsetY}px)`,
                gridTemplateColumns:
                  metrics.columns === 1 ? '1fr' : `repeat(${metrics.columns}, minmax(0, 1fr))`,
              }}
            >
              {visibleSlice.map((game, idx) => {
                const absoluteIndex = startIndex + idx;
                const isSelected = selectedIds.includes(game.id);
                const isFocused = absoluteIndex === focusedIndex;
                return (
                  <article
                    key={game.id}
                    data-testid="game-wall-item"
                    className={[
                      'wall-item',
                      `wall-item-${viewMode}`,
                      isSelected ? 'is-selected' : '',
                      isFocused ? 'is-focused' : '',
                    ]
                      .filter(Boolean)
                      .join(' ')}
                    onContextMenu={(event) => {
                      event.preventDefault();
                      setContextMenuGameId((curr) => (curr === game.id ? null : game.id));
                    }}
                  >
                    {viewMode !== 'list' ? (
                      <div className="wall-cover-wrap">
                        {game.coverUrl ? (
                          <img
                            src={game.coverUrl}
                            alt={game.title}
                            width={460}
                            height={215}
                            loading="lazy"
                            className="cover-image"
                          />
                        ) : (
                          <div className="cover-fallback">
                            <Icon name="package" size={20} />
                            <span className="mono-num">{game.store.toUpperCase()}</span>
                          </div>
                        )}
                      </div>
                    ) : null}

                    <div className="wall-item-body">
                      <div className="toolbar">
                        <label className="toolbar-group">
                          <input
                            type="checkbox"
                            aria-label={`Select ${game.title}`}
                            checked={isSelected}
                            onChange={() => {
                              toggleSelect(game.id);
                            }}
                          />
                          <strong className="offer-title" title={game.title}>
                            {game.title}
                          </strong>
                        </label>
                        <div className="toolbar-group">
                          <span className="badge">{game.store.toUpperCase()}</span>
                          {game.favorite ? (
                            <span className="badge badge-warning" aria-label="Favorite">
                              <Icon name="star" size={12} />
                            </span>
                          ) : null}
                        </div>
                      </div>

                      <div className="badge-row">
                        <span className="badge">{game.licenseType.replace('_', ' ')}</span>
                        <OwnershipBadge ownership={game.ownershipStatus} t={t} />
                        <span className="badge">{game.edition}</span>
                        <span className="badge">{game.playStatus.replace('_', ' ')}</span>
                        {viewMode === 'timeline' ? (
                          <span className="badge badge-accent mono-num">{game.releaseYear}</span>
                        ) : null}
                        {game.drmFree ? <span className="badge badge-success">DRM-Free</span> : null}
                      </div>

                      {viewMode !== 'cover' ? (
                        <p className="kpi-meta">
                          {game.accountLabel} | {game.genres.join(', ')} |{' '}
                          {game.osCompatibility.join(', ')} |{' '}
                          {game.personalRating !== null ? `Rating ${game.personalRating}/5` : 'Unrated'} |{' '}
                          {game.metadataSource}
                        </p>
                      ) : null}

                      <div className="offer-actions">
                        <button
                          type="button"
                          className="btn btn-primary"
                          onClick={() => {
                            onOpenCinema(game.id);
                          }}
                        >
                          <Icon name="film" size={14} />
                          <span>{t.aurora.wall.openCinema}</span>
                        </button>
                        <button
                          type="button"
                          className="btn"
                          onClick={() => {
                            applySingleEdit(
                              game,
                              { favorite: !game.favorite },
                              `Toggle favorite for ${game.title}`,
                            );
                          }}
                        >
                          <Icon name="star" size={14} />
                          <span>{game.favorite ? 'Unfavorite' : 'Favorite'}</span>
                        </button>
                        <button
                          type="button"
                          className="btn btn-ghost"
                          onClick={() => {
                            setContextMenuGameId((curr) => (curr === game.id ? null : game.id));
                          }}
                        >
                          Actions
                        </button>
                      </div>

                      {contextMenuGameId === game.id ? (
                        <div className="context-menu-bar" role="menu">
                          <button
                            type="button"
                            role="menuitem"
                            className="btn btn-ghost"
                            onClick={() => {
                              applySingleEdit(
                                game,
                                { playStatus: 'playing' },
                                `Mark ${game.title} as playing`,
                              );
                              setContextMenuGameId(null);
                            }}
                          >
                            Mark Playing
                          </button>
                          <button
                            type="button"
                            role="menuitem"
                            className="btn btn-ghost"
                            onClick={() => {
                              applySingleEdit(
                                game,
                                { playStatus: 'completed' },
                                `Mark ${game.title} as completed`,
                              );
                              setContextMenuGameId(null);
                            }}
                          >
                            Mark Completed
                          </button>
                          <button
                            type="button"
                            role="menuitem"
                            className="btn btn-ghost"
                            onClick={() => {
                              onOpenStore(game.storeUrl);
                              setContextMenuGameId(null);
                            }}
                          >
                            Open Store Page
                          </button>
                        </div>
                      ) : null}
                    </div>
                  </article>
                );
              })}
            </div>
          </div>
        </div>
      </ViewStateBoundary>
    </div>
  );
}
