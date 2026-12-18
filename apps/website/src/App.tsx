import { useEffect, useState } from 'react';
import { CoreIntelligenceSections } from './components/CoreIntelligenceSections';
import { HardwareCinemaSecuritySections } from './components/HardwareCinemaSecuritySections';
import { HeroSection } from './components/HeroSection';
import { MediaDownloadFaqFooter, SiteFooter } from './components/MediaDownloadFaqFooter';
import { SiteHeader } from './components/SiteHeader';
import { TRANSLATIONS, type Locale } from './i18n/translations';

export function App() {
  const [locale, setLocale] = useState<Locale>('en');
  const copy = TRANSLATIONS[locale];

  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  return (
    <>
      <a href="#main-content" className="skip-link">
        {copy.skipToContent}
      </a>

      <SiteHeader locale={locale} onLocaleChange={setLocale} copy={copy} />

      <main id="main-content">
        <HeroSection copy={copy.hero} />
        <CoreIntelligenceSections copy={copy} />
        <HardwareCinemaSecuritySections copy={copy} />
        <MediaDownloadFaqFooter copy={copy} />
      </main>

      <SiteFooter copy={copy} />
    </>
  );
}
