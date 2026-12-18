import { useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import type { GameCollection, GameWallEntry } from '../types/aurora';

interface CollectionsViewProps {
  collections: GameCollection[];
  games: GameWallEntry[];
  onCreateCollection: (col: GameCollection) => void;
  onOpenCollectionInWall: (collectionId: string) => void;
  t: TranslationCatalog;
}

export function CollectionsView({
  collections,
  games,
  onCreateCollection,
  onOpenCollectionInWall,
  t,
}: CollectionsViewProps) {
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [isSmart, setIsSmart] = useState(false);

  const handleCreate = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    onCreateCollection({
      id: `col-${Date.now()}`,
      name: trimmed,
      description: description.trim() || 'Custom Aurora collection',
      isSmartFilter: isSmart,
      gameIds: [],
      createdAt: new Date().toISOString(),
    });
    setName('');
    setDescription('');
    setIsSmart(false);
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.collections.heading}</h1>
          <p className="page-subtitle">{t.aurora.collections.subtitle}</p>
        </div>
      </div>

      <section className="surface-card surface-card-compact">
        <h2>{t.aurora.collections.createCollection}</h2>
        <div className="toolbar-group">
          <input
            type="text"
            className="input"
            placeholder="Collection name"
            aria-label="Collection name"
            value={name}
            onChange={(e) => {
              setName(e.target.value);
            }}
          />
          <input
            type="text"
            className="input"
            placeholder="Short description"
            aria-label="Collection description"
            value={description}
            onChange={(e) => {
              setDescription(e.target.value);
            }}
          />
          <label className="checkbox-label">
            <input
              type="checkbox"
              checked={isSmart}
              onChange={(e) => {
                setIsSmart(e.target.checked);
              }}
            />
            <span>Smart filter</span>
          </label>
          <button
            type="button"
            className="btn btn-primary"
            disabled={name.trim().length === 0}
            onClick={handleCreate}
          >
            {t.aurora.collections.createCollection}
          </button>
        </div>
      </section>

      <ViewStateBoundary state={collections.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="two-col-grid">
          {collections.map((col) => {
            const members = games.filter((g) => g.collectionIds.includes(col.id) || col.gameIds.includes(g.id));
            return (
              <article key={col.id} className="surface-card">
                <div className="toolbar">
                  <div className="row-main">
                    <h2>{col.name}</h2>
                    <span className="kpi-meta">{col.description}</span>
                  </div>
                  <span className="badge mono-num">
                    {col.isSmartFilter ? 'Smart' : 'Manual'} | {members.length} titles
                  </span>
                </div>
                <div className="badge-row">
                  {members.slice(0, 5).map((m) => (
                    <span key={m.id} className="badge">
                      {m.title}
                    </span>
                  ))}
                </div>
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    onOpenCollectionInWall(col.id);
                  }}
                >
                  <Icon name="library" />
                  <span>{t.aurora.collections.openInWall}</span>
                </button>
              </article>
            );
          })}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
