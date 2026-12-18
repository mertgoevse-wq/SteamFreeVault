import { Shield } from 'lucide-react';
import type { Locale, SiteCopy } from '../i18n/translations';

interface SiteHeaderProps {
  locale: Locale;
  onLocaleChange: (next: Locale) => void;
  copy: SiteCopy;
}

export function SiteHeader({ locale, onLocaleChange, copy }: SiteHeaderProps) {
  return (
    <header className="site-header">
      <div className="container site-header__inner">
        <a href="#main-content" className="brand-mark">
          <span className="brand-mark__badge" aria-hidden="true">
            <Shield size={16} strokeWidth={1.5} />
          </span>
          <span>Project Aurora</span>
          <span className="brand-mark__sub">SteamFreeVault</span>
        </a>

        <nav className="primary-nav" aria-label={copy.navAriaLabel}>
          <a href="#universe">{copy.nav.universe}</a>
          <a href="#game-wall">{copy.nav.wall}</a>
          <a href="#vault-radar">{copy.nav.radar}</a>
          <a href="#security">{copy.nav.security}</a>
          <a href="#download">{copy.nav.download}</a>
          <a href="#faq">{copy.nav.faq}</a>
        </nav>

        <div className="header-actions">
          <div className="lang-switch" role="group" aria-label="Language">
            <button
              type="button"
              className="lang-switch__btn"
              aria-pressed={locale === 'en'}
              onClick={() => {
                onLocaleChange('en');
              }}
            >
              EN
            </button>
            <button
              type="button"
              className="lang-switch__btn"
              aria-pressed={locale === 'de'}
              onClick={() => {
                onLocaleChange('de');
              }}
            >
              DE
            </button>
          </div>
        </div>
      </div>
    </header>
  );
}
