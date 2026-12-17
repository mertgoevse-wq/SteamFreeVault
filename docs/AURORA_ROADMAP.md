# Aurora Roadmap

Waves from the Project Aurora brief, mapped to the actual state of the working tree at
`c8e76be`. Status is updated at the end of each wave. A wave is `done` only when its
change is committed, pushed, and its gates have been run against the real tree.

| Wave | Scope | Status |
| --- | --- | --- |
| A | Reality Check: inventory of what exists vs. what is claimed | done |
| B | Security Recovery: audits, lockfile sync, CI truth | done |
| C | Asset pipeline (brand assets, screenshots) | done |
| D | Aurora UI: design tokens, 8 themes, sidebar, command palette, reduced motion | done |
| E | Vault Radar (discovery surface) | pending |
| F | DLC Guardian (base-game ownership checks) | pending |
| G | Vault Passport (portable library export/import) | pending |
| H | Game Cinema (media gallery) | pending |
| I | Claim Sentinel (claim state reconciliation) | pending |
| J | Smart Features (recommendations, dedup) | pending |
| K | Cross-platform build verification | pending |
| L | README suite (11 languages) | pending |
| M | brag-output correction + real render | done |
| N | Real screenshots | pending |
| O | BRAG product video with FFprobe verification | done |
| P | GitHub Pages website | pending |
| Q | Community files | pending |
| R | Unslop audit across code, UI, docs | pending |
| S | Performance measurement (100 / 1000 / 5000 / 10000 games) | pending |
| T | Quality gates | pending |
| U | Packaging / release | pending |

## Work landed before Wave C

Two items were finished before the asset pipeline, because later waves depend on them:

- Settings contract and configurable giveaway sources: `AppSettings::sanitized()` is the
  single validation path for the Tauri command, the CLI `config set` handler, and the
  React form; `feed_urls` and `gamerpower_platforms` drive `AuthorizedFeedProvider` and
  `GamerPowerProvider::with_platforms`. See `docs/UNSLOP_AUDIT.md`, Gate 8.
- Feed SSRF and DNS-rebinding hardening: lexical screening in
  `url_guard::validate_feed_url`, resolution-time screening in
  `sfv_providers::http::GuardedResolver`, redirect re-validation with a five-hop cap, and
  `https_only(true)`. See `docs/UNSLOP_AUDIT.md`, Gate 9.
- Follow-up SSRF gaps closed: the feed client calls `no_proxy()` so a configured
  `HTTPS_PROXY` cannot take over resolution and bypass `GuardedResolver`, and the IPv6
  classifier now denies everything outside `2000::/3` plus an `embedded_ipv4` pass over
  `::/96`, `64:ff9b::/96`, `64:ff9b:1::/48` and `2002::/16`. See `docs/UNSLOP_AUDIT.md`,
  Gate 10.

All of these are committed on `main`; the workspace suite measured 125 passing tests
when this section was written and 129 after Wave D.

## Wave A — Reality Check (done)

Findings, each backed by file and line in `docs/FEATURE_EVIDENCE_MATRIX.md`:

1. All five non-Steam `StoreAdapter`s (`epic`, `gog`, `amazon`, `itch`, `indiegala`)
   return `ProviderError::Unsupported` from all three trait methods. They are honest
   skeletons, not integrations.
2. GamerPower is live but filters to Steam only (`gamerpower.rs:89,215,226`).
3. No adapter is wired into a productive call path. Desktop (`state.rs:53-59`), CLI
   (`commands.rs:146-159`), and Scheduler all register only GamerPower, Steam, ITAD,
   and an unconfigured `AuthorizedFeedProvider`.
4. `brag-output/` contains no rendered media and makes integration claims the code
   does not support.

Consequence: `PROJECT_STATUS.md` and `ROADMAP.md` overstate Milestone 16–20. They are
corrected in this wave.

## Wave B — Security Recovery (done)

All four items were executed against the tree at `c8e76be`:

- `cargo deny check advisories licenses bans sources` → exit 0 (cargo-audit is not
  installed; `cargo deny` uses the same RustSec database). Only non-blocking
  `license-not-encountered` and `duplicate` notices.
- `pnpm --dir apps/desktop audit --audit-level=moderate` → `No known vulnerabilities found`.
- `cargo check --locked --manifest-path apps/desktop/src-tauri/Cargo.toml` → exit 0;
  the separate Tauri lockfile is in sync.
- `gh run list --limit 5` → CI run `49932998673` on `c8e76be` is green. The two
  `cancelled` runs are superseded dependency-bump pushes.
- The repeated HTTP 400 in the security-review background task is a broken
  `plugin:github:github` MCP credential, not a project defect; the `gh` CLI was used
  for the same checks.

The security-audit subagent additionally reported (not yet re-verified by me) that
Tauri capabilities stay least-privilege, `AUTO_CLAIM_UNSUPPORTED` is enforced at every
claim call site, all three URL openers pass `sfv_core::url_guard`, credentials live only
in the OS keyring or an in-memory headless vault, no process spawning exists, and
`ci.yml` / `release.yml` were not weakened. Each of these is re-checked by hand in
Wave T before it is cited as fact.

## Wave C — Asset pipeline (done)

The pipeline produces the shipped artwork and, more importantly, lets a build refuse to
pass when a referenced image is missing.

- **`scripts/build_assets.py`** has three modes. The default re-encodes the full matrix
  from the original JPGs: Tauri icon set (32/128/256/512 plus the Windows Store and macOS
  sizes), a 7-size `icon.ico`, 5 Linux icons, a 1600x900 banner, a 1280x720 onboarding
  still, a 1440x432 menu crop, and a 512x512 empty-state illustration. `--report` rewrites
  `assets/manifest.json`. `--social-card` crops 1200x630 out of
  `assets/brand/readme-banner.png` into `apps/desktop/public/og-image.png`.
- **Source artwork stays out of the repo.** The JPGs live outside the tree; anything that
  needs them reads `SFV_ASSET_SOURCE_DIR` and stops with a message naming the variable.
  `--report` and `--social-card` run on a fresh clone with no source directory.
- **`assets/manifest.json`** freezes 35 assets: path, bytes, SHA-256, width, height,
  6014113 bytes in total. Distribution: 16 under `apps/desktop/src-tauri/icons`, 5 under
  `packaging/linux/icons`, 4 under `apps/desktop/src/assets`, 4 under
  `assets/screenshots`, 3 under `assets/ui`, 2 under `assets/brand`, 1 under
  `apps/desktop/public`.
- **`tools/asset-check.mjs`** is dependency-free Node ESM and parses PNG, WebP and ICO
  headers itself. Six checks: manifest fidelity, 42 local image references in docs and
  i18n, 49 local Markdown links, 4 imported frontend assets, 5 Tauri bundle icons, and
  `og:image` resolving through `apps/desktop/public`.
- **`apps/desktop/index.html`** now serves a real social card: `og:image` points at
  `/og-image.png` with `og:image:width` 1200, `og:image:height` 630, `og:title` and
  `og:type`.
- **CI** runs `node tools/asset-check.mjs` and `node tools/palette-check.mjs` after the
  frontend build, so a broken image reference or a contrast regression fails the job
  instead of shipping.
- **Gates**: `node tools/asset-check.mjs` 6 passed / 0 failed,
  `python -I scripts/build_assets.py --help` exit 0, `pnpm lint` and `pnpm typecheck`
  clean, `pnpm test` 46 passed across 6 files, `pnpm build` successful,
  `pnpm test:e2e` 14 passed, `node tools/palette-check.mjs` 8 themes / 96 checks /
  0 failures. Recorded in `docs/UNSLOP_AUDIT.md`, Gate 17.

Wave N stays separate: the manifest lists the screenshots that already exist, it does not
produce new ones.

## Wave D — Aurora UI (done)

Delivered against the real tree; every number below was measured, not estimated:

- **Design tokens**: `apps/desktop/src/styles/tokens.css` defines one variable set per
  palette (surfaces, tints, hairlines, text tiers, accent trio, status colours, modal
  shadow, radii, spacing, motion). No Tailwind; components only read tokens.
- **Eight palettes plus a system preference**: `dark`, `light`, `midnight`, `forest`,
  `ember`, `slate`, `sand`, `nightshade` are selectable in Settings, and `system`
  resolves through `resolveDocumentTheme` in `App.tsx` with a `matchMedia` listener.
  The set is duplicated nowhere: `SUPPORTED_THEMES` in `crates/sfv-core/src/domain.rs`
  is the validation source for `AppSettings::sanitized()` and the CLI `config set`
  handler.
- **Contrast**: `node tools/palette-check.mjs` reports
  `8 themes, 96 contrast checks, 0 failure(s)` (WCAG 4.5:1 for every required token
  pair per palette). Measured values are recorded in `docs/DESIGN_SYSTEM.md`.
- **Sidebar and navigation**: collapsible desktop sidebar with collapse toggle, counts
  for queue and free-to-keep, and a mobile drawer below the `959px` breakpoint.
- **Command palette**: `apps/desktop/src/components/CommandPalette.tsx` with the
  shortcut logic in `apps/desktop/src/lib/keyboard.ts`, covered by
  `lib/keyboard.test.ts` and four view tests (Ctrl+K open, filter, Enter navigation,
  Escape close, arrow selection).
- **Reduced motion**: `apps/desktop/src/styles/base.css` disables transitions and
  animations under `prefers-reduced-motion: reduce`.
- **Toast confirmations** (follow-up commit): `components/ToastStack.tsx` renders a
  bounded stack inside a `role="status"` / `aria-live="polite"` region. Each toast owns
  its timer, so adding a second toast does not restart the first countdown. `App.tsx`
  pushes one after a finished scan (`t.app.toastScanFinished`) and after a saved
  setting (`t.app.toastSettingsSaved`), which keeps routine success out of the
  persistent `role="alert"` banner. Covered by `components/ToastStack.test.tsx`
  (4 tests) and two integration tests in `App.test.tsx`.
- **Loading skeleton** (follow-up commit): `components/Skeleton.tsx` paints the masthead,
  tier card, four KPI tiles, and the two-column panel row through the same grid classes the
  loaded overview uses, so nothing reflows when data arrives. One polite `role="status"` with
  the localised label, `aria-busy` on the shell, `aria-hidden` on every shape, and the sheen
  suppressed under `prefers-reduced-motion`. Covered by `components/Skeleton.test.tsx`
  (4 tests).
- **Compact tablet band** (follow-up commit): `layout.css` narrows the in-flow sidebar to
  212px between `960px` and `1199px` and reduces topbar and page padding; `components.css`
  drops card and masthead padding one step and shortens the masthead to 132px. The grids
  keep their `auto-fit` reflow, so no column is removed and the `959px` drawer rule is
  untouched. Covered by two Playwright viewport cases in `e2e/app.spec.ts`.
- **Settings giveaway e2e coverage** (follow-up commit): two Playwright cases in
  `e2e/app.spec.ts` close the remaining UI-selection gap of the settings form. The feed case
  walks the URL field through a rejected `ftp` scheme, a rejected loopback address, an
  accepted public https feed, and removal, asserting the disabled button, the inline
  `role="alert"` hint, the normalised list entry, and the cleared draft. The platform case
  proves unchecking the last checkbox leaves `steam` enabled, because
  `normalizeGamerpowerPlatforms` refuses an empty set. Both run on the existing harness
  fixture; no production mock data was added.
- **Gates at the end of the wave**: `cargo fmt --all -- --check` clean,
  `cargo clippy --workspace --all-targets -- -D warnings` silent,
  `cargo test --workspace` 129 passed / 0 failed, `cargo test` in
  `apps/desktop/src-tauri` 2 passed, `pnpm lint` and `pnpm typecheck` clean,
  `pnpm test` 46 passed across 6 files, `pnpm build` successful, `pnpm test:e2e`
  14 passed.
- **Widened canvas above `1440px`** (follow-up commit): the reading-column cap relaxes to
  `1800px` and centres with `margin-inline: auto`, so a 2560px display gets symmetrical
  side margins instead of one dead strip. The extra width goes into horizontal page
  padding (`--space-8`), card and masthead padding (`--space-6`), and a taller 176px
  masthead; the `auto-fit` grids still decide the column count. Two Playwright cases
  (1920x1080 and 2560x1440) assert the widened band, symmetric margins within 2px, and
  no horizontal overflow. The new cases failed first with `Expected: > 1440` /
  `Received: 1440`, which is the recorded defect, and the suite is 14 passing.

The widened-canvas band closes the last open layout item of this wave.

