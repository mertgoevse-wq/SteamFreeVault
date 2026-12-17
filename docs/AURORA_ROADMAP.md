# Aurora Roadmap

Waves from the Project Aurora brief, mapped to the actual state of the working tree at
`c8e76be`. Status is updated at the end of each wave. A wave is `done` only when its
change is committed, pushed, and its gates have been run against the real tree.

| Wave | Scope | Status |
| --- | --- | --- |
| A | Reality Check: inventory of what exists vs. what is claimed | done |
| B | Security Recovery: audits, lockfile sync, CI truth | done |
| C | Asset pipeline (brand assets, screenshots) | pending |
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
- **Gates at the end of the wave**: `cargo fmt --all -- --check` clean,
  `cargo clippy --workspace --all-targets -- -D warnings` silent,
  `cargo test --workspace` 129 passed / 0 failed, `cargo test` in
  `apps/desktop/src-tauri` 2 passed, `pnpm lint` and `pnpm typecheck` clean,
  `pnpm test` 36 passed across 4 files, `pnpm build` successful, `pnpm test:e2e`
  8 passed.

Two items the brief lists under the UI wave are still open and are tracked in
`OPEN_TASKS.md`: a toast system (transient success feedback; today every non-fatal
message lands in the persistent error banner) and skeleton loaders (the initial load
renders a single `role="status"` card instead of shaped placeholders). Additional
responsive breakpoints beyond `959px` are also open.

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
- **Gates at the end of the wave**: `cargo fmt --all -- --check` clean,
  `cargo clippy --workspace --all-targets -- -D warnings` silent,
  `cargo test --workspace` 129 passed / 0 failed, `cargo test` in
  `apps/desktop/src-tauri` 2 passed, `pnpm lint` and `pnpm typecheck` clean,
  `pnpm test` 36 passed across 4 files, `pnpm build` successful, `pnpm test:e2e`
  8 passed.

Two items the brief lists under the UI wave are still open and are tracked in
`OPEN_TASKS.md`: a toast system (transient success feedback; today every non-fatal
message lands in the persistent error banner) and skeleton loaders (the initial load
renders a single `role="status"` card instead of shaped placeholders). Additional
responsive breakpoints beyond `959px` are also open.

## Wave M — brag-output correction (done)

The existing composition is preserved but its claims are replaced with the true state:
Steam discovery live, ITAD live, GamerPower live (Steam scope), other stores honest
skeletons. Version label corrected to the workspace value `1.0.0`. Existing files
were edited, not deleted.

The composition now runs on the plain CSS in `brag-output/composition/style.css`, with
no Tailwind dependency, and uses the real project tokens.

## Wave O — BRAG product video with FFprobe verification (done)

Rendered with the real Remotion toolchain and measured, not described:

- `pnpm --dir brag-output/composition typecheck` → exit 0.
- `pnpm --dir brag-output/composition render:still` → `out/brag-poster.png`,
  107715 bytes, 1920x1080.
- `pnpm --dir brag-output/composition render` → `out/brag-video.mp4`, 1067499 bytes.
  ffprobe: `codec_name=h264`, `width=1920`, `height=1080`, `r_frame_rate=30/1`,
  `nb_frames=600`, `duration=20.000000`.
- Scene stills at frames 30, 150, 320 were rendered and inspected.

`out/` is gitignored, so the media is not part of the commit; publishing it needs an
explicit release-asset step.

## Out of scope for this pass

- Live multi-store integrations require official store APIs and credentials. They are
  documented as `Unsupported` and are not faked.
- Automatic claiming remains disabled by policy.
