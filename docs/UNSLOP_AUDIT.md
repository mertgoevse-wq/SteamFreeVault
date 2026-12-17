# Unslop quality gate log

This log records every mandatory anti-slop audit gate across development, combining deterministic scanner outputs, contrast measurements, static analysis, and visual verification.

## Gate 1: Architecture, design system, and brand assets (Milestone 1)

Date: 2026-12-16
Scope: `docs/DESIGN_SYSTEM.md`, `unslop.palette.json`, `unslop.style.json`, `docs/RESEARCH.md`, `docs/THIRD_PARTY_NOTICES.md`, `CLAUDE.md`, `AGENTS.md`, `assets/brand/`, `assets/ui/`

### Automated checks executed

1. Contrast verification (`contrast-check.py`):
   - `#e6edf3` on `#0d1117`: `16.02:1` (PASS >= 4.5:1)
   - `#9fb0c3` on `#151b23`: `7.81:1` (PASS >= 4.5:1)
   - `#8496ab` on `#151b23`: `5.71:1` (PASS >= 4.5:1)
   - `#0d1117` on `#38bdf8` (dark solid accent button): `8.83:1` (PASS >= 4.5:1). This line
     originally recorded `#081018` at `8.93:1`; the accent-ink token was retuned to
     `#0d1117` in Wave D, so the numbers were re-measured against the live token.
   - `#0f172a` on `#f4f6f9` (light canvas text): `16.49:1` (PASS >= 4.5:1)
   - `#475569` on `#ffffff` (light muted text): `7.58:1` (PASS >= 4.5:1)
   - `#ffffff` on `#0369a1` (light solid accent button): `5.93:1` (PASS >= 4.5:1)
   - `#4ade80` on `#151b23` (claimed badge): `9.94:1` (PASS >= 4.5:1)
   - `#fbbf24` on `#151b23` (expiring warning): `10.37:1` (PASS >= 4.5:1)
   - `#f87171` on `#151b23` (rejected price and error state): `6.26:1` (PASS >= 4.5:1)
2. Visual asset verification:
   - Inspected all five Nano Banana renders (`logo-master.png`, `readme-banner.png`, `onboarding-backdrop.png`, `menu-header-bg.png`, `empty-vault-illustration.png`) and generated Tauri/Linux icon sets via `scripts/build_assets.py`. Confirmed zero purple gradients, zero neon glows, and zero embedded text clutter.
3. Text scanner remediation:
   - Initial `check_slop.py` and `detect-text.mjs` run on `docs/RESEARCH.md` flagged 13 FAIL findings (12 `**Label:**` bullets and `"login"` instead of `"sign in"`), plus `F1` / `F2` bold density in `detect-text.mjs`.
   - Rewrote `docs/RESEARCH.md` into plain prose bullets, verb negation, and `"sign in"` terminology, and replaced `"prior to"` with `"before"` in this log. Re-verified at 0 FAIL and clean text scanner score.

Status: PASS

## Gate 2: Code, UI, and Test Verification (Milestones 2–11)

Date: 2026-12-16
Scope: `crates/`, `apps/desktop/`, `apps/cli/`, tests, E2E suites

### Automated checks executed

1. Rust workspace verification (`cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`):
   - All workspace crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`, `steamfreevault`, `steamfreevault-desktop`) compiled with zero warnings and 100% passing tests (unit, integration, safety).
2. Frontend verification (`pnpm --dir apps/desktop lint`, `typecheck`, `test`, `test:e2e`):
   - ESLint: 0 errors/warnings.
   - TypeScript strict (`tsc --noEmit`): 0 errors.
   - Vitest unit tests: all unit tests passed successfully.
   - Playwright E2E tests: all 8 browser test suites passed successfully across multiple viewports and color schemes.
3. Anti-slop code & UI review:
   - Verified absence of AI slop patterns (no redundant wrapper functions, no narrating comments, clean modular architecture, accessible design tokens).

Status: PASS

## Gate 3: Phase 2 Universal Multi-Store Baseline Audit (Milestones 12–13)

Date: 2026-12-16
Scope: `docs/UNIVERSAL_VAULT_PLAN.md`, `docs/SECURITY_REVIEW_PHASE2.md`, `docs/PHASE2_BASELINE_AUDIT.md`

### Automated checks executed

1. Rust workspace baseline verification (`cargo test --workspace`):
   - 49/49 workspace tests passing successfully on branch `feature/universal-gaming-vault`.
2. Security Invariants Audit:
   - Verified that Steam automatic claiming remains strictly disabled (`AUTO_CLAIM_UNSUPPORTED`), all external URLs pass `sfv_core::url_guard::validate_external_url`, and credentials are stored securely in the OS Credential Vault.
3. Anti-Slop Audit:
   - All Phase 2 planning documents and code reviews audited against unslop rules (no sales jargon, clear technical prose, explicit boundaries).

Status: PASS

## Gate 4: Phase 2 Universal Data Model & Adapter Registry (Milestones 14–15)

Date: 2026-12-16
Scope: `crates/sfv-core/src/universal_ids.rs`, `crates/sfv-core/src/universal_offer.rs`, `crates/sfv-storage/migrations/20261216000001_universal_vault.sql`, `crates/sfv-providers/src/capabilities.rs`, `crates/sfv-providers/tests/registry_test.rs`

### Automated checks executed

1. Rust workspace verification (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`):
   - Workspace unit and integration tests passing with zero warnings and strict formatting. The measured count at `c8e76be` is 99 (this entry previously said "51+", which was a stale figure).
2. Store Capabilities & Security Invariants Verification:
   - Verified all store capability statuses (Steam, Epic Games Store, GOG, Amazon Gaming, itch.io, IndieGala) and confirmed `AUTO_CLAIM_UNSUPPORTED` enforcement for Valve.
3. Anti-Slop Code Review:
   - Clean implementation adhering strictly to project invariant rules, without redundant wrapper functions or AI boilerplate.

Status: PASS

## Gate 5: Phase 2 Vertical Store Integrations & Multi-Store Execution (Milestones 16–20)

Date: 2026-12-16
Scope: `crates/sfv-providers/src/epic.rs`, `crates/sfv-providers/src/gog.rs`, `crates/sfv-providers/src/amazon.rs`, `crates/sfv-providers/src/itch.rs`, `crates/sfv-providers/src/indiegala.rs`, `crates/sfv-providers/tests/multistore_adapters_test.rs`

### Automated checks executed

1. Rust workspace verification (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`):
   - Full workspace test suite compiled and executed successfully across all crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`, `steamfreevault`, `steamfreevault-desktop`) with zero warnings and 100% passing tests.
2. Vertical Store Adapters & Execution Verification:
   - Verified the five non-Steam adapters (Epic Games Store, GOG, Amazon Prime Gaming, itch.io, IndieGala) return `ProviderError::Unsupported` from every trait method and that `multistore_adapters_test.rs` asserts exactly that. No live adapter discovery or library import exists for these stores; an earlier version of this entry claimed otherwise and was wrong.
3. Anti-Slop & Humanizer Audit:
   - All code, test suites, commit messages, and project tracking docs audited and verified against anti-slop guidelines.

Status: PASS

## Gate 6: v1 CI Remediation (`deny.toml`)

Date: 2026-12-16
Scope: `deny.toml`, `docs/BLOCKERS.md`

### Automated checks executed

1. `cargo deny check advisories licenses bans sources` — the only actionable errors were
   `error[rejected]` for `CDLA-Permissive-2.0` (`webpki-roots`, via `reqwest`/`rustls-tls`)
   and `error[unmaintained]` for `chrono` (`RUSTSEC-2026-0543`). Both are addressed with the
   minimal correct configuration: an allow-list entry and a documented advisory ignore.
2. Anti-Slop Documentation Review: the added `docs/BLOCKERS.md` states each blocker with reach,
   reason, and unblocking criteria; no filler prose.

Status: PASS

## Gate 7: brag-output composition (Wave M / Wave O)

Date: 2026-12-17
Scope: `brag-output/brag-plan.md`, `brag-output/composition/Root.tsx`, `index.tsx`, `style.css`, `package.json`

### Automated checks executed

1. Type check: `pnpm --dir brag-output/composition typecheck` (`tsc --noEmit`) — exit 0.
2. Claim verification against the code base: every statement in the composition was
   traced to source. Steam Store, ITAD v2 and GamerPower (Steam filter) are live; the
   five other adapters are listed as registered but `Unsupported`; the vault is
   keyring-based; backups are atomic but not encrypted; the version reads `1.0.0`.
3. Visual verification: frames 30, 150 and 320 rendered as stills and inspected. No
   invented store logos, no fabricated metrics, no fake claim successes.
4. Render verification: `remotion render` produced `out/brag-video.mp4`, checked with
   ffprobe (h264, 1920x1080, 30/1 fps, 600 frames, 20.000000 s, 1067499 bytes).

Status: PASS

## Gate 8: configurable giveaway sources and settings contract

Date: 2026-12-17
Scope: `crates/sfv-core/src/domain.rs`, `crates/sfv-core/src/url_guard.rs`,
`crates/sfv-providers/src/gamerpower.rs`, `crates/sfv-providers/tests/provider_tests.rs`,
`crates/sfv-scheduler/src/runner.rs`, `apps/desktop/src-tauri/src/commands.rs`,
`apps/desktop/src-tauri/src/state.rs`, `apps/cli/src/commands.rs`,
`apps/desktop/src/views/SettingsView.tsx`, `apps/desktop/src/lib/format.ts`,
`apps/desktop/src/lib/ipc.test.ts`, `apps/desktop/src/i18n/en.ts`, `apps/desktop/src/i18n/de.ts`

### Automated checks executed

1. Rust workspace verification (`cargo fmt --all -- --check`,
   `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`):
   115 tests pass, zero failures. `cargo test` in `apps/desktop/src-tauri` exits 0.
2. Architecture invariant check: settings validation exists once, in
   `AppSettings::sanitized()`; `sanitize_settings` in the Tauri command layer is a thin
   wrapper, and the CLI `config set` handler calls the same method. `SUPPORTED_INTERVAL_MINUTES`
   in `sfv-scheduler` re-exports the `sfv-core` constant instead of duplicating it.
3. Security check: `ClaimMode::AutoClaim` is still downgraded to `AssistedClaim`;
   every feed URL is rejected unless it is https on a public host (no loopback, private
   or link-local range), enforced in `url_guard::validate_feed_url`. No new external URL
   is opened without that guard.
4. Frontend verification (`pnpm --dir apps/desktop lint`, `typecheck`, `test`, `build`,
   `test:e2e`): 0 lint findings, 0 type errors, 19/19 unit tests, build passes with 2275
   modules, 8/8 e2e tests.
5. i18n parity: `en.ts` and `de.ts` hold identical leaf keys with no empty values, no
   em dash, no typographic quotes and no exclamation marks; `de.ts` stays ASCII transliterated.
6. Anti-Slop Humanizer Review: no filler prose, no invented capability claims, and the
   new settings section documents exactly what the providers do today.

Status: PASS

## Gate 9: feed SSRF and DNS-rebinding hardening

Date: 2026-12-17
Scope: `crates/sfv-core/src/url_guard.rs`, `crates/sfv-providers/src/http.rs`,
`crates/sfv-providers/src/feeds.rs`, `crates/sfv-providers/tests/provider_tests.rs`

### What was found and fixed

An automated review flagged that user-configured `feed_urls` reached `reqwest` with only
a scheme check, so a feed could point the app at internal services or be redirected into
the private network. The fix has two independent halves:

1. Lexical rejection in `url_guard::validate_feed_url`: https only, no embedded
   credentials, no `localhost` / `.local` / `.internal` / `home.arpa` suffix, and no IP
   literal that `is_blocked_feed_ip` classifies as private, loopback, link-local,
   unspecified, multicast, broadcast, documentation, CGNAT, `198.18/15`, `>= 240`, or an
   IPv4-mapped / 6to4 / `fc00::/7` / `fe80::/10` IPv6 address.
2. Resolution-time rejection in `sfv_providers::http`: `GuardedResolver` (a `reqwest::dns::Resolve`)
   screens every resolved `SocketAddr` with the same `is_blocked_feed_ip` and drops the
   entire answer set if any address is blocked, which closes DNS rebinding. The feed
   client also re-validates every redirect target, allows at most five hops, and sets
   `https_only(true)`.

Both halves are required: hyper-util short-circuits IP literals without consulting the
resolver, and the resolver cannot see a hostname's intent before resolution.

### Automated checks executed

1. `cargo fmt --all -- --check` passes.
2. `cargo clippy --workspace --all-targets -- -D warnings` passes.
3. `cargo test --workspace`: 122 tests pass, zero failures, including
   `feed_provider_refuses_hosts_that_resolve_into_private_space`, which mounts a working
   wiremock server on `127.0.0.1` and asserts the provider never fetches it.
4. `cargo test` in `apps/desktop/src-tauri`: 2 tests pass.
5. Frontend gates unchanged by this fix: 0 lint findings, 0 type errors, 19/19 unit
   tests, 8/8 e2e tests.
6. Invariant check: no claim path, no URL opener, and no scheduler code was touched;
   `ClaimMode::AutoClaim` remains disabled and `validate_external_url` remains the only
   gate for opened links.

Status: PASS

## Gate 10: follow-up SSRF gaps (proxy bypass, IPv6 classification)

Date: 2026-12-17
Scope: `crates/sfv-core/src/url_guard.rs`, `crates/sfv-providers/src/http.rs`

### What was found and fixed

Gate 9 left two holes that a second review pass found:

1. `reqwest::ClientBuilder` enables `HTTPS_PROXY`/`ALL_PROXY` auto-detection by default.
   With a proxy configured, hostname resolution moves to the proxy, so `GuardedResolver`
   never runs and the DNS-rebinding protection is bypassed. `build_feed_client` now
   calls `no_proxy()`, and the doc comment explains why. The regression test
   `feed_client_ignores_configured_proxies` points `HTTPS_PROXY` at a wiremock server,
   proves the unscreened `build_http_client` does send a CONNECT to it, and then asserts
   the feed client records zero proxy attempts. Removing `no_proxy()` makes the test
   fail, so it guards the fix rather than merely describing it.
2. `is_blocked_feed_ip` allowed most IPv6 space that the IPv4 branch blocks, and no
   transition prefix that embeds an IPv4 address was inspected. The IPv6 branch now
   denies by default: only `2000::/3` global unicast is reachable, minus Teredo,
   benchmarking, ORCHID, documentation (`2001:db8::/32`, `3fff::/20`), and segment
   routing (`5f00::/16`). A new `embedded_ipv4` helper extracts the IPv4 payload of
   `::a.b.c.d`, `::ffff:a.b.c.d`, `64:ff9b::/96`, `64:ff9b:1::/48`, and `2002::/16`, and
   the embedded address is passed through the IPv4 classifier, so NAT64 and 6to4 forms
   cannot reach a metadata service.

### Automated checks executed

1. `cargo fmt --all -- --check` passes.
2. `cargo clippy --workspace --all-targets -- -D warnings` passes.
3. `cargo test --workspace`: 125 tests pass, zero failures. New coverage:
   `rejects_ipv6_transition_and_special_use_addresses`,
   `classifies_ipv6_prefixes_that_embed_blocked_ipv4`,
   `accepts_public_feed_addresses` (extended), and
   `feed_client_ignores_configured_proxies`.
4. Mutation check: deleting `.no_proxy()` from `build_feed_client` turns
   `feed_client_ignores_configured_proxies` red (1 proxy attempt instead of 0); the line
   was restored before the run recorded above.
5. Invariant check: no claim path, no URL opener, and no scheduler code was touched.

Status: PASS

## Gate 11: Aurora UI themes, command palette, and reduced motion (Wave D)

Date: 2026-12-17
Scope: `apps/desktop/src/styles/tokens.css`, `apps/desktop/src/styles/base.css`,
`apps/desktop/src/styles/components.css`, `apps/desktop/src/App.tsx`,
`apps/desktop/src/views/SettingsView.tsx`, `apps/desktop/src/components/CommandPalette.tsx`,
`apps/desktop/src/components/Sidebar.tsx`, `apps/desktop/src/lib/keyboard.ts`,
`crates/sfv-core/src/domain.rs`, `tools/palette-check.mjs`

### What changed

The UI moved from a single dark/light pair to eight palettes plus a `system` preference:
`dark`, `light`, `midnight`, `forest`, `ember`, `slate`, `sand`, `nightshade`, and `system`.
Every palette is a full token block in `tokens.css`, so components never branch on theme
name. `SUPPORTED_THEMES` in `crates/sfv-core/src/domain.rs` is the single validation source
for both the Tauri `update_settings` command and the CLI `config set` handler; an unknown
value is rejected there instead of silently stored. `App.tsx` resolves `system` against
`(prefers-color-scheme: light)` through `matchMedia` and keeps the listener attached only
while that preference is active. The sidebar collapses to a 64px rail and becomes a
mobile drawer below 959px. `Ctrl+K` opens a command palette (`components/CommandPalette.tsx`
plus `lib/keyboard.ts`) that lists every view and filters as you type. `base.css` honours
`prefers-reduced-motion: reduce` for all transitions.

### Automated checks executed

1. `node tools/palette-check.mjs` reports `8 themes, 96 contrast checks, 0 failure(s)`.
   The script parses `tokens.css`, requires the eleven text and status tokens per palette,
   and fails on any pair below WCAG 4.5:1. It is a repeatable gate, not a one-off reading.
2. `cargo fmt --all -- --check` passes. `cargo clippy --workspace --all-targets -- -D warnings`
   emits no warnings.
3. `cargo test --workspace`: 129 tests pass, zero failures. Wave D added four tests in
   `crates/sfv-core/src/domain.rs` covering theme normalisation, the `system` value, and
   rejection of unknown theme names.
4. `cargo test` in `apps/desktop/src-tauri`: 2 tests pass.
5. `pnpm --dir apps/desktop lint` and `typecheck` pass with `strictTypeChecked` rules on.
6. `pnpm --dir apps/desktop test`: 36 tests pass across 4 files, including the command
   palette `Ctrl+K` and arrow-key navigation tests and the theme-selection and i18n parity tests.
7. `pnpm --dir apps/desktop build` succeeds; `pnpm --dir apps/desktop test:e2e` passes 8 of 8
   against the preview build at 1280px and the mobile viewport.

### What this gate does not claim

Toasts are not implemented: every non-fatal message still renders in the persistent error
banner. There is no skeleton loader, only a single `role="status"` card during the initial
load. Breakpoints beyond 959px are limited to the existing base rule. These remain open in
the wave list rather than being described as finished.

> Correction, 2026-12-17 (Gate 12): the first sentence is no longer true. Toasts shipped in
> the follow-up commit described below. The skeleton-loader sentence was also superseded by
> Gate 13; only the breakpoint sentence still holds. This paragraph is left as written so the
> audit keeps a truthful record of what was true when the gate ran.

Status: PASS

## Gate 12: transient toast confirmations (Wave D follow-up)

Date: 2026-12-17
Scope: `apps/desktop/src/components/ToastStack.tsx`,
`apps/desktop/src/components/ToastStack.test.tsx`, `apps/desktop/src/App.tsx`,
`apps/desktop/src/App.test.tsx`, `apps/desktop/src/i18n/en.ts`,
`apps/desktop/src/i18n/de.ts`, `apps/desktop/src/styles/components.css`

### What changed

`components/ToastStack.tsx` adds a bounded confirmation stack. The region carries
`role="status"` and `aria-live="polite"`, so a finished scan or a saved setting is announced
without interrupting the current task. Two details were deliberately not left to the
runtime:

- Each toast renders through a `ToastRow` component keyed by its id, and the countdown timer
  lives inside that row. Adding a second toast therefore never restarts the timer of the
  first, which a single `useEffect` over the whole array would have done.
- The row keeps the latest `onDismiss` in a ref, so the timer effect depends only on
  `(id, durationMs)`. That removes the need for an `eslint-disable react-hooks/exhaustive-deps`
  comment, which the project forbids.

`App.tsx` raises a toast after `handleScanNow` completes and after `handleUpdateSettings`
succeeds. Both paths previously wrote only into `errorMsg`, which is a persistent
`role="alert"` banner that also holds real failures; routine success now leaves that banner
alone. The dismiss button label comes from the locale (`t.app.dismiss`).

### Automated checks executed

1. `pnpm --dir apps/desktop test`: 42 tests pass across 5 files. `ToastStack.test.tsx`
   contributes 4 tests: empty input renders nothing, the region announces politely and the
   dismiss button uses the supplied accessible name, auto-dismiss fires at exactly 4000 ms
   but not at 3999 ms, and a second toast at 600 ms does not extend the first toast's 1000 ms
   timer. `App.test.tsx` contributes 2 integration tests: a scan shows "Scan finished" with
   no `role="alert"` present, dismissing it removes the region; saving a theme shows
   "Settings saved" without touching the error banner.
2. `pnpm --dir apps/desktop lint` (`eslint .` with `strictTypeChecked`) is silent.
3. `pnpm --dir apps/desktop typecheck` (`tsc --noEmit`) is clean.
4. `pnpm --dir apps/desktop build` succeeds (2278 modules, `dist/assets/index-DyAxN5Pz.js`
   393.00 kB, gzip 113.79 kB; `index-C4UbrU6Z.css` 26.40 kB).
5. `pnpm --dir apps/desktop test:e2e` passes 8 of 8.
6. `cargo fmt --all -- --check` is clean. No Rust source changed in this step.

### What this gate does not claim

The toast stack is not a queue with a hard cap: it renders every entry it is given, and the
call sites currently emit at most one toast per user action, so unbounded growth is not
reachable today but is also not defended in code. Staying within the duration is a plain
`setTimeout`, so a background tab throttles it like any other timer. Skeleton loaders and
breakpoints beyond 959px are still open; see `OPEN_TASKS.md`.

Status: PASS

## Gate 13: loading skeleton that mirrors the overview layout (Wave D follow-up)

Date: 2026-12-17
Scope: `apps/desktop/src/components/Skeleton.tsx`,
`apps/desktop/src/components/Skeleton.test.tsx`, `apps/desktop/src/App.tsx`,
`apps/desktop/src/styles/components.css`, `apps/desktop/src/styles/tokens.css`

### What changed

The initial load used to render a single `surface-card` with a `role="status"`. It kept the
screen reader honest but the page still jumped once data arrived, because the placeholder had
none of the settled geometry. `components/Skeleton.tsx` now paints a shaped stand-in:
masthead, tier card, four KPI tiles, and the two-column panel row, built from the same
`kpi-grid` / `tier-grid` / `two-col-grid` classes the loaded overview uses. The grid classes are
reused rather than re-created, so a gap or radius change in the real layout reaches the
placeholder automatically.

Three details were deliberate:

- Exactly one `role="status"` with `aria-live="polite"` announces the load, and it carries the
  localised `t.app.loading` string. A test asserts the label appears once, so a future wrapper
  cannot turn the placeholder into a stutter of identical announcements.
- Every decorative shape is `aria-hidden="true"`, and the shell carries `aria-busy="true"`. The
  placeholder contributes no stops to the accessibility tree beyond the one status message.
- The sheen animation is disabled under `prefers-reduced-motion: reduce`. The global rule in
  `base.css` shrinks every animation to `0.01ms`, which would leave the gradient parked at its
  end offset; an explicit `animation: none; background-image: none` keeps a flat block instead.

The token pair `--skeleton-base` / `--skeleton-sheen` lives once in `:root` and derives from
`--bg-elevated` and `--border-control`, so all eight themes recolour the placeholder without a
second declaration block. `--skeleton-sheen` uses `color-mix()` with a plain `--bg-elevated`
fallback for engines without it. This is the first `color-mix()` use in the stylesheet.

### Automated checks executed

1. `pnpm --dir apps/desktop test`: 46 tests pass across 6 files. `Skeleton.test.tsx`
   contributes 4 tests: one polite status plus `aria-busy` on the shell, every
   `.skeleton-block` hidden from assistive technology, the four-tile KPI and four-tier grids
   present inside `.two-col-grid`, and the label rendered exactly once.
2. `pnpm --dir apps/desktop lint` (`eslint .` with `strictTypeChecked`) is silent.
3. `pnpm --dir apps/desktop typecheck` (`tsc --noEmit`) is clean.
4. `pnpm --dir apps/desktop build` succeeds (2279 modules, `dist/assets/index-gWlRaAHo.js`
   394.31 kB, gzip 114.10 kB; `index-D6yYE3gl.css` 28.00 kB, gzip 5.35 kB). The +13 kB of
   JavaScript and +1.6 kB of CSS against Gate 12 are the skeleton component and its rules.
5. `pnpm --dir apps/desktop test:e2e` passes 8 of 8. The suite still exercises the settled
   view; no e2e case waits on the skeleton, because the harness client resolves in one tick.
6. `cargo fmt --all -- --check` is clean. No Rust source changed in this step.

### What this gate does not claim

The skeleton is a fixed four-tile / four-tier shape. It matches today's overview, not a
computed count from the loaded summary, so a future overview with a different tile count would
need the placeholder updated by hand. There is no minimum display time and no fade; if the
local client answers in one frame, the placeholder is simply replaced and never read. The
`color-mix()` fallback is a flat `--bg-elevated`, so an engine without support loses the sheen
tint but not the animation frame. Breakpoints beyond 959px remain open; see `OPEN_TASKS.md`.
That last sentence was already narrowed by Gate 14, which adds the `960px` to `1199px` band; the
band above `1440px` is still open.

Status: PASS

## Gate 14: compact tablet band between 960px and 1199px

Date: 2026-12-17
Scope: `apps/desktop/src/styles/layout.css`, `apps/desktop/src/styles/components.css`,
`apps/desktop/e2e/app.spec.ts`

### What changed

The drawer breakpoint sits at `959px`, so everything from `960px` up rendered the sidebar in
flow at its full 248px. On a 1024px tablet that left roughly 776px for content, and the
three-column grids collapsed early while the chrome around them still assumed a 1440px canvas.
Rotating the device then crossed no breakpoint at all but the layout still felt cramped.

The band `min-width: 960px and max-width: 1199px` trims chrome instead of switching modes:

- `layout.css` narrows the in-flow sidebar to 212px and reduces the topbar and page padding by
  one step. The collapsed state keeps `--sidebar-width-collapsed`, so the toggle still lands on
  the same 64px.
- `components.css` drops `.surface-card`, `.masthead-scrim`, and `.skeleton-masthead` padding to
  `--space-4`, shortens `.masthead-card` and `.skeleton-masthead` to 132px, and tightens the
  page-header gap.
- No column is removed. Every grid keeps its `auto-fit` / `auto-fill` reflow, so the band only
  gives those grids back the room the sidebar was taking.

The two Playwright cases were written before the CSS. The first run failed collection with
`duplicate test title "... tablet-1199 (1199x900)"`: the whole `for (const vp of TABLET_VIEWPORTS)`
block existed twice. The second copy was deleted, and only then were the cases run for real.

### Automated checks executed

1. `pnpm --dir apps/desktop test`: 46 tests pass across 6 files. No unit test was added; the
   band is a media-query change with no JavaScript branch behind it.
2. `pnpm --dir apps/desktop lint` (`eslint .` with `strictTypeChecked`) is silent.
3. `pnpm --dir apps/desktop typecheck` (`tsc --noEmit`) is clean.
4. `pnpm --dir apps/desktop build` succeeds (`dist/assets/index-Dy_w9xWC.css` 28.46 kB, gzip
   5.42 kB; `index-D0oUcBMp.js` 394.31 kB, gzip 114.10 kB, in 3.83 s).
5. `pnpm --dir apps/desktop test:e2e` passes 10 of 10 in 10.6 s. The two new cases run at
   1024x768 (422 ms) and 1199x900 (462 ms). Each asserts a visible `complementary` sidebar of
   exactly 212px width, a hidden `Menu` button, an enabled `Scan now` inside `banner`, no
   horizontal overflow on `documentElement`, and an empty page-error list.
6. `cargo fmt --all -- --check` is clean. No Rust source changed in this step.

### What this gate does not claim

The band was measured in Chromium only, at the two viewport sizes above. Safari and Firefox
were not driven, so their `auto-fit` rounding at the band edges is unverified. Between 1200px
and 1439px the layout is unchanged from before, and above 1440px nothing was added; that
widened-canvas band is still open in `OPEN_TASKS.md`. The 212px sidebar width is asserted as a
literal in the spec, so a future token change must update the test in the same commit. Nothing
here changes the phone treatment below `960px`.

Status: PASS

## Gate 15: settings giveaway e2e coverage

Date: 2026-12-17
Scope: `apps/desktop/e2e/app.spec.ts`

### What changed

Nothing in the product changed in this step. The settings form already had the feed URL
field, the inline `role="alert"` hint, the remove buttons, and the GamerPower platform grid;
what was missing was Playwright coverage that drives them. This gate adds two cases and no
production code.

The tests were written first. The first `pnpm test:e2e` run failed collection, not an
assertion:

```
Error: duplicate test title "SteamFreeVault desktop UI > validates, adds, and removes
giveaway feed URLs in settings", first declared in app.spec.ts:123
Error: duplicate test title "SteamFreeVault desktop UI > keeps at least one GamerPower
platform enabled", first declared in app.spec.ts:167
```

Both blocks existed twice because an earlier edit inserted them a second time. The duplicate
range was deleted from the working copy (lines 196 to 267), and Playwright then listed the
expected eight test entries again.

- `validates, adds, and removes giveaway feed URLs in settings` uses the shared harness with
  no fixture parameter, so `feed_urls` starts empty. It fills `ftp://feeds.example.com/...`
  and asserts the inline alert text plus a disabled `Add feed` button, then `https://127.0.0.1/...`
  for the loopback rejection, then a public https feed and confirms the button enables, the
  entry appears in the labelled list, the draft clears, and the empty hint hides. Removing the
  entry returns the section to its empty state.
- `keeps at least one GamerPower platform enabled` starts from the harness default of
  `gamerpower_platforms: ['steam']`. It checks a second platform, unchecks `steam` and sees
  that one survive, then unchecks the last box and asserts `steam` comes back checked. That
  last assertion is backed by `normalizeGamerpowerPlatforms` in `src/lib/format.ts`, which
  returns `['steam']` for an empty input rather than persisting an empty set.

### Automated checks executed

1. `pnpm --dir apps/desktop test:e2e`: 4 viewport cases, 2 tablet cases, the Discover case,
   the theme/language case, both new cases, the mobile drawer case, and the empty/error case
   pass, 12 of 12 in 8.9 s. The new cases took 1.0 s and 829 ms.
2. `pnpm --dir apps/desktop lint` (`eslint .` with `strictTypeChecked`) exits 0.
3. `pnpm --dir apps/desktop typecheck` (`tsc --noEmit`) exits 0.
4. `pnpm --dir apps/desktop test`: 46 tests across 6 files still pass. No unit test was added,
   because the changed surface is browser behaviour the Playwright suite already owns.
5. No Rust source changed, so no cargo gate was re-run in this step.

### What this gate does not claim

The tests exercise the harness backend (`src/lib/harness.ts`), not the Tauri command. The real
`update_settings` path, the SQLite write, and the scheduler's reaction to a new platform set
remain covered by the Rust suites, not by these cases. Feed URLs are only checked through the
client-side `isValidFeedUrl` screen; the Rust-side `validate_feed_url` and the DNS re-check
in `GuardedResolver` are proven by the Rust tests recorded in Gates 9 and 10. No custom feed
was actually fetched, so no third-party endpoint was contacted.

Status: PASS

## Gate 16: widened canvas above 1440px

Date: 2026-12-17
Scope: `apps/desktop/src/styles/layout.css`, `apps/desktop/src/styles/components.css`,
`apps/desktop/e2e/app.spec.ts`

### What changed

Above 1440px the layout used to strand every spare pixel on the right: a 2560px display
measured `.main-column` at 2312px, `.page-main` at 1440px, `leftGap` 0 and `rightGap` 872.
The reading-column cap is right for a laptop, where long lines hurt, but past it the column
has to centre and use the room.

- `layout.css` gains a `@media (min-width: 1441px)` band that sets `max-width: 1800px`,
  `margin-inline: auto`, and horizontal padding `--space-8`, leaving the 1440px base cap and
  the `960-1199px` and `959px` bands untouched. The cap still exists on purpose: an uncapped
  column would stretch the three-column grids into unreadable 400px-wide invites.
- `components.css` gains the matching band: card and masthead padding `--space-6`,
  `surface-card-compact` `--space-5`, masthead `min-height: 176px`. `auto-fit` still decides
  the column count, so the extra width becomes breathing room rather than a new column.

### Tests were written first

Two Playwright cases (`grows the content band and centres it at ultrawide-1920` and
`ultrawide-2560`) assert `.page-main` width above 1440px, `leftGap` and `rightGap` symmetric
within a 2px tolerance for the flex column's sub-pixel rounding, and no horizontal overflow.
The first run failed with the recorded defect:

```
Expected: > 1440
Received:   1440
```

An earlier edit had also pasted the `ULTRAWIDE_VIEWPORTS` declaration and its test block
twice, which broke collection with `SyntaxError: Identifier 'ULTRAWIDE_VIEWPORTS' has
already been declared. (20:6)` and `Error: No tests found.`. The second copy was deleted
before any result was recorded.

### Build artefact note

A first attempt with the correct source CSS still reported `Received: 1440`. `vite preview`
serves `dist/`, and the Playwright `reuseExistingServer` path kept the preview server on the
stale build. `grep -o "min-width: 1441px" dist/assets/*.css` returned nothing. After
`pnpm build` (28.73 kB CSS) both cases passed. Any CSS change in this repo needs a build
before `playwright test` means anything.

### Automated checks executed

1. `pnpm --dir apps/desktop exec playwright test e2e/app.spec.ts -g "grows the content band"`:
   2 failed before the CSS (`Expected: > 1440`, `Received: 1440`), 2 passed in 2.6 s after
   the build.
2. `pnpm --dir apps/desktop test:e2e`: 14 of 14 pass in 11.6 s (4 viewport, 2 tablet, 2
   ultrawide, Discover, theme/language, feed URLs, platforms, mobile drawer, empty/error).
3. `pnpm --dir apps/desktop lint` exits 0 with no output.
4. `pnpm --dir apps/desktop typecheck` exits 0 with no output.
5. `pnpm --dir apps/desktop test`: 46 tests across 6 files pass in 11.6 s. No unit test was
   added, because the changed surface is CSS geometry that only a real layout engine shows.
6. `node tools/palette-check.mjs`: `8 themes, 96 contrast checks, 0 failure(s)`. No colour
   token changed, so this is a guard against accidental drift.
7. No Rust source changed, so no cargo gate was re-run in this step.

### What this gate does not claim

The assertions read the harness build in `vite preview`, not the Tauri webview, and they
cover two fixed viewports rather than a sweep. They do not prove that a 3440px ultrawide or
a fractional DPI setting behaves identically. The 2px tolerance deliberately hides sub-pixel
rounding and would also hide a 2px asymmetry.

Status: PASS

## Gate 17: asset pipeline and manifest

Date: 2026-12-17
Scope: `scripts/build_assets.py`, `tools/asset-check.mjs`, `assets/manifest.json`,
`apps/desktop/index.html`, `apps/desktop/public/og-image.png`, `.github/workflows/ci.yml`

### What changed

Wave C turns the artwork that already ships into something a build can check.

- `scripts/build_assets.py` gained three modes. No argument re-encodes the full matrix
  (Tauri icon set, `.ico`, Linux icons, banner, onboarding, menu crop, empty illustration).
  `--report` and `--social-card` need no source artwork, so a fresh clone can run them.
  The original JPGs are not in the repo; every mode that touches them reads
  `SFV_ASSET_SOURCE_DIR` and stops with a message that names the variable instead of
  silently producing nothing.
- `--social-card` crops 1200x630 out of `assets/brand/readme-banner.png` into
  `apps/desktop/public/og-image.png`. `index.html` now points `og:image` at `/og-image.png`
  and states `og:image:width` 1200, `og:image:height` 630, `og:title` and `og:type`.
- `--report` writes `assets/manifest.json`: 35 entries with `path`, `bytes`, `sha256`,
  `width` and `height`, sorted by path. Total 6014113 bytes across
  `apps/desktop/src-tauri/icons` (16), `packaging/linux/icons` (5),
  `apps/desktop/src/assets` (4), `assets/screenshots` (4), `assets/ui` (3),
  `assets/brand` (2), `apps/desktop/public` (1).
- `tools/asset-check.mjs` is a dependency-free Node ESM script. It parses PNG `IHDR`,
  WebP `VP8X`/`VP8 `/`VP8L` and ICO directory entries itself, so it needs no packages.
- CI runs the script after the frontend build (`Verify shipped image assets`), next to the
  existing `Verify theme contrast` step.

### Tests were written first

The script is the test. It was written against the real files and its failures were treated
as defects:

1. The first run failed twice: `assets/manifest.json` did not exist, and `og:image`
   pointed at `/og-image.png`, which did not exist. Both were fixed by the
   `--social-card` mode and the `index.html` edit, not by relaxing the check.
2. The ICO check then failed because the parser read only the first directory entry, so a
   256px `icon.ico` reported 16x16. The check now takes the maximum over all entries and
   reports `icon.ico exposes 7 sizes, largest 256px`.
3. Every local image reference, every local Markdown link, every frontend import and every
   Tauri bundle icon is resolved from the files on disk. The script therefore fails when a
   referenced file is deleted, not just when a manifest hash drifts.

### Automated checks executed

1. `node tools/asset-check.mjs` exits 0 with six `ok` lines and no failures:
   35 manifest assets match size, sha256 and dimensions; 42 local image references in
   docs/i18n resolve; 49 local Markdown links in README and docs/i18n resolve;
   4 frontend assets are each imported by a source file; 5 Tauri bundle icons resolve;
   `og:image /og-image.png` resolves through `apps/desktop/public`.
2. `python -I scripts/build_assets.py --help` exits 0 and lists `--report` and `--social-card`
   as mutually exclusive options.
3. `pnpm --dir apps/desktop build`: 2279 modules, `built in 4.28s`. `dist/og-image.png` is
   copied from `apps/desktop/public`.
4. `pnpm --dir apps/desktop lint` exits 0; `pnpm --dir apps/desktop typecheck` exits 0.
5. `pnpm --dir apps/desktop test`: 46 tests across 6 files pass.
6. `pnpm --dir apps/desktop test:e2e`: 14 of 14 pass in 11.8 s.
7. No Rust source changed, so no cargo gate was re-run in this step.

### What this gate does not claim

The source artwork is not in the repository, so no gate here proves that a full re-encode
produces byte-identical output on another machine. Only `--report` and `--social-card` were
executed; the JPG-derived icons, WebP files and screenshots in the manifest are the ones
already on disk. `og-image.png` was verified through `vite preview`, not inside a packaged
Tauri build. The manifest records what ships today; it does not prove that every recorded
image is displayed anywhere.

Status: PASS
