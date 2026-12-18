# Project Aurora (formerly SteamFreeVault) status

Current version: `2.0.0-beta.1` (pre-release, synchronized across `Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, `apps/desktop/package.json`, and all 11 `README*.md`).
Current phase: Phases A through F `VERIFIED` locally on `main`; public release publication and code signing remain documented in `docs/BLOCKERS.md`.

## Summary of completed work

- Phase A (Foundation): unified 9-provider `ProviderRegistry::build_shared`, 11-capability `StoreCapabilityRegistry`, float-free `PriceStatus` and `OfferEvidence`, SSRF/redirect/4 MiB hardened `http.rs`, `GameDna` identity graph, SQLite migration `20261218000001_aurora_platform.sql` (19 domain tables), macOS Keychain (`apple-native`) and multi-account tokens, idempotent README updater, and deduplicated design tokens.
- Phase B and C (Core and Intelligence): Claim Sentinel 13-check gate and `claim_evidence_history`, Duplicate Intelligence (7 warning states), DLC Guardian 2.0 with factual edition comparison, Bundle Intelligence, local Deal Agent (`GameFit`), Hardware Lab (host detector + Dell Latitude 5530 i5-1245U preset), Backlog Studio and PlayNext, Vault Doctor (11 checks + reversible undo), Time Machine price history, Value Tracker, Concierge local query engine with prompt-injection sanitizer, 1 GiB LRU safe media cache, `aurora_intelligence.rs` SQLite CRUD, shared `aurora` CLI binary alias, and 12 live Aurora Tauri IPC commands (`apps/desktop/src-tauri/src/aurora_commands.rs`).
- Phase D (Desktop Experience): 22 grouped sidebar views with zero dead links, Command Palette with Aurora Concierge queries, personalizable Home dashboard, 7-mode Universal Game Wall 2.0 virtualized under 120 DOM nodes up to 50,000 synthetic entries, Game Cinema Theater Mode (zero autoplay sound), 10-step Onboarding, Ambient and Eco/Balanced/Immersive performance modes, Aurora Studio themes, `ViewStateBoundary` 6 states, and full EN/DE localization.
- Phase E (Brand, Website, Video, Docs): 6 Nano Banana 3 brand master visuals compiled via `scripts/build_assets.py` (80 manifest assets, visually inspected, documented in `docs/ASSET_PROVENANCE.md`), 42 real Playwright Screenshot Factory captures (`1280x800`, `1920x1080`, `2560x1440`), interactive 3D Digital Vault showcase website (`apps/website/`, 15 sections, EN/DE, WebGL fallback, `.github/workflows/pages.yml`), BRAG 9-scene product video (45 s h264 MP4, poster, VTT subtitles), 11-language GitHub README Suite 3.0, and 16 open-source community and technical docs.
- Phase F (Release Engineering): real Dell Latitude 5530-class (`i5-1245U`, `15.7 GB RAM`) CLI/SQLite benchmarks (`docs/PERFORMANCE_REPORT.md`), `cargo deny check` exit 0, independent security, unslop, and visual audits (`docs/SECURITY_REVIEW.md`, `docs/UNSLOP_AUDIT.md`, `docs/VISUAL_AUDIT.md`), updated 3-OS CI matrix (`.github/workflows/ci.yml`), and honest blocker tracking (`docs/BLOCKERS.md`, `docs/RELEASE_CHECKLIST.md`).

## Latest verified test and gate outputs

- `cargo fmt --all -- --check` and Tauri fmt check: exit 0
- `cargo clippy --workspace --all-targets -- -D warnings` and Tauri clippy: exit 0
- `cargo test --workspace`: 173 passed, 0 failed
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`: 4 passed, 0 failed
- `cargo deny check`: exit 0 (`advisories ok, bans ok, licenses ok, sources ok`)
- `pnpm --dir apps/desktop lint`, `typecheck`, `test`, `build`: exit 0 (62 Vitest tests across 10 files)
- `pnpm --dir apps/desktop test:e2e` (with `AURORA_CAPTURE_SCREENSHOTS=1`): 56 passed, 0 failed
- `pnpm --dir apps/website typecheck`, `lint`, `test`, `build`: exit 0 (7 Vitest tests)
- `node tools/palette-check.mjs`: 8 themes, 96 contrast checks, 0 failures
- `node tools/asset-check.mjs`: 80 manifest assets, 6 checks passed, 0 failures
- `node tools/readme-check.mjs` and `tests/test_readme_updater.py`: all 11 READMEs and 3 Python tests passed
- Native release CLI smoke benchmark (`target/release/aurora.exe`, 9.99 MiB): cold doctor 486 ms, warm doctor 20 ms, hardware 20 ms, claim dry-run 23 ms
