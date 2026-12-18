import { useMemo, useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import type { GameWallEntry, JournalEntry } from '../types/aurora';

interface GameJournalViewProps {
  entries: JournalEntry[];
  games: GameWallEntry[];
  onSaveEntry: (entry: JournalEntry) => Promise<void>;
  t: TranslationCatalog;
}

export function GameJournalView({ entries, games, onSaveEntry, t }: GameJournalViewProps) {
  const [gameId, setGameId] = useState(games[0]?.id ?? '');
  const [title, setTitle] = useState('');
  const [notesMd, setNotesMd] = useState('');
  const [rating, setRating] = useState<number>(4);
  const [startedOn, setStartedOn] = useState('2026-12-01');
  const [completedOn, setCompletedOn] = useState('');
  const [highlightsText, setHighlightsText] = useState('');
  const [goalsText, setGoalsText] = useState('');
  const [exportStatus, setExportStatus] = useState<string | null>(null);

  const yearInGaming = useMemo(() => {
    const completed = entries.filter((e) => e.completedOn !== null && e.completedOn.length > 0);
    const rated = entries.filter((e) => e.rating !== null);
    const avgRating =
      rated.length > 0
        ? (rated.reduce((sum, e) => sum + (e.rating ?? 0), 0) / rated.length).toFixed(1)
        : 'N/A';
    return {
      totalEntries: entries.length,
      completedCount: completed.length,
      avgRating,
      totalHighlights: entries.reduce((sum, e) => sum + e.highlights.length, 0),
    };
  }, [entries]);

  const handleAdd = async () => {
    const trimmed = title.trim();
    if (!trimmed) return;
    const game = games.find((g) => g.id === gameId);
    const next: JournalEntry = {
      id: `jr-${Date.now()}`,
      gameId: game?.id ?? 'custom',
      gameTitle: game?.title ?? 'Vault Entry',
      entryType: completedOn ? 'review' : 'note',
      title: trimmed,
      notesMd: notesMd.trim(),
      startedOn: startedOn || null,
      completedOn: completedOn || null,
      rating,
      highlights: highlightsText
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean),
      goals: goalsText
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean),
      tags: ['2026'],
      createdAt: new Date().toISOString(),
    };
    await onSaveEntry(next);
    setTitle('');
    setNotesMd('');
    setHighlightsText('');
    setGoalsText('');
  };

  const handleExport = (format: 'json' | 'md' | 'csv') => {
    let payload = '';
    if (format === 'json') {
      payload = JSON.stringify(entries, null, 2);
    } else if (format === 'md') {
      payload = entries
        .map(
          (e) =>
            `## ${e.gameTitle}: ${e.title}\n- Started: ${e.startedOn ?? 'N/A'}\n- Completed: ${e.completedOn ?? 'In progress'}\n- Rating: ${e.rating ?? 'Unrated'}\n\n${e.notesMd}\n`,
        )
        .join('\n');
    } else {
      const header = 'id,gameTitle,title,startedOn,completedOn,rating';
      const rows = entries.map(
        (e) =>
          `"${e.id}","${e.gameTitle.replace(/"/g, '""')}","${e.title.replace(/"/g, '""')}","${e.startedOn ?? ''}","${e.completedOn ?? ''}",${e.rating ?? ''}`,
      );
      payload = [header, ...rows].join('\n');
    }
    setExportStatus(
      `Prepared ${format.toUpperCase()} journal export (${entries.length} entries, ${payload.length} bytes).`,
    );
  };

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.journal.heading}</h1>
          <p className="page-subtitle">{t.aurora.journal.subtitle}</p>
        </div>
        <div className="page-actions">
          <button
            type="button"
            className="btn"
            onClick={() => {
              handleExport('json');
            }}
          >
            <Icon name="json" />
            <span>{t.aurora.journal.exportJson}</span>
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => {
              handleExport('md');
            }}
          >
            <Icon name="bookOpen" />
            <span>{t.aurora.journal.exportMarkdown}</span>
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => {
              handleExport('csv');
            }}
          >
            <Icon name="csv" />
            <span>{t.aurora.journal.exportCsv}</span>
          </button>
        </div>
      </div>

      {exportStatus ? (
        <p className="kpi-meta" role="status">
          {exportStatus}
        </p>
      ) : null}

      <section className="surface-card">
        <h2>{t.aurora.journal.yearInGaming}</h2>
        <div className="kpi-grid">
          <div className="kpi-card">
            <span className="kpi-label">Logged entries</span>
            <span className="kpi-value">{yearInGaming.totalEntries}</span>
          </div>
          <div className="kpi-card">
            <span className="kpi-label">Completed titles</span>
            <span className="kpi-value">{yearInGaming.completedCount}</span>
          </div>
          <div className="kpi-card">
            <span className="kpi-label">Average rating</span>
            <span className="kpi-value">{yearInGaming.avgRating}</span>
          </div>
          <div className="kpi-card">
            <span className="kpi-label">Recorded highlights</span>
            <span className="kpi-value">{yearInGaming.totalHighlights}</span>
          </div>
        </div>
      </section>

      <section className="surface-card">
        <h2>{t.aurora.journal.addEntry}</h2>
        <div className="two-col-grid">
          <div className="list-stack">
            <select
              aria-label="Journal game"
              className="select"
              value={gameId}
              onChange={(e) => {
                setGameId(e.target.value);
              }}
            >
              {games.map((g) => (
                <option key={g.id} value={g.id}>
                  {g.title}
                </option>
              ))}
            </select>
            <input
              type="text"
              className="input"
              placeholder="Milestone or review headline"
              aria-label="Journal entry title"
              value={title}
              onChange={(e) => {
                setTitle(e.target.value);
              }}
            />
            <textarea
              className="input"
              rows={3}
              placeholder="Session memories, impressions, or notes"
              aria-label="Journal notes"
              value={notesMd}
              onChange={(e) => {
                setNotesMd(e.target.value);
              }}
            />
          </div>
          <div className="list-stack">
            <div className="toolbar-group">
              <label className="row-main">
                <span className="kpi-meta">Start date</span>
                <input
                  type="date"
                  className="input"
                  value={startedOn}
                  onChange={(e) => {
                    setStartedOn(e.target.value);
                  }}
                />
              </label>
              <label className="row-main">
                <span className="kpi-meta">Finish date</span>
                <input
                  type="date"
                  className="input"
                  value={completedOn}
                  onChange={(e) => {
                    setCompletedOn(e.target.value);
                  }}
                />
              </label>
              <label className="row-main">
                <span className="kpi-meta">Rating</span>
                <select
                  className="select mono-num"
                  value={rating}
                  onChange={(e) => {
                    setRating(Number(e.target.value));
                  }}
                >
                  {[1, 2, 3, 4, 5].map((r) => (
                    <option key={r} value={r}>
                      {r} / 5
                    </option>
                  ))}
                </select>
              </label>
            </div>
            <input
              type="text"
              className="input"
              placeholder="Highlights (comma-separated)"
              aria-label="Highlights"
              value={highlightsText}
              onChange={(e) => {
                setHighlightsText(e.target.value);
              }}
            />
            <input
              type="text"
              className="input"
              placeholder="Goals (comma-separated)"
              aria-label="Goals"
              value={goalsText}
              onChange={(e) => {
                setGoalsText(e.target.value);
              }}
            />
            <button
              type="button"
              className="btn btn-primary"
              disabled={title.trim().length === 0}
              onClick={() => void handleAdd()}
            >
              {t.app.save}
            </button>
          </div>
        </div>
      </section>

      <ViewStateBoundary state={entries.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {entries.map((entry) => (
            <article key={entry.id} className="surface-card surface-card-compact">
              <div className="toolbar">
                <div className="row-main">
                  <h3>
                    {entry.gameTitle}: {entry.title}
                  </h3>
                  <span className="kpi-meta mono-num">
                    Started {entry.startedOn ?? 'N/A'} | Completed {entry.completedOn ?? 'In progress'} |{' '}
                    Rating {entry.rating !== null ? `${entry.rating}/5` : 'Unrated'}
                  </span>
                </div>
                <span className="badge">{entry.entryType}</span>
              </div>
              <p className="page-subtitle">{entry.notesMd}</p>
              {entry.highlights.length > 0 ? (
                <div className="badge-row">
                  <span className="kpi-meta">Highlights:</span>
                  {entry.highlights.map((h) => (
                    <span key={h} className="badge badge-success">
                      {h}
                    </span>
                  ))}
                </div>
              ) : null}
              {entry.goals.length > 0 ? (
                <div className="badge-row">
                  <span className="kpi-meta">Goals:</span>
                  {entry.goals.map((g) => (
                    <span key={g} className="badge">
                      {g}
                    </span>
                  ))}
                </div>
              ) : null}
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
