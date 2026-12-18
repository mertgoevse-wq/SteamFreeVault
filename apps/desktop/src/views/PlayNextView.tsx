import { useMemo, useState } from 'react';
import { Icon } from '../components/Icon';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { computePlayNextRecommendations } from '../lib/auroraHarness';
import type { GameWallEntry, PlayNextMood, SessionDurationBucket } from '../types/aurora';

interface PlayNextViewProps {
  games: GameWallEntry[];
  onOpenCinema: (gameId: string) => void;
  t: TranslationCatalog;
}

const DURATIONS: readonly SessionDurationBucket[] = ['15m', '30m', '1h', '2h', 'more'];
const MOODS: ReadonlyArray<{ id: PlayNextMood; label: string }> = [
  { id: 'cozy', label: 'Cozy' },
  { id: 'story', label: 'Story' },
  { id: 'action', label: 'Action' },
  { id: 'strategy', label: 'Strategy' },
  { id: 'short_burst', label: 'Short burst' },
  { id: 'co_op', label: 'Co-op' },
];

export function PlayNextView({ games, onOpenCinema, t }: PlayNextViewProps) {
  const [duration, setDuration] = useState<SessionDurationBucket>('30m');
  const [mood, setMood] = useState<PlayNextMood>('strategy');
  const [randomSeed, setRandomSeed] = useState<number | null>(null);

  const recommendations = useMemo(
    () => computePlayNextRecommendations(games, duration, mood),
    [games, duration, mood],
  );

  const fairRandomPick = useMemo(() => {
    if (randomSeed === null || recommendations.length === 0) return null;
    return recommendations[randomSeed % recommendations.length] ?? null;
  }, [randomSeed, recommendations]);

  return (
    <div className="list-stack">
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.playNext.heading}</h1>
          <p className="page-subtitle">{t.aurora.playNext.subtitle}</p>
        </div>
        <button
          type="button"
          className="btn btn-primary"
          disabled={recommendations.length === 0}
          onClick={() => {
            setRandomSeed((prev) => (prev === null ? 1 : prev + 1));
          }}
        >
          <Icon name="shuffle" />
          <span>{t.aurora.playNext.fairRandom}</span>
        </button>
      </div>

      <section className="surface-card surface-card-compact">
        <div className="toolbar">
          <div className="toolbar-group">
            <span className="kpi-meta">{t.aurora.playNext.durationLabel}:</span>
            {DURATIONS.map((bucket) => (
              <button
                key={bucket}
                type="button"
                aria-pressed={duration === bucket}
                className={duration === bucket ? 'filter-chip filter-chip-active' : 'filter-chip'}
                onClick={() => {
                  setDuration(bucket);
                }}
              >
                {bucket}
              </button>
            ))}
          </div>
          <div className="toolbar-group">
            <span className="kpi-meta">{t.aurora.playNext.moodLabel}:</span>
            {MOODS.map((m) => (
              <button
                key={m.id}
                type="button"
                aria-pressed={mood === m.id}
                className={mood === m.id ? 'filter-chip filter-chip-active' : 'filter-chip'}
                onClick={() => {
                  setMood(m.id);
                }}
              >
                {m.label}
              </button>
            ))}
          </div>
        </div>
      </section>

      {fairRandomPick ? (
        <section className="notice-banner" role="status">
          <div className="notice-copy">
            <strong>
              {t.aurora.playNext.fairRandom}: {fairRandomPick.title}
            </strong>
            <span>{fairRandomPick.reasons.join(' | ')}</span>
          </div>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => {
              onOpenCinema(fairRandomPick.gameId);
            }}
          >
            {t.aurora.wall.openCinema}
          </button>
        </section>
      ) : null}

      <ViewStateBoundary state={recommendations.length === 0 ? 'empty' : 'ready'} t={t}>
        <div className="list-stack">
          {recommendations.map((rec, index) => (
            <article key={rec.gameId} className="surface-card surface-card-compact">
              <div className="toolbar">
                <div className="row-main">
                  <h3>
                    #{index + 1} {rec.title}
                  </h3>
                  <span className="kpi-meta">
                    {rec.store.toUpperCase()} | ~{rec.estimatedMinutes} min
                  </span>
                </div>
                <div className="toolbar-group">
                  <span className="badge badge-accent mono-num">Match {rec.score}/100</span>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      onOpenCinema(rec.gameId);
                    }}
                  >
                    {t.aurora.wall.openCinema}
                  </button>
                </div>
              </div>
              <div className="badge-row">
                <span className="kpi-meta">{t.aurora.playNext.whyRecommended}:</span>
                {rec.reasons.map((r) => (
                  <span key={r} className="badge">
                    {r}
                  </span>
                ))}
              </div>
            </article>
          ))}
        </div>
      </ViewStateBoundary>
    </div>
  );
}
