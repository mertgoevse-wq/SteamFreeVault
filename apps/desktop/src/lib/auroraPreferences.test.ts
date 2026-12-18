import { describe, expect, it } from 'vitest';
import {
  contrastRatio,
  createDefaultAuroraPreferences,
  validateStudioThemeJson,
} from './auroraPreferences';

describe('Aurora Studio preferences and WCAG theme validation', () => {
  it('defaults to Eco performance and Low ambient intensity for Dell Latitude 5530', () => {
    const defaults = createDefaultAuroraPreferences();
    expect(defaults.performanceMode).toBe('eco');
    expect(defaults.ambientIntensity).toBe('low');
    expect(defaults.homeSections.length).toBe(7);
  });

  it('accepts valid WCAG AA custom theme JSON and rejects low-contrast payloads', () => {
    const valid = JSON.stringify({
      name: 'Verified Steel',
      bgCanvas: '#0d1117',
      bgSurface: '#151b23',
      bgElevated: '#1c2430',
      textPrimary: '#e6edf3',
      textSecondary: '#9fb0c3',
      textMuted: '#8496ab',
      accent: '#38bdf8',
      accentInk: '#0d1117',
    });
    expect(validateStudioThemeJson(valid).ok).toBe(true);
    expect(contrastRatio('#e6edf3', '#0d1117')).toBeGreaterThan(15);

    const lowContrast = JSON.stringify({
      name: 'Broken Low Contrast',
      bgCanvas: '#111111',
      bgSurface: '#151515',
      bgElevated: '#1c1c1c',
      textPrimary: '#222222',
      textSecondary: '#222222',
      textMuted: '#222222',
      accent: '#333333',
      accentInk: '#222222',
    });
    const rejected = validateStudioThemeJson(lowContrast);
    expect(rejected.ok).toBe(false);
    expect(rejected.error).toContain('WCAG AA contrast failure');

    expect(validateStudioThemeJson('not-json').ok).toBe(false);
  });
});
