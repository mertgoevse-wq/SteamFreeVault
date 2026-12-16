import type { TranslationCatalog } from '../i18n';

interface GamerPowerFooterProps {
  t: TranslationCatalog;
  onOpenExternal: (url: string) => void;
}

export function GamerPowerFooter({ t, onOpenExternal }: GamerPowerFooterProps) {
  return (
    <footer className="attribution-footer">
      <span>
        {t.discover.attributionPrefix}{' '}
        <a
          href="https://www.gamerpower.com"
          target="_blank"
          rel="noopener noreferrer"
          onClick={(event) => {
            event.preventDefault();
            onOpenExternal('https://www.gamerpower.com');
          }}
        >
          {t.discover.attributionLinkLabel}
        </a>
      </span>
    </footer>
  );
}
