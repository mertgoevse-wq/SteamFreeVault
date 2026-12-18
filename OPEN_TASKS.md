# Open tasks

Status legend: `[x]` done and verified, `[~]` partial, `[ ]` open.

## Phase 2 (Universal Multi-Store)

- [x] Milestone 14: Universal Data Model & Migration (`sfv-core` / `sfv-storage`)
  - Store source identifiers for `steam`, `epic`, `gog`, `amazon`, `itch`, `indiegala`.
  - SQLite migration `20261216000001_universal_vault.sql`.
- [x] Milestone 15: Universal Store Adapter Registry (`sfv-providers`)
  - `StoreAdapter` trait, `StoreCapabilityRegistry`, registry tests (`registry_test.rs`).
- [~] Milestone 16–18: Non-Steam adapters
  - `epic.rs`, `gog.rs`, `amazon.rs`, `itch.rs`, `indiegala.rs` exist and are tested, but
    every trait method returns `ProviderError::Unsupported`. They must stay that way
    until an authorized feed or store API exists.
  - Remaining work, per store: an authorized discovery source, a library import path, and
    capability entries in `StoreCapabilityRegistry` that flip to `Supported` only when the
    calls return real data.
- [~] Milestone 19: Store filtering UI
  - The Dashboard and store filters ship. Non-Steam rows render `Unsupported` honestly.
- [x] Milestone 20: Phase 2 release
  - Multi-store adapter registration complete (`apps/desktop/src-tauri/src/state.rs`) and verified.
- [x] Milestone 21: Project Aurora v2.0.0 Public Release
  - Rebranding, asset generation, GitHub README cinematic banner embedded across all 11 languages, and full quality validation complete.
- [x] Widen GamerPower beyond Steam — `GamerPowerProvider::with_platforms` takes the
  configured platform scope (`crates/sfv-providers/src/gamerpower.rs`), the defaults to
  `steam` stay unchanged, and `SUPPORTED_GAMERPOWER_PLATFORMS` in
  `crates/sfv-core/src/domain.rs` whitelists the slugs the UI may offer. Covered by
  `provider_tests.rs`.
- [x] Make `AuthorizedFeedProvider` configurable — it now takes the persisted
  `feed_urls` setting in both `apps/desktop/src-tauri/src/state.rs` and
  `apps/cli/src/commands.rs`. Entries are validated by
  `url_guard::validate_feed_url` inside `AppSettings::sanitized()` before they are stored,
  and the provider re-validates at request time.
- [x] Settings validation lives in one place — `AppSettings::sanitized()` replaced the
  per-surface copies in the Tauri command and the CLI; `sanitize_settings` in
  `apps/desktop/src-tauri/src/commands.rs` is now a thin wrapper.
- [x] Frontend e2e coverage for the new settings section — closed by two Playwright cases
  in `e2e/app.spec.ts`; details under "Quality gates" below and `docs/UNSLOP_AUDIT.md`,
  Gate 15.

## Brag output (Waves M and O)

- [x] Correct `brag-output/brag-plan.md` and `composition/Root.tsx` so they state only
  what the code does: three live sources, five `Unsupported` adapters, keyring vault,
  URL guard, unencrypted atomic backups, version `1.0.0`.
- [x] Make the composition renderable and measure the result: `tsc --noEmit` exit 0;
  poster 1920x1080; video h264, 1920x1080, 30 fps, 600 frames, 20.000 s, 1067499 bytes.
- [ ] Publish the rendered media. `brag-output/composition/out/` is gitignored, so the
  video and poster exist only locally and are not attached to any release yet.

## Tracking-document corrections

- [x] `PROJECT_STATUS.md` no longer claims working Epic/GOG/Amazon/itch/IndieGala
  integrations; it states the skeleton status and cites the lines that prove it.
- [x] `ROADMAP.md` marks Milestone 16–18 `[~]` and Milestone 20 `[ ]`.
- [x] Test count corrected from "51+" to the measured 99 workspace tests, then to 115
  after the settings-validation and configurable-feeds work, then to 122 after the
  feed SSRF hardening, then to 125 after the proxy and IPv6 follow-up fixes, then to 129
  after the Wave D theme work.
- [x] Frontend test count recorded as 46 tests across 6 files and 14 e2e cases at the
  end of Wave D (was 42 across 5 files with 8 e2e cases after the toast work).
- [x] Duplicated Gate 9 section in `docs/UNSLOP_AUDIT.md` and a duplicated "Work landed
  before Wave C" block in `docs/AURORA_ROADMAP.md` merged into one section each; the new
  work is recorded as Gate 10.
- [x] `docs/HANDOFF.md` no longer presents the old `feature/universal-gaming-vault` branch or
  stale HEAD as current; it now carries a dated section that points to `main` and the
  Aurora tracking documents.

## Maintenance (v1 CI remediation)

- [x] Restore green `Security Audit & Secret Scan` job on `main`
  - Allow `CDLA-Permissive-2.0` (via `webpki-roots`/`reqwest`) in `deny.toml`.
  - Acknowledge `RUSTSEC-2026-0543` (`chrono` informational-unmaintained); migration tracked in `docs/BLOCKERS.md`.
- [x] Merge open Dependabot PRs into `main` and remove the merged branches.
  - 13 Dependabot PRs merged on 2026-12-17; three major bumps needed code fixes (quick-xml 0.42, rand 0.10, rusqlite 0.44) and the Tauri lockfile was refreshed twice.
  - `vitest` 5.1.2 landed through replacement PR #14 after Dependabot closed PR #10 (unparseable `pnpm-lock.yaml`).

## Aurora pass

Wave-level work is tracked in `docs/AURORA_ROADMAP.md`; the running log is
`docs/AUTONOMOUS_TASKS.md`.

- [x] Toast confirmations (`components/ToastStack.tsx`): a finished scan and a saved
  setting report through a polite `role="status"` stack instead of the persistent error
  banner. Each toast owns its timer; 4 component tests plus 2 App integration tests.
- [x] Skeleton loaders (`components/Skeleton.tsx`): the initial load paints placeholder
  masthead, tier, KPI, and panel shapes that reuse the settled grid classes, so nothing
  reflows when data arrives. One polite `role="status"` message, `aria-busy` shell, every
  shape `aria-hidden`, and the sheen stops under `prefers-reduced-motion`. 4 component tests.
- [x] Compact tablet band between `960px` and `1199px`. Above the drawer threshold the
  sidebar stays in flow at 212px with reduced topbar and page padding, card and masthead
  padding drop one step, and the masthead shortens to 132px. The grids keep their `auto-fit`
  reflow, so no column disappears and nothing below `960px` changes. Two Playwright cases
  (1024x768 and 1199x900) assert the sidebar width, the hidden `Menu` button, and the absence
  of horizontal overflow.
- [x] Frontend e2e coverage for the settings feed/platform section (moved here from
  Phase 2 because it is the same Playwright suite). Two cases: the feed URL field rejects a
  non-https scheme and a loopback address, accepts a public https feed, renders it back
  normalised, clears the draft, and removes it again; the platform grid never empties,
  because `normalizeGamerpowerPlatforms` falls back to `steam`. Suite is 14 passing.
- [x] Asset pipeline (Wave C). `scripts/build_assets.py` re-encodes the shipped artwork
  from JPGs that stay outside the repo and offers two source-free modes: `--report`
  rewrites `assets/manifest.json` and `--social-card` crops
  `apps/desktop/public/og-image.png` (1200x630). Every mode that needs the source reads
  `SFV_ASSET_SOURCE_DIR` and fails with a message naming it instead of silently doing
  nothing. The manifest freezes 35 assets by bytes, SHA-256 and dimensions (6014113 bytes).
  `tools/asset-check.mjs` is dependency-free Node ESM and checks manifest fidelity, 42
  local image references, 49 local Markdown links, 4 imported frontend assets, 5 Tauri
  bundle icons and the `og:image` path: 6 passed, 0 failed. CI runs it next to
  `tools/palette-check.mjs` after the frontend build (`docs/UNSLOP_AUDIT.md`, Gate 17).
- [x] Widened-canvas band above `1440px`. Above `1440px` the reading-column cap relaxes
  to `1800px` and centres with `margin-inline: auto`, so a 2560px display gets symmetrical
  side margins instead of one dead strip. The extra width goes into the horizontal page
  padding (`--space-8`), card and masthead padding (`--space-6`), and a taller 176px
  masthead, while the `auto-fit` grids still decide the column count. Two Playwright cases
  (1920x1080 and 2560x1440) assert the widened band, the centred margins within a 2px
  tolerance, and the absence of horizontal overflow. Suite is 14 passing.
