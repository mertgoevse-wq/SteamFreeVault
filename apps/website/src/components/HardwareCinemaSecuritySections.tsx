import { Cpu, Film, HardDrive, Keyboard, Monitor, ShieldCheck, VolumeX } from 'lucide-react';
import type { SiteCopy } from '../i18n/translations';

interface HardwareCinemaSecuritySectionsProps {
  copy: SiteCopy;
}

export function HardwareCinemaSecuritySections({ copy }: HardwareCinemaSecuritySectionsProps) {
  return (
    <>
      {/* Section 7: Hardware Lab */}
      <section
        id="hardware-lab"
        className="section"
        aria-labelledby="hardware-heading"
        data-section-index="7"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <Cpu size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.hardware.kicker}</span>
            </span>
            <h2 id="hardware-heading" className="section-title">
              {copy.hardware.title}
            </h2>
            <p className="section-lead">{copy.hardware.lead}</p>
          </div>

          <div className="grid-2" style={{ marginBottom: '24px' }}>
            <article className="card card--elevated">
              <h3 className="card__title">{copy.hardware.latitudeTitle}</h3>
              <p className="card__body">{copy.hardware.latitudeBody}</p>
            </article>
            <article className="card">
              <h3 className="card__title">Spec-to-hardware transparency</h3>
              <p className="card__body">{copy.hardware.noFakeFpsNote}</p>
            </article>
          </div>

          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th scope="col">{copy.hardware.columns.tier}</th>
                  <th scope="col">{copy.hardware.columns.requirement}</th>
                  <th scope="col">{copy.hardware.columns.localMatch}</th>
                  <th scope="col">{copy.hardware.columns.note}</th>
                </tr>
              </thead>
              <tbody>
                {copy.hardware.rows.map((row) => (
                  <tr key={row.tier}>
                    <td>{row.tier}</td>
                    <td className="tabular">{row.requirement}</td>
                    <td className="tabular">{row.localMatch}</td>
                    <td>{row.note}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* Section 8: Game Cinema */}
      <section
        id="game-cinema"
        className="section"
        aria-labelledby="cinema-heading"
        data-section-index="8"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <Film size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.cinema.kicker}</span>
            </span>
            <h2 id="cinema-heading" className="section-title">
              {copy.cinema.title}
            </h2>
            <p className="section-lead">{copy.cinema.lead}</p>
          </div>

          <div className="grid-3">
            <article className="card">
              <HardDrive size={18} strokeWidth={1.5} color="var(--accent-secondary)" aria-hidden="true" />
              <h3 className="card__title">{copy.cinema.cacheTitle}</h3>
              <p className="card__body">{copy.cinema.cacheBody}</p>
            </article>
            <article className="card">
              <VolumeX size={18} strokeWidth={1.5} color="var(--accent-secondary)" aria-hidden="true" />
              <h3 className="card__title">{copy.cinema.muteTitle}</h3>
              <p className="card__body">{copy.cinema.muteBody}</p>
            </article>
            <article className="card">
              <Keyboard size={18} strokeWidth={1.5} color="var(--accent-secondary)" aria-hidden="true" />
              <h3 className="card__title">{copy.cinema.keyboardTitle}</h3>
              <p className="card__body">{copy.cinema.keyboardBody}</p>
            </article>
          </div>
        </div>
      </section>

      {/* Section 9: Privacy & Security */}
      <section
        id="security"
        className="section"
        aria-labelledby="security-heading"
        data-section-index="9"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <ShieldCheck size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.security.kicker}</span>
            </span>
            <h2 id="security-heading" className="section-title">
              {copy.security.title}
            </h2>
            <p className="section-lead">{copy.security.lead}</p>
          </div>

          <div className="grid-2" style={{ marginBottom: '24px' }}>
            {copy.security.pillars.map((pillar) => (
              <article key={pillar.title} className="card">
                <h3 className="card__title">{pillar.title}</h3>
                <p className="card__body">{pillar.body}</p>
              </article>
            ))}
          </div>

          <h3 className="card__title" style={{ marginBottom: '16px' }}>
            {copy.security.sentinelHeading}
          </h3>
          <ol className="check-list">
            {copy.security.checks.map((check, index) => (
              <li key={check} className="check-list__item">
                <span className="check-list__num tabular">
                  {String(index + 1).padStart(2, '0')}
                </span>
                <span>{check}</span>
              </li>
            ))}
          </ol>
        </div>
      </section>

      {/* Section 10: Cross-Platform */}
      <section
        id="platforms"
        className="section"
        aria-labelledby="platforms-heading"
        data-section-index="10"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <Monitor size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.platforms.kicker}</span>
            </span>
            <h2 id="platforms-heading" className="section-title">
              {copy.platforms.title}
            </h2>
            <p className="section-lead">{copy.platforms.lead}</p>
          </div>

          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th scope="col">{copy.platforms.columns.os}</th>
                  <th scope="col">{copy.platforms.columns.runtime}</th>
                  <th scope="col">{copy.platforms.columns.installerStatus}</th>
                  <th scope="col">{copy.platforms.columns.sourceBuild}</th>
                </tr>
              </thead>
              <tbody>
                {copy.platforms.rows.map((row) => (
                  <tr key={row.os}>
                    <td>{row.os}</td>
                    <td>{row.runtime}</td>
                    <td>{row.installerStatus}</td>
                    <td>{row.sourceBuild}</td>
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
