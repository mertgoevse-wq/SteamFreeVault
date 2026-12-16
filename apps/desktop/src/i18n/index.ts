import { de } from './de';
import { en, type TranslationCatalog } from './en';

export interface LocaleDefinition {
  code: string;
  label: string;
  catalog: TranslationCatalog;
}

const localeRegistry = new Map<string, LocaleDefinition>([
  ['en', { code: 'en', label: en.app.languageEn, catalog: en }],
  ['de', { code: 'de', label: de.app.languageDe, catalog: de }],
]);

export function registerLocale(definition: LocaleDefinition): void {
  localeRegistry.set(definition.code.toLowerCase(), definition);
}

export function listSupportedLocales(): LocaleDefinition[] {
  return [...localeRegistry.values()];
}

export function getCatalog(language: string): TranslationCatalog {
  const normalized = language.trim().toLowerCase();
  const base = normalized.split('-')[0] ?? 'en';
  return localeRegistry.get(normalized)?.catalog ?? localeRegistry.get(base)?.catalog ?? en;
}

export function formatMessage(
  template: string,
  params?: Record<string, string | number>,
): string {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (_, key: string) => {
    const val = params[key];
    return val !== undefined ? String(val) : `{${key}}`;
  });
}

export { en, de };
export type { TranslationCatalog };
