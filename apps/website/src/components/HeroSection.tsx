import { ArrowUpRight, Download, ShieldCheck } from 'lucide-react';
import { GITHUB_RELEASES_URL, GITHUB_REPO_URL } from '../content/showcase';
import type { SiteCopy } from '../i18n/translations';
import { VaultHero3D } from './VaultHero3D';

interface HeroSectionProps {
  copy: SiteCopy['hero'];
}

export function HeroSection({ copy }: HeroSectionProps) {
  return (
    <section
      className="section section--hero"
      aria-labelledby="hero-heading"
      data-section-index="1"
    >
      <div className="container hero-grid">
        <div className="hero-copy">
          <div className="hero-meta-pill">
            <ShieldCheck size={16} strokeWidth={1.5} aria-hidden="true" />
            <span>{copy.pill}</span>
          </div>

          <h1 id="hero-heading" className="hero-title">
            {copy.title}
          </h1>

          <p className="hero-tagline">{copy.tagline}</p>

          <p className="hero-summary">{copy.summary}</p>

          <div className="hero-cta-row">
            <a
              href={GITHUB_RELEASES_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="btn btn--primary"
            >
              <Download size={16} strokeWidth={1.5} aria-hidden="true" />
              <span>{copy.downloadCta}</span>
            </a>

            <a
              href={GITHUB_REPO_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="btn btn--secondary"
            >
              <span>{copy.githubCta}</span>
              <ArrowUpRight size={16} strokeWidth={1.5} aria-hidden="true" />
            </a>
          </div>

          <p className="hero-honesty-note">{copy.honestyNote}</p>
        </div>

        <VaultHero3D copy={copy} />
      </div>
    </section>
  );
}
