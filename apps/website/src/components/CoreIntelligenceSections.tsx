import { useState } from 'react';
import {
  Clock,
  CopyCheck,
  Database,
  LayoutGrid,
  List,
  PackageCheck,
  Radar,
} from 'lucide-react';
import { GAME_WALL_PREVIEW } from '../content/showcase';
import type { SiteCopy } from '../i18n/translations';

type WallMode = 'grid' | 'list' | 'timeline';

interface CoreIntelligenceSectionsProps {
  copy: SiteCopy;
}

export function CoreIntelligenceSections({ copy }: CoreIntelligenceSectionsProps) {
  const [wallMode, setWallMode] = useState<WallMode>('grid');

  return (
    <>
      {/* Section 2: Your Entire Gaming Universe */}
      <section
        id="universe"
        className="section"
        aria-labelledby="universe-heading"
        data-section-index="2"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <Database size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.universe.kicker}</span>
            </span>
            <h2 id="universe-heading" className="section-title">
              {copy.universe.title}
            </h2>
            <p className="section-lead">{copy.universe.lead}</p>
          </div>

          <div className="grid-3">
            {copy.universe.stores.map((item) => (
              <article key={item.store} className="card">
                <div className="card__head">
                  <h3 className="card__title">{item.store}</h3>
                  <span
                    className={`badge ${
                      item.posture === 'AUTO_CLAIM_UNSUPPORTED' ? 'badge--warning' : 'badge--accent'
                    } tabular`}
                  >
                    {item.posture}
                  </span>
                </div>
                <p className="card__meta">{item.capability}</p>
                <p className="card__body">{item.detail}</p>
              </article>
            ))}
          </div>
        </div>
      </section>

      {/* Section 3: Interactive Game Wall Preview */}
      <section
        id="game-wall"
        className="section"
        aria-labelledby="wall-heading"
        data-section-index="3"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <LayoutGrid size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.wall.kicker}</span>
            </span>
            <h2 id="wall-heading" className="section-title">
              {copy.wall.title}
            </h2>
            <p className="section-lead">{copy.wall.lead}</p>
          </div>

          <div className="wall-toolbar">
            <span className="card__meta">{copy.wall.sampleNotice}</span>
            <div className="segmented" role="group" aria-label={copy.wall.kicker}>
              <button
                type="button"
                className="segmented__btn"
                aria-pressed={wallMode === 'grid'}
                onClick={() => {
                  setWallMode('grid');
                }}
              >
                <LayoutGrid size={16} strokeWidth={1.5} aria-hidden="true" />
                <span>{copy.wall.modes.grid}</span>
              </button>
              <button
                type="button"
                className="segmented__btn"
                aria-pressed={wallMode === 'list'}
                onClick={() => {
                  setWallMode('list');
                }}
              >
                <List size={16} strokeWidth={1.5} aria-hidden="true" />
                <span>{copy.wall.modes.list}</span>
              </button>
              <button
                type="button"
                className="segmented__btn"
                aria-pressed={wallMode === 'timeline'}
                onClick={() => {
                  setWallMode('timeline');
                }}
              >
                <Clock size={16} strokeWidth={1.5} aria-hidden="true" />
                <span>{copy.wall.modes.timeline}</span>
              </button>
            </div>
          </div>

          {wallMode === 'grid' && (
            <div className="grid-3" data-testid="game-wall-grid">
              {GAME_WALL_PREVIEW.map((game) => (
                <article key={game.id} className="card">
                  <div className="game-cover-art">
                    <div className="card__head">
                      <span className="badge badge--accent">{game.store}</span>
                      <span className="card__meta tabular">{game.sizeLabel}</span>
                    </div>
                    <span className="card__meta tabular">{game.appId}</span>
                  </div>
                  <div className="card__head">
                    <h3 className="card__title">{game.title}</h3>
                    <span
                      className={`badge ${
                        game.status === 'VerifiedFree' ? 'badge--verified' : 'badge--accent'
                      }`}
                    >
                      {game.status}
                    </span>
                  </div>
                  <span className="card__meta tabular">{game.recordedDate}</span>
                </article>
              ))}
            </div>
          )}

          {wallMode === 'list' && (
            <div className="table-wrap" data-testid="game-wall-list">
              <table className="game-list-table">
                <thead>
                  <tr>
                    <th scope="col">{copy.wall.columns.title}</th>
                    <th scope="col">{copy.wall.columns.store}</th>
                    <th scope="col">{copy.wall.columns.status}</th>
                    <th scope="col">{copy.wall.columns.acquired}</th>
                  </tr>
                </thead>
                <tbody>
                  {GAME_WALL_PREVIEW.map((game) => (
                    <tr key={game.id}>
                      <td>{game.title}</td>
                      <td>{game.store}</td>
                      <td>
                        <span
                          className={`badge ${
                            game.status === 'VerifiedFree' ? 'badge--verified' : 'badge--accent'
                          }`}
                        >
                          {game.status}
                        </span>
                      </td>
                      <td className="tabular">{game.recordedDate}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}

          {wallMode === 'timeline' && (
            <div className="timeline-list" data-testid="game-wall-timeline">
              {GAME_WALL_PREVIEW.map((game) => (
                <article key={game.id} className="timeline-item">
                  <div>
                    <span className="card__meta tabular">{game.recordedDate}</span>
                    <h3 className="card__title">{game.title}</h3>
                  </div>
                  <div className="hero-cta-row">
                    <span className="badge">{game.store}</span>
                    <span className="badge badge--accent tabular">{game.sizeLabel}</span>
                    <span
                      className={`badge ${
                        game.status === 'VerifiedFree' ? 'badge--verified' : 'badge--accent'
                      }`}
                    >
                      {game.status}
                    </span>
                  </div>
                </article>
              ))}
            </div>
          )}
        </div>
      </section>

      {/* Section 4: Vault Radar & Offer Intelligence */}
      <section
        id="vault-radar"
        className="section"
        aria-labelledby="radar-heading"
        data-section-index="4"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <Radar size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.radar.kicker}</span>
            </span>
            <h2 id="radar-heading" className="section-title">
              {copy.radar.title}
            </h2>
            <p className="section-lead">{copy.radar.lead}</p>
          </div>

          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th scope="col">{copy.radar.columns.title}</th>
                  <th scope="col">{copy.radar.columns.store}</th>
                  <th scope="col">{copy.radar.columns.priceStatus}</th>
                  <th scope="col">{copy.radar.columns.evidence}</th>
                </tr>
              </thead>
              <tbody>
                {copy.radar.rows.map((row) => (
                  <tr key={row.priceStatus}>
                    <td>{row.title}</td>
                    <td>{row.store}</td>
                    <td>
                      <span className={`badge badge--${row.tone} tabular`}>{row.priceStatus}</span>
                    </td>
                    <td>{row.evidence}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* Section 5: Duplicate Intelligence */}
      <section
        id="duplicates"
        className="section"
        aria-labelledby="duplicates-heading"
        data-section-index="5"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <CopyCheck size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.duplicates.kicker}</span>
            </span>
            <h2 id="duplicates-heading" className="section-title">
              {copy.duplicates.title}
            </h2>
            <p className="section-lead">{copy.duplicates.lead}</p>
          </div>

          <div className="grid-3">
            {copy.duplicates.items.map((item) => (
              <article key={item.title} className="card">
                <div className="card__head">
                  <h3 className="card__title">{item.title}</h3>
                  <span className="badge badge--accent">{item.stores}</span>
                </div>
                <p className="card__body">{item.editionNote}</p>
                <span className="card__meta">{item.action}</span>
              </article>
            ))}
          </div>
        </div>
      </section>

      {/* Section 6: DLC Guardian */}
      <section
        id="dlc-guardian"
        className="section"
        aria-labelledby="dlc-heading"
        data-section-index="6"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <PackageCheck size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.dlc.kicker}</span>
            </span>
            <h2 id="dlc-heading" className="section-title">
              {copy.dlc.title}
            </h2>
            <p className="section-lead">{copy.dlc.lead}</p>
          </div>

          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th scope="col">{copy.dlc.columns.edition}</th>
                  <th scope="col">{copy.dlc.columns.baseGame}</th>
                  <th scope="col">{copy.dlc.columns.dlcIncluded}</th>
                  <th scope="col">{copy.dlc.columns.verdict}</th>
                </tr>
              </thead>
              <tbody>
                {copy.dlc.rows.map((row) => (
                  <tr key={row.edition}>
                    <td>{row.edition}</td>
                    <td>{row.baseGame}</td>
                    <td>{row.dlcIncluded}</td>
                    <td>{row.verdict}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>
    </>
  );
}
