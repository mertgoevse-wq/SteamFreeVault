import { useState } from 'react';
import {
  ArrowUpRight,
  ChevronDown,
  Download,
  HelpCircle,
  Image as ImageIcon,
  PlaySquare,
  Terminal,
} from 'lucide-react';
import {
  GITHUB_ARCH_URL,
  GITHUB_ISSUES_URL,
  GITHUB_LICENSE_URL,
  GITHUB_RELEASES_URL,
  GITHUB_REPO_URL,
  GITHUB_SECURITY_URL,
  SOURCE_BUILD_COMMANDS,
} from '../content/showcase';
import type { SiteCopy } from '../i18n/translations';

interface MediaDownloadFaqFooterProps {
  copy: SiteCopy;
}

export function MediaDownloadFaqFooter({ copy }: MediaDownloadFaqFooterProps) {
  const [failedImages, setFailedImages] = useState<Record<string, boolean>>({});
  const [openFaqIndex, setOpenFaqIndex] = useState<number | null>(0);

  return (
    <>
      {/* Section 11: Screenshots Gallery */}
      <section
        id="screenshots"
        className="section"
        aria-labelledby="screenshots-heading"
        data-section-index="11"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <ImageIcon size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.screenshots.kicker}</span>
            </span>
            <h2 id="screenshots-heading" className="section-title">
              {copy.screenshots.title}
            </h2>
            <p className="section-lead">{copy.screenshots.lead}</p>
          </div>

          <div className="grid-3">
            {copy.screenshots.cards.map((card) => {
              const showFallback = failedImages[card.id] === true;
              return (
                <figure key={card.id} className="card">
                  <div className="screenshot-frame">
                    {!showFallback && (
                      <img
                        src={card.src}
                        alt={card.title}
                        loading="lazy"
                        onError={() => {
                          setFailedImages((prev) => ({ ...prev, [card.id]: true }));
                        }}
                      />
                    )}
                    <div className="card__head">
                      <span className="badge badge--accent tabular">{card.viewLabel}</span>
                      <span className="badge">{copy.screenshots.fallbackBadge}</span>
                    </div>
                    <div>
                      <p className="card__meta tabular">{card.src}</p>
                    </div>
                  </div>
                  <figcaption>
                    <h3 className="card__title">{card.title}</h3>
                    <p className="card__body">{card.caption}</p>
                  </figcaption>
                </figure>
              );
            })}
          </div>
        </div>
      </section>

      {/* Section 12: Product Video Preview */}
      <section
        id="video-preview"
        className="section"
        aria-labelledby="video-heading"
        data-section-index="12"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <PlaySquare size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.video.kicker}</span>
            </span>
            <h2 id="video-heading" className="section-title">
              {copy.video.title}
            </h2>
            <p className="section-lead">{copy.video.lead}</p>
          </div>

          <div className="video-poster">
            <div className="video-poster__stage">
              <PlaySquare size={32} strokeWidth={1.5} color="var(--accent-secondary)" aria-hidden="true" />
              <h3 className="card__title">{copy.video.posterTitle}</h3>
              <span className="badge badge--accent">{copy.video.statusLabel}</span>
            </div>

            <div className="hero-copy">
              <p className="card__body">{copy.video.posterBody}</p>
              <p className="card__meta">{copy.video.audioNote}</p>
              <div className="hero-cta-row">
                <a
                  href={GITHUB_RELEASES_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="btn btn--secondary"
                >
                  <span>{copy.video.ctaLabel}</span>
                  <ArrowUpRight size={16} strokeWidth={1.5} aria-hidden="true" />
                </a>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Section 13: Download Section */}
      <section
        id="download"
        className="section"
        aria-labelledby="download-heading"
        data-section-index="13"
      >
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <Download size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.download.kicker}</span>
            </span>
            <h2 id="download-heading" className="section-title">
              {copy.download.title}
            </h2>
            <p className="section-lead">{copy.download.lead}</p>
          </div>

          <div className="grid-2">
            <article className="card card--elevated">
              <div className="card__head">
                <h3 className="card__title">{copy.download.releaseTitle}</h3>
                <span className="badge badge--warning tabular">{copy.download.releaseBadge}</span>
              </div>
              <p className="card__body">{copy.download.releaseBody}</p>
              <div className="hero-cta-row">
                <a
                  href={GITHUB_RELEASES_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="btn btn--primary"
                >
                  <Download size={16} strokeWidth={1.5} aria-hidden="true" />
                  <span>{copy.download.releaseCta}</span>
                </a>
              </div>
            </article>

            <article className="card">
              <div className="card__head">
                <h3 className="card__title">{copy.download.sourceTitle}</h3>
                <Terminal size={16} strokeWidth={1.5} color="var(--accent-secondary)" aria-hidden="true" />
              </div>
              <p className="card__body">{copy.download.sourceBody}</p>
              <span className="card__meta">{copy.download.cliHeading}</span>
              <pre className="code-block">
                <code>{SOURCE_BUILD_COMMANDS}</code>
              </pre>
            </article>
          </div>
        </div>
      </section>

      {/* Section 14: FAQ */}
      <section id="faq" className="section" aria-labelledby="faq-heading" data-section-index="14">
        <div className="container">
          <div className="section-header">
            <span className="section-kicker">
              <HelpCircle size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.faq.kicker}</span>
            </span>
            <h2 id="faq-heading" className="section-title">
              {copy.faq.title}
            </h2>
            <p className="section-lead">{copy.faq.lead}</p>
          </div>

          <div className="faq-list">
            {copy.faq.items.map((item, idx) => {
              const isOpen = openFaqIndex === idx;
              return (
                <div key={item.question} className="faq-item">
                  <h3>
                    <button
                      type="button"
                      className="faq-trigger"
                      aria-expanded={isOpen}
                      aria-controls={`faq-panel-${idx}`}
                      onClick={() => {
                        setOpenFaqIndex(isOpen ? null : idx);
                      }}
                    >
                      <span>{item.question}</span>
                      <ChevronDown
                        size={16}
                        strokeWidth={1.5}
                        aria-hidden="true"
                        style={{
                          transform: isOpen ? 'rotate(180deg)' : 'rotate(0deg)',
                          transition: 'transform 140ms cubic-bezier(0.22, 1, 0.36, 1)',
                        }}
                      />
                    </button>
                  </h3>
                  {isOpen && (
                    <div id={`faq-panel-${idx}`} className="faq-panel">
                      <p>{item.answer}</p>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        </div>
      </section>
    </>
  );
}

export function SiteFooter({ copy }: MediaDownloadFaqFooterProps) {
  return (
    <footer className="site-footer" data-section-index="15">
      <div className="container">
        <div className="footer-grid">
          <div>
            <h2 className="card__title">Project Aurora</h2>
            <p className="card__body" style={{ marginTop: '8px' }}>
              {copy.footer.tagline}
            </p>
            <p className="card__meta" style={{ marginTop: '12px' }}>
              {copy.footer.license}
            </p>
          </div>

          <div>
            <h3 className="card__title">{copy.footer.projectHeading}</h3>
            <ul className="footer-links">
              <li>
                <a href={GITHUB_REPO_URL} target="_blank" rel="noopener noreferrer">
                  {copy.footer.links.repo}
                </a>
              </li>
              <li>
                <a href={GITHUB_RELEASES_URL} target="_blank" rel="noopener noreferrer">
                  {copy.footer.links.releases}
                </a>
              </li>
              <li>
                <a href={GITHUB_ARCH_URL} target="_blank" rel="noopener noreferrer">
                  {copy.footer.links.contributing}
                </a>
              </li>
            </ul>
          </div>

          <div>
            <h3 className="card__title">{copy.footer.communityHeading}</h3>
            <ul className="footer-links">
              <li>
                <a href={GITHUB_ISSUES_URL} target="_blank" rel="noopener noreferrer">
                  {copy.footer.links.issues}
                </a>
              </li>
              <li>
                <a href={GITHUB_SECURITY_URL} target="_blank" rel="noopener noreferrer">
                  {copy.footer.links.security}
                </a>
              </li>
              <li>
                <a href={GITHUB_LICENSE_URL} target="_blank" rel="noopener noreferrer">
                  {copy.footer.links.licenseFile}
                </a>
              </li>
            </ul>
          </div>
        </div>

        <div className="footer-bottom">
          <span>{copy.footer.bottomNote}</span>
          <span className="tabular">v2.0.0-beta.1</span>
        </div>
      </div>
    </footer>
  );
}
