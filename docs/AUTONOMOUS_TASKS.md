# Autonomous Task Log

Working log for the Aurora pass. Newest activity first. A task moves to "Done" only
after its change is committed and its gates run against the real tree.

## In progress

- Nothing. Next up: Wave A implementation (GamerPower platform scope,
  `AuthorizedFeedProvider` configuration).

## Done

### 2026-12-17 — Widened canvas above 1440px

- Measured the defect first: at 2560px the `.main-column` was 2312px wide while
  `.page-main` stayed capped at 1440px, so `leftGap` was 0 and `rightGap` 872. All of the
  spare width sat in one dead strip on the right.
- Wrote two Playwright cases first (`ultrawide-1920`, `ultrawide-2560`) that assert a
  `.page-main` width above 1440px, symmetric side gaps within 2px, and no horizontal
  overflow. Both failed with `Expected: > 1440` / `Received: 1440`.
- `layout.css`: a `@media (min-width: 1441px)` band relaxes the cap to 1800px, centres
  the column with `margin-inline: auto`, and widens the horizontal padding to `--space-8`.
  The 1440px base cap stays, because an uncapped column would stretch the three-column
  grids past readability.
- `components.css`: the same band raises card and masthead padding to `--space-6` and the
  masthead to 176px. `auto-fit` still decides the column count; the extra width becomes
  breathing room, not a new column.
- An earlier edit had pasted the `ULTRAWIDE_VIEWPORTS` declaration and its test block
  twice, which broke collection with `Identifier 'ULTRAWIDE_VIEWPORTS' has already been
  declared`. The second copy was removed before the run counted.
- A first green attempt failed on `Received: 1440` even though the source CSS was
  correct: `vite preview` serves `dist/`, and the reused server still held the old build.
  After `pnpm build` both cases passed. Recorded as Gate 16 in `docs/UNSLOP_AUDIT.md`.

### 2026-12-17 — Compact tablet band between 960px and 1199px

- Wrote the two Playwright cases first in `e2e/app.spec.ts` (`tablet-1024` at 1024x768,
  `tablet-1199` at 1199x900). The first run failed collection with a duplicate test
  title: a whole `for (const vp of TABLET_VIEWPORTS)` block had been pasted twice. The
  second copy was removed before the cases were trusted.
- `layout.css`: a `@media (min-width: 960px) and (max-width: 1199px)` band sets the
  in-flow sidebar to 212px and trims the topbar and page padding. The `959px` drawer
  rule is untouched, so the desktop navigation does not flicker between modes on a
  tablet rotation.
- `components.css`: the same band drops card, masthead, and skeleton padding one step
  and shortens the masthead to 132px. The grids keep their `auto-fit` reflow, so no
  column is removed at this width.
- Each case asserts the sidebar width (212px), the hidden `Menu` button, an enabled
  `Scan now` in the banner, and no horizontal overflow, plus an empty page-error list.
- Gates: build successful (28.46 kB CSS, 394.31 kB JS), 46 frontend tests across 6
  files, lint and typecheck silent, 10 of 10 e2e, `cargo fmt` clean. Recorded as Gate
  14 in `docs/UNSLOP_AUDIT.md`.

### 2026-12-17 — Wave D follow-up: loading skeleton

- Wrote `components/Skeleton.test.tsx` first (4 tests: one polite status plus `aria-busy` on
  the shell, every `.skeleton-block` hidden from assistive technology, the four-tile KPI and
  four-tier grids inside `.two-col-grid`, label rendered once), then `components/Skeleton.tsx`.
- The placeholder reuses the settled `kpi-grid` / `tier-grid` / `two-col-grid` classes instead
  of a parallel set, so a later gap or radius change cannot drift between loading and loaded.
- `App.tsx` now renders `<LoadingSkeleton label={t.app.loading} />` in the initial-load branch
  and drops the old single `role="status"` surface card.
- Added `--skeleton-base` / `--skeleton-sheen` to `:root` in `tokens.css`, derived from
  `--bg-elevated` and `--border-control`. `color-mix()` keeps a plain fallback declaration
  above it, so the sheen tint degrades instead of disappearing.
- Removed a duplicated skeleton rule block and a duplicated token block that a double write
  had left in `components.css` / `tokens.css`; a reduced-motion override that keeps a flat
  block replaces the global `0.01ms` animation rule for these elements only.
- Gates: 46 frontend tests across 6 files, lint and typecheck silent, build successful
  (2279 modules, 394.31 kB JS), 8 of 8 e2e, `cargo fmt` clean. Recorded as Gate 13 in
  `docs/UNSLOP_AUDIT.md`.

### 2026-12-17 — Wave D follow-up: toast confirmations

- Wrote `components/ToastStack.test.tsx` first (4 tests: empty stack, polite region and
  accessible dismiss name, auto-dismiss boundary at 4000 ms, timer independence for two
  toasts), then `components/ToastStack.tsx`.
- Wired `pushToast` into `handleScanNow` and `handleUpdateSettings` in `App.tsx`; both paths
  keep their existing error handling for failures and no longer write routine success into
  the `role="alert"` banner.
- Added `toastScanFinished` / `toastSettingsSaved` to `en.ts` and `de.ts` (ASCII transliteration
  kept in `de.ts`, no exclamation marks, i18n parity test still green).
- Styled `.toast-region` / `.toast` with existing tokens at `z-index: 110`, below the modal
  overlay so a dialog is never covered, plus a mobile rule that spans the viewport edge to edge.
- Added two `App.test.tsx` integration tests; the scan test scopes the button through
  `getByRole('banner')` because the overview masthead repeats the same action.
- Gates: 42 frontend tests across 5 files, lint and typecheck silent, build successful,
  8 of 8 e2e, `cargo fmt` clean. Recorded as Gate 12 in `docs/UNSLOP_AUDIT.md`.

### 2026-12-17 — Wave M brag-output: claims corrected and video rendered

- `brag-output/composition/Root.tsx` rewritten on the plain-CSS classes from
  `style.css`. Content is limited to verifiable facts: three live sources (Steam
  Store search, ITAD v2, GamerPower with its Steam filter), five registered adapters
  marked `Unsupported`, OS keyring vault, URL guard, SQLite WAL with atomic online
  backups, version 1.0.0.
- `index.tsx` import collision fixed (`Composition` from `remotion` vs. `Composition`
  from `./Root`), scripts got an explicit entry point.
- `package.json` pins `@remotion/cli`/`remotion` 4.0.550, react 19.3.1, `zod` 4.6.7;
  `pnpm-workspace.yaml` allows the esbuild build script; `.gitignore` excludes
  `node_modules/`, `out/`, `.remotion/`.
- Verified myself, not reported:
  - `pnpm typecheck` (`tsc --noEmit`) → exit 0, no output.
  - `pnpm render:still` → `out/brag-poster.png`, 107715 bytes, 1920x1080.
  - `pnpm render` → `out/brag-video.mp4`, 1067499 bytes; ffprobe reports
    `codec_name=h264`, `width=1920`, `height=1080`, `r_frame_rate=30/1`,
    `nb_frames=600`, `duration=20.000000`.
  - Three scene stills at frames 30, 150, 320 rendered and inspected visually.

### 2026-12-17 — Tracking-document correction

- `PROJECT_STATUS.md` rewritten: non-Steam stores are described as
  `Unsupported` skeletons with file:line evidence, not working integrations. The
  "51+ tests" claim replaced with the measured 99.
- `ROADMAP.md`: Milestone 16–18 marked `[~]`, Milestone 20 `[ ]`, with a section
  explaining why they stay open.
- `OPEN_TASKS.md` rewritten with the same status legend, plus two new concrete open
  items (GamerPower platform scope, `AuthorizedFeedProvider` configuration).
- `CHANGELOG.md`: removed a duplicated `### Changed` block, removed the "Vertical store
  integrations" claim, corrected the "Tailwind CSS" claim for v1.0.0, added a security
  entry for the Wave B results.
- Ran `cargo test --workspace`: 99 tests, 0 failed.
- Every gate below was run by me against the working tree at `c8e76be`, not reported by
  an agent.
  - `cargo deny check advisories licenses bans sources` → exit 0,
    `advisories ok, bans ok, licenses ok, sources ok`. Non-blocking only: three
    `license-not-encountered` notices (BSD-2-Clause, CC0-1.0, Unicode-DFS-2016) and
    `duplicate` version warnings (base64, cpufeatures, getrandom, syn, windows-*).
  - `pnpm --dir apps/desktop audit --audit-level=moderate` → exit 0,
    `No known vulnerabilities found`.
  - `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` → exit 0;
    the separate Tauri lockfile is in sync.
  - `gh run list --limit 5` → run `49932998673` on `c8e76be` (`main`) is `success`.
    The two `cancelled` entries are superseded push runs from the dependency-bump
    merges, not failures.
  - Cause of the repeated HTTP 400 in the security-review background task identified:
    it comes from the `plugin:github:github` MCP server (`Authorization header is badly
    formatted`), not from project code or CI. `gh` CLI access was used instead.
  - Findings from the security audit that I did not re-run myself are marked as
    subagent-reported and will be re-checked by hand in Wave T.

### 2026-12-17 — Wave A Reality Check

- Verified all five non-Steam store adapters are `Unsupported` stubs
  (`epic.rs:43,53,68`; `gog.rs`; `amazon.rs`; `itch.rs`; `indiegala.rs`).
- Verified GamerPower is Steam-only (`gamerpower.rs:89,215,226`).
- Verified Desktop, CLI, and Scheduler wire only four providers, none of them the
  universal adapters (`state.rs:53-59`, `commands.rs:146-159,183-186`).
- Verified `AuthorizedFeedProvider::new(Vec::new())` means the feed provider is skipped.
- Read `brag-output/`; confirmed no rendered media and unsupported integration claims.
- Wrote `docs/FEATURE_EVIDENCE_MATRIX.md`, `docs/PRODUCT_VISION.md`,
  `docs/AURORA_ROADMAP.md`, this log.

### 2026-12-17 - Settings giveaway e2e coverage (test-first)

- Wrote both Playwright cases before touching any product code. The first run failed
  collection with two `duplicate test title` errors, because an earlier edit had inserted the
  same two blocks twice. Removed the duplicate range and re-ran.
- `validates, adds, and removes giveaway feed URLs in settings` drives the URL field through
  a rejected `ftp` scheme, a rejected loopback address, an accepted public https feed, and
  removal. Asserts the disabled submit button, the inline `role="alert"`, the normalised list
  entry, and the cleared draft.
- `keeps at least one GamerPower platform enabled` proves the grid cannot be emptied:
  unchecking the last box leaves `steam` checked, because `normalizeGamerpowerPlatforms`
  falls back to `['steam']`.
- Gates: `pnpm test:e2e` 12 passed (8.9 s), `pnpm lint` 0, `pnpm typecheck` 0,
  `pnpm test` 46 passed across 6 files. No Rust change, so no cargo gate re-run.
- No production code changed, so every claim in this entry is about test coverage, not about
  a new feature.

### 2026-12-17 - Wave C — asset pipeline

- Wrote `tools/asset-check.mjs` first, then the pipeline it checks. The checker is
  dependency-free Node ESM and parses PNG IHDR, WebP (`VP8X` / `VP8 ` / `VP8L`) and ICO
  headers itself, so CI needs no extra install.
- `scripts/build_assets.py` was rewritten around three modes. The default encodes the icon
  matrix, `icon.ico`, the five Linux sizes, the banner, the onboarding art, the menu crop and
  the empty-state illustration from JPGs that stay outside the repo. `--report` rewrites
  `assets/manifest.json` (35 assets, 6014113 bytes) and `--social-card` crops
  `apps/desktop/public/og-image.png` at 1200x630 from the README banner. Every mode that needs
  the source reads `SFV_ASSET_SOURCE_DIR` and stops with a message naming the variable.
- The manifest freezes 35 assets by byte count, SHA-256 and dimensions (31 PNG, 3 WebP,
  1 ICO; spread over the Tauri icons 16, Linux icons 5, frontend assets 4, screenshots 4,
  UI art 3, brand 2, public 1). `apps/desktop/index.html` now points `og:image` at
  `/og-image.png` with matching width and height.
- CI runs `node tools/asset-check.mjs` right after the frontend build, next to
  `tools/palette-check.mjs`.
- Gates: `node tools/asset-check.mjs` 6 passed / 0 failed (manifest fidelity, 42 local image
  references, 49 local Markdown links, 4 imported frontend assets, 5 Tauri bundle icons,
  `og:image` path). `python -I scripts/build_assets.py --help` exits 0. `pnpm lint`,
  `pnpm typecheck` clean, `pnpm test` 46 passed across 6 files, `pnpm build` 2279 modules,
  and `pnpm test:e2e` 14 passed against the fresh `dist/`. `palette-check` stays at 8 themes /
  96 checks / 0 failures.
- No source artwork was deleted, moved or overwritten. No Rust code changed, so no cargo gate
  was re-run.

## Queued

- Correct `PROJECT_STATUS.md` and `ROADMAP.md` to stop calling Milestone 16–20 "live
  integrations".
- Add the rendered BRAG video and poster to the release assets once the render is
  committed and a version tag exists. The files currently live in `out/`, which is
  gitignored, and were not copied anywhere else.
- Decide whether distinct productive discovery for Epic/GOG/Amazon is feasible with
  public, authorized feeds; otherwise keep them `Unsupported` and say so in the UI.
