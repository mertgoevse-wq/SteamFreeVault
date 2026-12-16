import { describe, expect, it } from 'vitest';
import { de, en, formatMessage, getCatalog, listSupportedLocales } from './index';

function collectKeysAndValues(
  obj: Record<string, unknown>,
  prefix = '',
): Array<{ key: string; value: string }> {
  const out: Array<{ key: string; value: string }> = [];
  for (const [key, value] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === 'string') {
      out.push({ key: path, value });
    } else if (value && typeof value === 'object' && !Array.isArray(value)) {
      out.push(...collectKeysAndValues(value as Record<string, unknown>, path));
    }
  }
  return out;
}

describe('i18n parity and anti-slop discipline', () => {
  it('en and de expose identical leaf keys', () => {
    const enEntries = collectKeysAndValues(en);
    const deEntries = collectKeysAndValues(de);
    const enKeys = enEntries.map((item) => item.key).sort();
    const deKeys = deEntries.map((item) => item.key).sort();

    expect(deKeys).toEqual(enKeys);
  });

  it('contains zero em-dashes, zero curly quotes, and zero empty translations', () => {
    const allEntries = [
      ...collectKeysAndValues(en).map((e) => ({
        locale: 'en',
        ...e,
      })),
      ...collectKeysAndValues(de).map((e) => ({
        locale: 'de',
        ...e,
      })),
    ];

    for (const entry of allEntries) {
      expect(entry.value.trim().length, `${entry.locale}.${entry.key} empty`).toBeGreaterThan(0);
      expect(entry.value, `${entry.locale}.${entry.key} em-dash`).not.toContain('\u2014');
      expect(entry.value, `${entry.locale}.${entry.key} curly quote`).not.toMatch(/[\u2018\u2019\u201c\u201d]/);
      expect(entry.value, `${entry.locale}.${entry.key} exclamation mark`).not.toContain('!');
    }
  });

  it('supports extensible locale registry and interpolation', () => {
    const locales = listSupportedLocales().map((l) => l.code);
    expect(locales).toContain('en');
    expect(locales).toContain('de');
    expect(getCatalog('de-AT')).toBe(de);
    expect(getCatalog('fr')).toBe(en);
    expect(formatMessage(en.wizard.progressLabel, { current: 3, total: 12 })).toBe('Step 3 of 12');
  });
});
