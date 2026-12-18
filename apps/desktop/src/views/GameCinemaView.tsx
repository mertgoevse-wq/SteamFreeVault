import { useEffect, useState } from 'react';
import { Icon } from '../components/Icon';
import { OwnershipBadge } from '../components/StatusBadge';
import { ViewStateBoundary } from '../components/ViewStateBoundary';
import type { TranslationCatalog } from '../i18n';
import { formatDateTime, formatMoneyCents } from '../lib/format';
import type { GameWallEntry, MediaCacheStats } from '../types/aurora';
import type { Offer } from '../types/vault';

interface GameCinemaViewProps {
  games: GameWallEntry[];
  offers: Offer[];
  selectedGameId: string | null;
  mediaCache: MediaCacheStats;
  locale: string;
  onSelectGame: (gameId: string) => void;
  onClearMediaCache: () => Promise<void>;
  onOpenStore: (url: string) => void;
  t: TranslationCatalog;
}

function formatMiB(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
}

export function GameCinemaView({
  games,
  offers,
  selectedGameId,
  mediaCache,
  locale,
  onSelectGame,
  onClearMediaCache,
  onOpenStore,
  t,
}: GameCinemaViewProps) {
  const activeGame = games.find((g) => g.id === selectedGameId) ?? games[0] ?? null;
  const [shotIndex, setShotIndex] = useState(0);
  const [trailerIndex, setTrailerIndex] = useState(0);
  const [theaterMode, setTheaterMode] = useState(false);
  const [muted, setMuted] = useState(true);
  const [captionsEnabled, setCaptionsEnabled] = useState(true);
  const [cacheNotice, setCacheNotice] = useState<string | null>(null);

  useEffect(() => {
    setShotIndex(0);
    setTrailerIndex(0);
  }, [activeGame?.id]);

  useEffect(() => {
    if (!theaterMode || !activeGame) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setTheaterMode(false);
      } else if (event.key === 'ArrowRight' && activeGame.screenshots.length > 0) {
        setShotIndex((i) => (i + 1) % activeGame.screenshots.length);
      } else if (event.key === 'ArrowLeft' && activeGame.screenshots.length > 0) {
        setShotIndex((i) => (i - 1 + activeGame.screenshots.length) % activeGame.screenshots.length);
      } else if (event.key.toLowerCase() === 'm') {
        setMuted((m) => !m);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [theaterMode, activeGame]);

  if (!activeGame) {
    return (
      <ViewStateBoundary state="empty" t={t} title={t.aurora.cinema.heading}>
        <div />
      </ViewStateBoundary>
    );
  }

  const activeShot =
    activeGame.screenshots[shotIndex] ?? activeGame.heroUrl ?? activeGame.coverUrl ?? null;
  const activeTrailer = activeGame.trailers[trailerIndex] ?? null;
  const similarGames = activeGame.similarGameIds
    .map((id) => games.find((g) => g.id === id))
    .filter((g): g is GameWallEntry => g !== undefined);
  const relatedOffers = offers.filter((o) =>
    o.title.toLowerCase().includes(activeGame.title.split(':')[0]?.toLowerCase() ?? ''),
  );
  const cacheCapRatio =
    mediaCache.capBytes > 0 ? Math.min(100, Math.round((mediaCache.usedBytes / mediaCache.capBytes) * 100)) : 0;

  const handleClearCache = async () => {
    await onClearMediaCache();
    setCacheNotice(t.aurora.cinema.cacheCleared);
  };

  return (
    <div className={theaterMode ? 'list-stack cinema-theater-active' : 'list-stack'}>
      <div className="page-header">
        <div className="page-header-copy">
          <h1>{t.aurora.cinema.heading}</h1>
          <p className="page-subtitle">{t.aurora.cinema.subtitle}</p>
        </div>
        <div className="page-actions">
          <select
            aria-label="Select game for Cinema"
            className="select"
            value={activeGame.id}
            onChange={(e) => {
              onSelectGame(e.target.value);
            }}
          >
            {games.map((g) => (
              <option key={g.id} value={g.id}>
                {g.title} ({g.store.toUpperCase()})
              </option>
            ))}
          </select>
          <button
            type="button"
            className={theaterMode ? 'btn btn-primary' : 'btn'}
            aria-pressed={theaterMode}
            onClick={() => {
              setTheaterMode((v) => !v);
            }}
          >
            <Icon name="maximize" />
            <span>{theaterMode ? t.aurora.cinema.exitTheater : t.aurora.cinema.theaterMode}</span>
          </button>
          <button
            type="button"
            className="btn"
            onClick={() => {
              onOpenStore(activeGame.storeUrl);
            }}
          >
            <Icon name="external" />
            <span>{t.discover.openStore}</span>
          </button>
        </div>
      </div>

      <section className="surface-card cinema-stage">
        <div className="toolbar">
          <div className="row-main">
            <h2>{activeGame.title}</h2>
            <p className="kpi-meta">
              {activeGame.developer} / {activeGame.publisher} | {activeGame.releaseDate} |{' '}
              {activeGame.genres.join(', ')}
            </p>
          </div>
          <div className="badge-row">
            <span className="badge">{activeGame.store.toUpperCase()}</span>
            <OwnershipBadge ownership={activeGame.ownershipStatus} t={t} />
            <span className="badge">{activeGame.edition}</span>
          </div>
        </div>

        <div className="cinema-hero-frame">
          {activeShot ? (
            <img
              src={activeShot}
              alt={`${activeGame.title} media frame`}
              width={920}
              height={430}
              className="cinema-hero-image"
            />
          ) : (
            <div className="cover-fallback">
              <Icon name="film" size={28} />
              <span>{activeGame.title}</span>
            </div>
          )}
        </div>

        {activeGame.screenshots.length > 0 ? (
          <div className="cinema-filmstrip" role="group" aria-label="Screenshot filmstrip">
            {activeGame.screenshots.map((shot, idx) => (
              <button
                key={`${activeGame.id}-shot-${idx}`}
                type="button"
                aria-pressed={shotIndex === idx}
                className={shotIndex === idx ? 'filmstrip-thumb is-active' : 'filmstrip-thumb'}
                onClick={() => {
                  setShotIndex(idx);
                }}
              >
                <img src={shot} alt={`Screenshot ${idx + 1}`} width={140} height={66} />
              </button>
            ))}
          </div>
        ) : null}

        <p className="page-subtitle">{activeGame.description}</p>
        <p className="kpi-meta">
          Languages: {activeGame.languages.join(', ')} | OS: {activeGame.osCompatibility.join(', ')}
        </p>
      </section>

      <div className="two-col-grid">
        <section className="surface-card">
          <div className="toolbar">
            <h2>{t.aurora.cinema.trailerQueue}</h2>
            <div className="toolbar-group">
              <button
                type="button"
                className="btn"
                aria-pressed={!muted}
                onClick={() => {
                  setMuted((m) => !m);
                }}
              >
                <Icon name={muted ? 'volumeOff' : 'volumeOn'} />
                <span>{muted ? t.aurora.cinema.muteToggle : t.aurora.cinema.unmuteLabel}</span>
              </button>
              <button
                type="button"
                className="btn"
                aria-pressed={captionsEnabled}
                onClick={() => {
                  setCaptionsEnabled((c) => !c);
                }}
              >
                <Icon name="captions" />
                <span>{t.aurora.cinema.captionsToggle}</span>
              </button>
            </div>
          </div>

          {activeTrailer ? (
            <div className="list-stack">
              <div className="cinema-trailer-preview">
                <img
                  src={activeTrailer.embedPosterUrl}
                  alt={activeTrailer.title}
                  width={460}
                  height={215}
                  className="cover-image"
                />
              </div>
              <div className="toolbar">
                <div className="row-main">
                  <strong>{activeTrailer.title}</strong>
                  <span className="kpi-meta mono-num">
                    {Math.floor(activeTrailer.durationSec / 60)}:
                    {String(activeTrailer.durationSec % 60).padStart(2, '0')} |{' '}
                    {activeTrailer.official ? 'Official source' : 'External source'}
                  </span>
                </div>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => {
                    onOpenStore(activeTrailer.externalUrl);
                  }}
                >
                  <Icon name="external" />
                  <span>{t.aurora.cinema.openOfficialTrailer}</span>
                </button>
              </div>
              {captionsEnabled ? (
                <p className="kpi-meta">
                  {activeTrailer.hasCaptions
                    ? `Captions: ${activeTrailer.captionSummary}`
                    : activeTrailer.captionSummary}
                </p>
              ) : null}
              {activeGame.trailers.length > 1 ? (
                <div className="toolbar-group">
                  {activeGame.trailers.map((tr, idx) => (
                    <button
                      key={tr.id}
                      type="button"
                      className={trailerIndex === idx ? 'filter-chip filter-chip-active' : 'filter-chip'}
                      onClick={() => {
                        setTrailerIndex(idx);
                      }}
                    >
                      {idx + 1}. {tr.title}
                    </button>
                  ))}
                </div>
              ) : null}
            </div>
          ) : (
            <p className="kpi-meta">No official trailers indexed for this title yet.</p>
          )}
        </section>

        <section className="surface-card">
          <h2>{t.aurora.cinema.specsTitle}</h2>
          <div className="two-col-grid">
            <div className="tier-item">
              <span className="tier-title">Minimum requirements</span>
              <span className="kpi-meta">OS: {activeGame.minSpecs.os}</span>
              <span className="kpi-meta">CPU: {activeGame.minSpecs.cpu}</span>
              <span className="kpi-meta mono-num">
                RAM: {Math.round(activeGame.minSpecs.ramMb / 1024)} GB
              </span>
              <span className="kpi-meta">GPU: {activeGame.minSpecs.gpu}</span>
              <span className="kpi-meta mono-num">Storage: {activeGame.minSpecs.storageGb} GB</span>
            </div>
            <div className="tier-item">
              <span className="tier-title">Recommended requirements</span>
              <span className="kpi-meta">OS: {activeGame.recSpecs.os}</span>
              <span className="kpi-meta">CPU: {activeGame.recSpecs.cpu}</span>
              <span className="kpi-meta mono-num">
                RAM: {Math.round(activeGame.recSpecs.ramMb / 1024)} GB
              </span>
              <span className="kpi-meta">GPU: {activeGame.recSpecs.gpu}</span>
              <span className="kpi-meta mono-num">Storage: {activeGame.recSpecs.storageGb} GB</span>
            </div>
          </div>

          <h3>{t.aurora.cinema.editionsTitle}</h3>
          <div className="list-stack">
            {activeGame.editions.map((ed) => (
              <div key={ed.id} className="list-row">
                <div className="row-main">
                  <strong>
                    {ed.tier}: {ed.name}
                  </strong>
                  <span className="kpi-meta">{ed.includedItems.join(', ')}</span>
                </div>
                <span className="mono-num">
                  {formatMoneyCents(ed.priceMinor, ed.currency, locale)}
                </span>
              </div>
            ))}
            {activeGame.dlcs.map((dlc) => (
              <div key={dlc.id} className="list-row">
                <span>{dlc.title}</span>
                <span className={dlc.freeNow ? 'badge badge-success' : 'badge'}>
                  {dlc.owned
                    ? 'Owned'
                    : dlc.freeNow
                      ? 'Free now'
                      : formatMoneyCents(dlc.priceMinor, dlc.currency, locale)}
                </span>
              </div>
            ))}
          </div>
        </section>
      </div>

      <div className="two-col-grid">
        <section className="surface-card">
          <div className="toolbar">
            <h2>{t.aurora.cinema.mediaCacheTitle}</h2>
            <button
              type="button"
              className="btn"
              onClick={() => void handleClearCache()}
            >
              <Icon name="trash" />
              <span>{t.aurora.cinema.clearCache}</span>
            </button>
          </div>
          <p className="mono-num kpi-meta">
            {formatMiB(mediaCache.usedBytes)} / {formatMiB(mediaCache.capBytes)} ({cacheCapRatio}% of 1 GiB cap) |{' '}
            {mediaCache.itemCount} cached assets
          </p>
          <p className="kpi-meta">
            Last cleared: {formatDateTime(mediaCache.lastClearedAt, locale, 'Never')}
          </p>
          {cacheNotice ? (
            <p className="kpi-meta" role="status">
              {cacheNotice}
            </p>
          ) : null}
        </section>

        <section className="surface-card">
          <h2>{t.aurora.cinema.similarGames}</h2>
          <div className="list-stack">
            {similarGames.map((sim) => (
              <div key={sim.id} className="list-row">
                <div className="row-main">
                  <strong>{sim.title}</strong>
                  <span className="kpi-meta">
                    {sim.store.toUpperCase()} | {sim.genres.join(', ')}
                  </span>
                </div>
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    onSelectGame(sim.id);
                  }}
                >
                  {t.aurora.wall.openCinema}
                </button>
              </div>
            ))}
            {relatedOffers.length > 0 ? (
              <p className="kpi-meta">
                Active store offers matching this title: {relatedOffers.map((o) => o.title).join(', ')}
              </p>
            ) : null}
          </div>
        </section>
      </div>
    </div>
  );
}
