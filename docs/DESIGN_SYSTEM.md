# SteamFreeVault design system

## Aesthetic direction

Product: SteamFreeVault, a desktop and CLI archival utility that monitors and assists claiming free Steam licenses.
Character: precise, utilitarian, nocturnal archive.
Material world: dark anthracite vault steel (`#0d1117`), naval slate panels (`#151b23`), subtle cool cyan status light (`#38bdf8`), and crisp monospace figures.
Signature detail: tabular price and countdown rows paired with a four-state Steam capability indicator.

## Spacing grid

All margins, paddings, gaps, and control heights stay on a 4px scale:
`4px`, `8px`, `12px`, `16px`, `20px`, `24px`, `32px`, `48px`.

- Sidebar width: `248px` expanded, `64px` collapsed on desktop; drawer overlay below `960px`.
- Sidebar nav row height: `36px`, vertical gap `4px`.
- Card padding: `16px` compact, `20px` default.
- Page edge gutter: `24px`.

## Color tokens

### Dark theme (default)

| Token | Value | Purpose | Verified contrast |
|---|---|---|---|
| `--bg-canvas` | `#0d1117` | Main viewport background | Base |
| `--bg-sidebar` | `#0a0e14` | Left navigation rail | Base |
| `--bg-surface` | `#151b23` | Card and table surface | Base |
| `--bg-elevated` | `#1c2430` | Active row, popover, input | Base |
| `--border-hairline` | `rgba(226, 232, 240, 0.09)` | Card and divider hairlines | Subtle border |
| `--border-control` | `rgba(148, 163, 184, 0.32)` | Interactive input/button boundary | >3.0:1 UI contrast |
| `--text-primary` | `#e6edf3` | Headings and primary values | 16.02:1 on canvas |
| `--text-secondary` | `#9fb0c3` | Body text and table cells | 7.81:1 on surface |
| `--text-muted` | `#8496ab` | Captions, metadata, timestamps | 5.71:1 on surface |
| `--accent` | `#38bdf8` | Primary action fill, active selection | 8.83:1 with `#0d1117` text |
| `--accent-hover` | `#7dd3fc` | Accent fill on hover | 11.35:1 with `#0d1117` text |
| `--accent-ink` | `#0d1117` | Text inside solid accent buttons | 8.83:1 on accent |
| `--status-success` | `#4ade80` | Verified claimed license | 9.94:1 on surface |
| `--status-warning` | `#fbbf24` | Expiring soon (<48h), action required | 10.37:1 on surface |
| `--status-danger` | `#f87171` | Rejected price, error, blocked state | 6.26:1 on surface |

### Light theme

| Token | Value | Purpose | Verified contrast |
|---|---|---|---|
| `--bg-canvas` | `#f4f6f9` | Main viewport background | Base |
| `--bg-sidebar` | `#eaeff5` | Left navigation rail | Base |
| `--bg-surface` | `#ffffff` | Card and table surface | Base |
| `--bg-elevated` | `#eef2f7` | Hover row and input surface | Base |
| `--border-hairline` | `rgba(15, 23, 42, 0.10)` | Card and divider hairlines | Subtle border |
| `--border-control` | `rgba(51, 65, 85, 0.34)` | Input and button boundary | >3.0:1 UI contrast |
| `--text-primary` | `#0f172a` | Headings and primary values | 16.49:1 on canvas |
| `--text-secondary` | `#334155` | Body text and descriptions | >10:1 on surface |
| `--text-muted` | `#475569` | Captions and metadata | 7.58:1 on surface |
| `--accent` | `#0369a1` | Primary action and focus ring | 5.93:1 with `#ffffff` text |
| `--accent-hover` | `#075985` | Accent fill on hover | 7.56:1 with `#ffffff` text |
| `--accent-ink` | `#ffffff` | Text inside solid accent buttons | 5.93:1 on accent |
| `--status-success` | `#15803d` | Verified claimed license | >5.0:1 on surface |
| `--status-warning` | `#b45309` | Expiring soon, manual confirmation | >5.0:1 on surface |
| `--status-danger` | `#b91c1c` | Error and blocked states | >6.0:1 on surface |

### Additional palettes

Six further palettes ship alongside `dark` and `light`. Each one overrides only
color tokens (surfaces, tints, borders, text, accent, status, shadow) and inherits
fonts, spacing, radii, and motion from `:root`.

| `data-theme` | Mood | Canvas | Accent |
|---|---|---|---|
| `midnight` | Deep indigo night | `#0b1020` | `#818cf8` indigo |
| `forest` | Moss and canopy | `#0c1512` | `#4ade80` green |
| `ember` | Warm furnace | `#1a1210` | `#fb923c` orange |
| `slate` | Cool neutral grey | `#171b21` | `#7dd3fc` sky |
| `sand` | Warm parchment (light) | `#f6f1e7` | `#92400e` rust |
| `nightshade` | Violet dusk | `#140f1c` | `#c084fc` purple |

`system` is a preference, not a palette: it resolves to `light` or `dark` from
`prefers-color-scheme`. The stored preference lives in `AppSettings.theme`; Rust
whitelists it through `sfv_core::SUPPORTED_THEMES`, and the frontend resolves it in
`resolveDocumentTheme`, falling back to `dark` for stale or unknown values.

Contrast for all eight palettes is verified by `node tools/palette-check.mjs`, which
checks twelve foreground/background pairs per palette against WCAG AA (4.5:1).
Current result: `8 themes, 96 contrast checks, 0 failure(s)`.

### Additional palettes

Six further palettes ship alongside `dark` and `light`. Each one overrides only
color tokens (surfaces, tints, borders, text, accent, status, shadow) and inherits
fonts, spacing, radii, and motion from `:root`.

| `data-theme` | Mood | Canvas | Accent |
|---|---|---|---|
| `midnight` | Deep indigo night | `#0b1020` | `#818cf8` indigo |
| `forest` | Moss and canopy | `#0c1512` | `#4ade80` green |
| `ember` | Warm furnace | `#1a1210` | `#fb923c` orange |
| `slate` | Cool neutral grey | `#171b21` | `#7dd3fc` sky |
| `sand` | Warm parchment (light) | `#f6f1e7` | `#92400e` rust |
| `nightshade` | Violet dusk | `#140f1c` | `#c084fc` purple |

`system` is a preference, not a palette: it resolves to `light` or `dark` from
`prefers-color-scheme`. The stored preference lives in `AppSettings.theme`; Rust
whitelists it through `sfv_core::SUPPORTED_THEMES`, and the frontend resolves it in
`resolveDocumentTheme`, falling back to `dark` for stale or unknown values.

Contrast for all eight palettes is verified by `node tools/palette-check.mjs`, which
checks twelve foreground/background pairs per palette against WCAG AA (4.5:1).
Current result: `8 themes, 96 contrast checks, 0 failure(s)`.

## Typography

- Interface font stack: `'Plus Jakarta Sans', 'Segoe UI', system-ui, sans-serif` (weights 400, 500, 600).
- Monospace numeric stack: `'JetBrains Mono', 'Cascadia Mono', monospace` with `font-variant-numeric: tabular-nums` on prices, discounts, counts, and timers.
- No font binaries ship with the app. The named faces are used only when installed on the host; every other platform falls through to `Segoe UI` (Windows) or `system-ui`. This keeps the installer small and avoids licensing an embedded font.
- Labels use sentence case without `uppercase` letter-spacing inflation.

## Radius scale

- Small tags and keycaps: `4px`
- Buttons, inputs, nav rows: `6px`
- Cards and tables: `10px`
- Modals and panels: `14px`

## Motion

- Single easing curve: `cubic-bezier(0.22, 1, 0.36, 1)`
- Hover/press transitions: `140ms` on `color`, `background-color`, `border-color`, `opacity`, `transform` only.
- `@media (prefers-reduced-motion: reduce)` disables non-essential motion immediately.
