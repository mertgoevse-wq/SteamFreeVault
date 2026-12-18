import type {
  AmbientIntensity,
  AuroraUiPreferences,
  DensityMode,
  HomeSectionId,
  PerformanceMode,
} from '../types/aurora';

const STORAGE_KEY = 'aurora.ui.preferences.v1';

export const DEFAULT_HOME_SECTIONS: ReadonlyArray<{ id: HomeSectionId; visible: boolean }> = [
  { id: 'hero', visible: true },
  { id: 'free_offers', visible: true },
  { id: 'expiring_soon', visible: true },
  { id: 'recently_added', visible: true },
  { id: 'play_next', visible: true },
  { id: 'sync_health', visible: true },
  { id: 'library_summary', visible: true },
];

export function createDefaultAuroraPreferences(): AuroraUiPreferences {
  return {
    homeSections: DEFAULT_HOME_SECTIONS.map((s) => ({ ...s })),
    showRecommendations: true,
    defaultStartView: 'overview',
    compactMode: false,
    favoriteViews: ['overview', 'vault-radar', 'game-wall'],
    recentViews: ['overview'],
    ambientIntensity: 'low',
    performanceMode: 'eco',
    fontScale: 1,
    density: 'comfortable',
    sidebarWidthPx: 248,
    gridMinWidthPx: 290,
    highContrast: false,
    customThemeJson: null,
    selectedStores: ['steam', 'epic', 'gog'],
    userInterests: ['Strategy', 'Indie', 'Sci-Fi'],
    offlineMode: false,
  };
}

export interface StudioThemePayload {
  name: string;
  bgCanvas: string;
  bgSurface: string;
  bgElevated: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  accent: string;
  accentInk: string;
}

const HEX_RE = /^#[0-9a-f]{6}$/i;

function hexToRgb(hex: string): [number, number, number] {
  const value = Number.parseInt(hex.slice(1), 16);
  return [(value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff];
}

function linearChannel(c: number): number {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function relativeLuminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex);
  return 0.2126 * linearChannel(r) + 0.7152 * linearChannel(g) + 0.0722 * linearChannel(b);
}

export function contrastRatio(fg: string, bg: string): number {
  const l1 = relativeLuminance(fg);
  const l2 = relativeLuminance(bg);
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

export interface ThemeValidationResult {
  ok: boolean;
  theme?: StudioThemePayload;
  error?: string;
}

export function validateStudioThemeJson(raw: string): ThemeValidationResult {
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return { ok: false, error: 'Invalid JSON syntax.' };
  }
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    return { ok: false, error: 'Theme JSON must be an object.' };
  }
  const obj = parsed as Record<string, unknown>;
  const requiredHexFields = [
    'bgCanvas',
    'bgSurface',
    'bgElevated',
    'textPrimary',
    'textSecondary',
    'textMuted',
    'accent',
    'accentInk',
  ] as const;

  const name = typeof obj['name'] === 'string' && obj['name'].trim().length > 0 ? obj['name'].trim() : '';
  if (!name) {
    return { ok: false, error: 'Theme requires a non-empty name.' };
  }

  for (const field of requiredHexFields) {
    const val = obj[field];
    if (typeof val !== 'string' || !HEX_RE.test(val)) {
      return { ok: false, error: `Field "${field}" must be a 6-digit hex color (e.g. #0d1117).` };
    }
  }

  const theme: StudioThemePayload = {
    name,
    bgCanvas: obj['bgCanvas'] as string,
    bgSurface: obj['bgSurface'] as string,
    bgElevated: obj['bgElevated'] as string,
    textPrimary: obj['textPrimary'] as string,
    textSecondary: obj['textSecondary'] as string,
    textMuted: obj['textMuted'] as string,
    accent: obj['accent'] as string,
    accentInk: obj['accentInk'] as string,
  };

  const checks: Array<[string, string, string]> = [
    ['textPrimary on bgCanvas', theme.textPrimary, theme.bgCanvas],
    ['textPrimary on bgSurface', theme.textPrimary, theme.bgSurface],
    ['textSecondary on bgSurface', theme.textSecondary, theme.bgSurface],
    ['textMuted on bgSurface', theme.textMuted, theme.bgSurface],
    ['accentInk on accent', theme.accentInk, theme.accent],
    ['accent on bgCanvas', theme.accent, theme.bgCanvas],
  ];

  for (const [label, fg, bg] of checks) {
    const ratio = contrastRatio(fg, bg);
    if (ratio < 4.5) {
      return {
        ok: false,
        error: `WCAG AA contrast failure for ${label} (${ratio.toFixed(2)}:1, requires >= 4.5:1).`,
      };
    }
  }

  return { ok: true, theme };
}

export function loadAuroraPreferences(): AuroraUiPreferences {
  const defaults = createDefaultAuroraPreferences();
  if (typeof window === 'undefined' || typeof window.localStorage === 'undefined') {
    return defaults;
  }
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return defaults;
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
      return defaults;
    }
    const obj = parsed as Partial<AuroraUiPreferences>;
    const validAmbient: readonly AmbientIntensity[] = ['off', 'low', 'standard', 'high'];
    const validPerf: readonly PerformanceMode[] = ['eco', 'balanced', 'immersive'];
    const validDensity: readonly DensityMode[] = ['compact', 'comfortable', 'spacious'];

    return {
      homeSections:
        Array.isArray(obj.homeSections) && obj.homeSections.length === DEFAULT_HOME_SECTIONS.length
          ? obj.homeSections
          : defaults.homeSections,
      showRecommendations:
        typeof obj.showRecommendations === 'boolean'
          ? obj.showRecommendations
          : defaults.showRecommendations,
      defaultStartView:
        typeof obj.defaultStartView === 'string'
          ? obj.defaultStartView
          : defaults.defaultStartView,
      compactMode: typeof obj.compactMode === 'boolean' ? obj.compactMode : defaults.compactMode,
      favoriteViews: Array.isArray(obj.favoriteViews) ? obj.favoriteViews : defaults.favoriteViews,
      recentViews: Array.isArray(obj.recentViews) ? obj.recentViews : defaults.recentViews,
      ambientIntensity:
        obj.ambientIntensity && validAmbient.includes(obj.ambientIntensity)
          ? obj.ambientIntensity
          : defaults.ambientIntensity,
      performanceMode:
        obj.performanceMode && validPerf.includes(obj.performanceMode)
          ? obj.performanceMode
          : defaults.performanceMode,
      fontScale:
        typeof obj.fontScale === 'number' && obj.fontScale >= 0.85 && obj.fontScale <= 1.25
          ? obj.fontScale
          : defaults.fontScale,
      density:
        obj.density && validDensity.includes(obj.density) ? obj.density : defaults.density,
      sidebarWidthPx:
        typeof obj.sidebarWidthPx === 'number' &&
        obj.sidebarWidthPx >= 216 &&
        obj.sidebarWidthPx <= 320
          ? obj.sidebarWidthPx
          : defaults.sidebarWidthPx,
      gridMinWidthPx:
        typeof obj.gridMinWidthPx === 'number' &&
        obj.gridMinWidthPx >= 220 &&
        obj.gridMinWidthPx <= 380
          ? obj.gridMinWidthPx
          : defaults.gridMinWidthPx,
      highContrast:
        typeof obj.highContrast === 'boolean' ? obj.highContrast : defaults.highContrast,
      customThemeJson: typeof obj.customThemeJson === 'string' ? obj.customThemeJson : null,
      selectedStores: Array.isArray(obj.selectedStores)
        ? obj.selectedStores
        : defaults.selectedStores,
      userInterests: Array.isArray(obj.userInterests) ? obj.userInterests : defaults.userInterests,
      offlineMode: typeof obj.offlineMode === 'boolean' ? obj.offlineMode : defaults.offlineMode,
    };
  } catch {
    return defaults;
  }
}

export function saveAuroraPreferencesLocal(prefs: AuroraUiPreferences): void {
  if (typeof window === 'undefined' || typeof window.localStorage === 'undefined') {
    return;
  }
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    // Storage quota or private mode failure falls back gracefully to in-memory state.
  }
}

export function applyStudioPreferencesToDocument(prefs: AuroraUiPreferences): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  root.dataset['ambient'] = prefs.ambientIntensity;
  root.dataset['performance'] = prefs.performanceMode;
  root.dataset['density'] = prefs.compactMode ? 'compact' : prefs.density;
  root.dataset['contrast'] = prefs.highContrast ? 'high' : 'normal';
  root.style.setProperty('--aurora-font-scale', String(prefs.fontScale));
  root.style.setProperty('--sidebar-width', `${prefs.sidebarWidthPx}px`);
  root.style.setProperty('--aurora-grid-min', `${prefs.gridMinWidthPx}px`);

  const customProps = [
    '--bg-canvas',
    '--bg-surface',
    '--bg-elevated',
    '--text-primary',
    '--text-secondary',
    '--text-muted',
    '--accent',
    '--accent-ink',
  ];

  if (prefs.customThemeJson) {
    const validated = validateStudioThemeJson(prefs.customThemeJson);
    if (validated.ok && validated.theme) {
      root.style.setProperty('--bg-canvas', validated.theme.bgCanvas);
      root.style.setProperty('--bg-surface', validated.theme.bgSurface);
      root.style.setProperty('--bg-elevated', validated.theme.bgElevated);
      root.style.setProperty('--text-primary', validated.theme.textPrimary);
      root.style.setProperty('--text-secondary', validated.theme.textSecondary);
      root.style.setProperty('--text-muted', validated.theme.textMuted);
      root.style.setProperty('--accent', validated.theme.accent);
      root.style.setProperty('--accent-ink', validated.theme.accentInk);
      return;
    }
  }
  for (const prop of customProps) {
    root.style.removeProperty(prop);
  }
}
