import { useMemo, useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import type { GameWallEntry } from '../types/aurora';

interface CollectionAtlasViewProps {
  games: GameWallEntry[];
  onOpenCinema: (gameId: string) => void;
  t: TranslationCatalog;
}

export function CollectionAtlasView({ games, onOpenCinema, t }: CollectionAtlasViewProps) {
  const [search, setSearch] = useState('');
  const [zoom, setZoom] = useState(1);
  const [simplified, setSimplified] = useState(games.length > 500);
  const [selectedNodeId, setSelectedNodeId] = useState<string>(games[0]?.id ?? '');

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return games;
    return games.filter(
      (g) =>
        g.title.toLowerCase().includes(q) ||
        g.genres.some((genre) => genre.toLowerCase().includes(q)) ||
        (g.franchise ?? '').toLowerCase().includes(q),
    );
  }, [games, search]);

  const genreDist = useMemo(() => {
    const map = new Map<string, number>();
    for (const g of filtered) {
      for (const genre of g.genres) {
        map.set(genre, (map.get(genre) ?? 0) + 1);
      }
    }
    return [...map.entries()].sort((a, b) => b[1] - a[1]);
  }, [filtered]);

  const franchiseClusters = useMemo(() => {
    const map = new Map<string, GameWallEntry[]>();
    for (const g of filtered) {
      const key = g.franchise ?? 'Standalone';
      const list = map.get(key) ?? [];
      list.push(g);
      map.set(key, list);
    }
    return [...map.entries()].sort((a, b) => b[1].length - a[1].length);
  }, [filtered]);

  const platformSplit = useMemo(() => {
    const map = new Map<string, number>();
    for (const g of filtered) {
      map.set(g.store, (map.get(g.store) ?? 0) + 1);
    }
    return [...map.entries()].sort((a, b) => b[1] - a[1]);
  }, [filtered]);

  const releaseTimeline = useMemo(() => {
    const map = new Map<number, number>();
    for (const g of filtered) {
      map.set(g.releaseYear, (map.get(g.releaseYear) ?? 0) + 1);
    }
    return [...map.entries()].sort((a, b) => a[0] - b[0]);
  }, [filtered]);

  const inspectedGame = filtered.find((g) => g.id === selectedNodeId) ?? filtered[0] ?? null;

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.atlas.heading}</h1>
          <p className="page-subtitle">{t.aurora.atlas.subtitle}</p>
        </div>
        <div className="page-actions">
          <input
            type="search"
            className="input"
            placeholder="Filter nodes by title, genre, franchise"
            aria-label="Filter Atlas nodes"
            value={search}
            onChange={(e) => {
              setSearch(e.target.value);
            }}
          />
          <button
            type="button"
            className="btn"
            onClick={() => {
              setZoom((z) => Math.max(0.75, Number((z - 0.15).toFixed(2))));
            }}
          >
            {t.aurora.atlas.zoomOut}
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => {
              setZoom((z) => Math.min(1.5, Number((z + 0.15).toFixed(2))));
            }}
          >
            {t.aurora.atlas.zoomIn}
          </button>
          <label className="checkbox-label">
            <input
              type="checkbox"
              checked={simplified}
              onChange={(e) => {
                setSimplified(e.target.checked);
              }}
            />
            <span>{t.aurora.atlas.simplifiedMode}</span>
          </label>
        </div>
      </div>

      <ViewStateBoundary state={filtered.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="two-col-grid">
          <section className="surface-card">
            <div className="toolbar">
              <h2>GameDNA Graph ({Math.round(zoom * 100)}%)</h2>
              <span className="badge mono-num">{filtered.length} nodes</span>
            </div>
            {simplified ? (
              <div className="list-stack">
                {filtered.slice(0, 24).map((g) => (
                  <button
                    key={g.id}
                    type="button"
                    className={inspectedGame?.id === g.id ? 'list-row is-selected' : 'list-row'}
                    onClick={() => {
                      setSelectedNodeId(g.id);
                    }}
                  >
                    <strong>{g.title}</strong>
                    <span className="kpi-meta">
                      {g.franchise ?? 'Standalone'} | {g.genres.join(', ')}
                    </span>
                  </button>
                ))}
              </div>
            ) : (
              <div className="chart-wrap">
                <svg
                  className="chart-svg"
                  viewBox={`0 0 ${Math.round(520 / zoom)} ${Math.round(240 / zoom)}`}
                  role="img"
                  aria-label="GameDNA relationship graph"
                >
                  {filtered.slice(0, 12).map((game, idx, arr) => {
                    const angle = (idx / Math.max(1, arr.length)) * Math.PI * 2;
                    const cx = 240 + Math.round(Math.cos(angle) * 145);
                    const cy = 120 + Math.round(Math.sin(angle) * 78);
                    const isSelected = inspectedGame?.id === game.id;
                    return (
                      <g
                        key={game.id}
                        style={{ cursor: 'pointer' }}
                        onClick={() => {
                          setSelectedNodeId(game.id);
                        }}
                      >
                        <line
                          x1={240}
                          y1={120}
                          x2={cx}
                          y2={cy}
                          stroke="var(--border-control)"
                          strokeWidth={1}
                        />
                        <circle
                          cx={cx}
                          cy={cy}
                          r={isSelected ? 12 : 8}
                          className={isSelected ? 'chart-bar-dlcs' : 'chart-bar-games'}
                        />
                        <text x={cx} y={cy + 20} textAnchor="middle" className="chart-axis-text">
                          {game.title.slice(0, 14)}
                        </text>
                      </g>
                    );
                  })}
                  <circle cx={240} cy={120} r={14} fill="var(--bg-elevated)" stroke="var(--accent)" />
                </svg>
              </div>
            )}
          </section>

          <section className="surface-card">
            <h2>{t.aurora.atlas.inspectorTitle}</h2>
            {inspectedGame ? (
              <div className="list-stack">
                <div className="toolbar">
                  <strong>{inspectedGame.title}</strong>
                  <span className="badge">{inspectedGame.store.toUpperCase()}</span>
                </div>
                <p className="kpi-meta">
                  Franchise: {inspectedGame.franchise ?? 'Standalone'} | Developer:{' '}
                  {inspectedGame.developer} | Released: {inspectedGame.releaseYear}
                </p>
                <div className="badge-row">
                  {inspectedGame.genres.map((g) => (
                    <span key={g} className="badge badge-accent">
                      {g}
                    </span>
                  ))}
                  {inspectedGame.osCompatibility.map((os) => (
                    <span key={os} className="badge">
                      {os}
                    </span>
                  ))}
                </div>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => {
                    onOpenCinema(inspectedGame.id);
                  }}
                >
                  <Icon name="film" />
                  <span>{t.aurora.wall.openCinema}</span>
                </button>
              </div>
            ) : null}
          </section>
        </div>

        <div className="two-col-grid">
          <section className="surface-card">
            <h2>Genre distribution</h2>
            <div className="list-stack">
              {genreDist.map(([genre, count]) => (
                <div key={genre} className="list-row">
                  <span>{genre}</span>
                  <span className="badge mono-num">{count}</span>
                </div>
              ))}
            </div>
          </section>

          <section className="surface-card">
            <h2>Franchise clusters and platform split</h2>
            <div className="list-stack">
              {franchiseClusters.map(([fr, list]) => (
                <div key={fr} className="list-row">
                  <strong>{fr}</strong>
                  <span className="kpi-meta mono-num">
                    {list.length} ({list.map((x) => x.title).slice(0, 2).join(', ')})
                  </span>
                </div>
              ))}
            </div>
            <h3>Store split</h3>
            <div className="badge-row">
              {platformSplit.map(([store, count]) => (
                <span key={store} className="badge mono-num">
                  {store.toUpperCase()}: {count}
                </span>
              ))}
            </div>
            <h3>Release timeline</h3>
            <div className="badge-row">
              {releaseTimeline.map(([year, count]) => (
                <span key={year} className="badge mono-num">
                  {year}: {count}
                </span>
              ))}
            </div>
          </section>
        </div>
      </ViewStateBoundary>
    </div>
  );
}
