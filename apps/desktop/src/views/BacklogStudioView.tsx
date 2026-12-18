import { useState } from 'react';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import type { GameWallEntry, PlayStatus } from '../types/aurora';

interface BacklogStudioViewProps {
  games: GameWallEntry[];
  onUpdateGame: (entry: GameWallEntry) => void;
  t: TranslationCatalog;
}

const ALL_PLAY_STATUSES: readonly PlayStatus[] = [
  'unplayed',
  'playing',
  'on_hold',
  'completed',
  '100_percent',
  'dropped',
  'replay',
];

export function BacklogStudioView({ games, onUpdateGame, t }: BacklogStudioViewProps) {
  const [statusFilter, setStatusFilter] = useState<PlayStatus | 'all'>('all');
  const [editingNotesId, setEditingNotesId] = useState<string | null>(null);
  const [noteDraft, setNoteDraft] = useState('');
  const [tagDraft, setTagDraft] = useState('');

  const statusLabel = (status: PlayStatus): string => {
    switch (status) {
      case 'unplayed':
        return t.aurora.backlog.statusUnplayed;
      case 'playing':
        return t.aurora.backlog.statusPlaying;
      case 'on_hold':
        return t.aurora.backlog.statusOnHold;
      case 'completed':
        return t.aurora.backlog.statusCompleted;
      case '100_percent':
        return t.aurora.backlog.status100;
      case 'dropped':
        return t.aurora.backlog.statusDropped;
      case 'replay':
        return t.aurora.backlog.statusReplay;
    }
  };

  const visible = games.filter((g) => statusFilter === 'all' || g.playStatus === statusFilter);

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.backlog.heading}</h1>
          <p className="page-subtitle">{t.aurora.backlog.subtitle}</p>
        </div>
      </div>

      <div className="filter-bar">
        <button
          type="button"
          className={statusFilter === 'all' ? 'filter-chip filter-chip-active' : 'filter-chip'}
          onClick={() => {
            setStatusFilter('all');
          }}
        >
          All ({games.length})
        </button>
        {ALL_PLAY_STATUSES.map((status) => {
          const count = games.filter((g) => g.playStatus === status).length;
          return (
            <button
              key={status}
              type="button"
              className={statusFilter === status ? 'filter-chip filter-chip-active' : 'filter-chip'}
              onClick={() => {
                setStatusFilter(status);
              }}
            >
              {statusLabel(status)} ({count})
            </button>
          );
        })}
      </div>

      <ViewStateBoundary state={visible.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {visible.map((game) => (
            <article key={game.id} className="surface-card surface-card-compact">
              <div className="toolbar">
                <div className="row-main">
                  <h3>{game.title}</h3>
                  <span className="kpi-meta">
                    {game.store.toUpperCase()} | Est. session ~{game.estimatedMinutes} min | Tags:{' '}
                    {game.tags.join(', ') || 'none'}
                  </span>
                </div>
                <div className="toolbar-group">
                  <select
                    aria-label={`Play status for ${game.title}`}
                    className="select"
                    value={game.playStatus}
                    onChange={(e) => {
                      onUpdateGame({ ...game, playStatus: e.target.value as PlayStatus });
                    }}
                  >
                    {ALL_PLAY_STATUSES.map((st) => (
                      <option key={st} value={st}>
                        {statusLabel(st)}
                      </option>
                    ))}
                  </select>
                  <select
                    aria-label={`Priority for ${game.title}`}
                    className="select mono-num"
                    value={game.priority}
                    onChange={(e) => {
                      onUpdateGame({ ...game, priority: Number(e.target.value) });
                    }}
                  >
                    {[1, 2, 3, 4, 5].map((p) => (
                      <option key={p} value={p}>
                        Priority P{p}
                      </option>
                    ))}
                  </select>
                  <select
                    aria-label={`Personal rating for ${game.title}`}
                    className="select mono-num"
                    value={game.personalRating ?? 0}
                    onChange={(e) => {
                      const v = Number(e.target.value);
                      onUpdateGame({ ...game, personalRating: v === 0 ? null : v });
                    }}
                  >
                    <option value={0}>Unrated</option>
                    {[1, 2, 3, 4, 5].map((r) => (
                      <option key={r} value={r}>
                        {r} / 5
                      </option>
                    ))}
                  </select>
                </div>
              </div>

              {editingNotesId === game.id ? (
                <div className="list-stack">
                  <textarea
                    className="input"
                    rows={2}
                    aria-label={`Notes for ${game.title}`}
                    value={noteDraft}
                    onChange={(e) => {
                      setNoteDraft(e.target.value);
                    }}
                  />
                  <div className="toolbar-group">
                    <input
                      type="text"
                      className="input"
                      placeholder="Comma-separated tags"
                      aria-label={`Tags for ${game.title}`}
                      value={tagDraft}
                      onChange={(e) => {
                        setTagDraft(e.target.value);
                      }}
                    />
                    <button
                      type="button"
                      className="btn btn-primary"
                      onClick={() => {
                        onUpdateGame({
                          ...game,
                          notes: noteDraft,
                          tags: tagDraft
                            .split(',')
                            .map((s) => s.trim())
                            .filter(Boolean),
                        });
                        setEditingNotesId(null);
                      }}
                    >
                      {t.app.save}
                    </button>
                    <button
                      type="button"
                      className="btn"
                      onClick={() => {
                        setEditingNotesId(null);
                      }}
                    >
                      {t.app.cancel}
                    </button>
                  </div>
                </div>
              ) : (
                <div className="toolbar">
                  <span className="kpi-meta">{game.notes || 'No personal notes recorded yet.'}</span>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    onClick={() => {
                      setEditingNotesId(game.id);
                      setNoteDraft(game.notes);
                      setTagDraft(game.tags.join(', '));
                    }}
                  >
                    Edit notes & tags
                  </button>
                </div>
              )}
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
