# Visual audit

Audit date: `2026-12-18`

## Visual inspections performed

1. Nano Banana 3 (`gemini-nano-banana-3`) brand masters and compiled outputs:
   - Opened and inspected all six raw masters (`logo_master`, `readme_banner`, `website_hero`, `onboarding_backdrop`, `menu_header_bg`, `empty_vault_illustration`) and compiled outputs (`assets/brand/readme-banner.png`, `apps/desktop/public/og-image.png`, `assets/brand/logo-master.png`, `assets/ui/empty-vault-illustration.png`).
   - Verified replacement of the legacy neon-striped PIL banner and neon-box empty-state graphic with refined dark obsidian architectural imagery and subtle emerald-teal polar-light accents.
   - Full asset dimensions, byte sizes, and SHA-256 hashes are recorded in [docs/ASSET_PROVENANCE.md](ASSET_PROVENANCE.md).

2. Real Aurora desktop application screenshots:
   - Captured 42 screenshots across 14 core views at `1280x800`, `1920x1080`, and `2560x1440` via `apps/desktop/e2e/screenshot-factory.spec.ts` with zero horizontal overflow.
   - Visually inspected `aurora-home-1280x800.png`, `aurora-game-wall-1920x1080.png`, `aurora-cinema-1920x1080.png`, and `aurora-hardware-lab-1920x1080.png`: confirmed crisp sidebar hierarchy, high-contrast typography, zero purple gradients or glow clutter, truthful Hardware Lab output (Dell Latitude 5530 preset, zero fake FPS), and explicit demo-dataset disclosure.

3. BRAG 9-scene product video:
   - Rendered 1350 frames (45 s @ 30 fps, 1920x1080 h264, 3,230,547 bytes) plus poster still (`apps/website/public/brag-poster.png`, 139,911 bytes) and WebVTT captions (`brag-output/aurora-subtitles.vtt`).
   - Visually inspected `apps/website/public/brag-poster.png`: confirmed clean obsidian layout, readable typography, and zero fabricated claims.
