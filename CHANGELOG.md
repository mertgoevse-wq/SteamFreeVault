# Changelog

All notable changes to SteamFreeVault are documented in this file.
Format follows Keep a Changelog and Semantic Versioning.

## [2.0.0-beta.1] - 2026-12-18

### Added
- **Offer Intelligence and Price Safety (`sfv-core`, `sfv-providers`)**: Added typed `PriceStatus` (`Known`, `Unknown`, `Invalid`, `NotApplicable`), float-free decimal minor-unit parsing (`parse_price_minor_units`), `verifiable_savings_minor`, 12-variant `OfferKind`, `OfferTrustLevel`, and `OfferEvidence`. Missing or unparseable prices never default to zero or `"USD"`.
- **Aurora GameDNA Identity Engine (`sfv-core::gamedna`)**: Added canonical game identifiers, 11 relation types, 5 confidence states, multi-signal match corroboration (preventing title-only auto-merges), store-license boundary separation, and reversible override undo tokens.
- **Shared 9-Provider Registry and Store Doctor (`sfv-providers`)**: Implemented `OfferProvider` on `EpicStoreAdapter`, `GogStoreAdapter`, `AmazonGamingAdapter`, `ItchIoAdapter`, and `IndieGalaAdapter`, unified desktop and CLI registration via `ProviderRegistry::build_shared`, expanded `StoreCapabilityRegistry` to 11 capabilities across active stores and future extension targets, and added `StoreDoctorReport` with outage isolation.
- **Aurora SQLite Platform Schema (`sfv-storage`)**: Added migration `20261218000001_aurora_platform.sql` creating 19 domain tables (`aurora_profiles`, `store_account_profiles`, `canonical_games`, `game_editions`, `store_products`, `gamedna_relations`, `claim_evidence_history`, `bundles`, `bundle_items`, `price_observations`, `hardware_profiles`, `backlog_entries`, `collections`, `collection_items`, `saved_filters`, `game_journal_entries`, `deal_agent_preferences`, `notification_center`, `reversible_actions`, `media_cache_index`) with foreign-key enforcement and profile/account isolation.
- **Multi-Account Keyring Support (`sfv-auth`)**: Added `SecretKey::AccountToken` and `apple-native` macOS Keychain support while retaining `"SteamFreeVault"` service compatibility.
- **Claim Sentinel and Intelligence Engines (`sfv-claims`, `sfv-core`, `sfv-storage`, `apps/cli`, `apps/desktop/src-tauri`)**: Implemented Claim Sentinel 13-check gate and persistent `claim_evidence_history`, Duplicate Intelligence (7 warning levels), DLC Guardian 2.0 + Edition Comparison, Bundle Intelligence, Deal Agent (`GameFit`), Hardware Lab (host detector + Dell Latitude 5530 preset), Backlog Studio & PlayNext, Vault Doctor (11 checks + undo), Time Machine, Value Tracker, local Concierge with prompt-injection sanitization, 1 GiB LRU safe media cache, `aurora` CLI binary alias, and 12 Aurora Tauri IPC commands.
- **Aurora Desktop UI 2.0 (`apps/desktop`)**: Added 22 grouped sidebar views, Command Palette with Aurora Concierge queries, personalizable Home dashboard, 7-mode virtualized Universal Game Wall 2.0 (< 120 DOM nodes at 50,000 entries), Game Cinema Theater Mode (zero autoplay sound), 10-step Onboarding, Ambient and Eco/Balanced/Immersive performance modes, Aurora Studio themes, `ViewStateBoundary` 6 states, EN/DE i18n parity, and Playwright Screenshot Factory (42 captures across `1280x800`, `1920x1080`, `2560x1440`).
- **Brand Identity, 3D Showcase Website, BRAG Video, README Suite 3.0, and Community Docs**: Compiled 6 visually inspected Nano Banana 3 brand masters (80 manifest assets + provenance ledger), built the interactive Three.js 3D Digital Vault website (`apps/website/`) and GitHub Pages workflow, rendered the 9-scene 45-second BRAG product video with WebVTT captions, upgraded all 11 localized READMEs with `tools/readme-check.mjs`, added 16 open-source community/technical guides, and recorded real host benchmarks and security/unslop audits.

### Fixed
- Fixed Tauri compilation failure from unimplemented `OfferProvider` traits on multi-store adapters in `apps/desktop/src-tauri/src/state.rs`.
- Hardened outbound store HTTP traffic via `build_store_http_client` (`GuardedResolver`, `https_only(true)`, `no_proxy()`, redirect validation, and 4 MiB `get_text_bounded` limit).
- Fixed swapped SQL parameters (`?19`/`?20`, `verification_status` vs `last_verified_at`) in `crates/sfv-storage/src/offers.rs`.
- Synchronized manifests across `Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, and `apps/desktop/package.json` to `2.0.0-beta.1` while keeping `"identifier": "com.steamfreevault.app"`.
- Made `scripts/update_readmes.py` idempotent across all 11 localized `README*.md` files and removed duplicate blocks from `apps/desktop/src/styles/tokens.css` and `docs/DESIGN_SYSTEM.md`.

## [Unreleased] - Phase 2 Universal Multi-Store Expansion

### Fixed
- CI security job (`cargo deny check`) failed on `main`: `webpki-roots 1.0.12` (pulled in via `reqwest`/`rustls-tls`) ships under `CDLA-Permissive-2.0`, now explicitly allowed in `deny.toml`.
- `RUSTSEC-2026-0543` (`chrono` informational-unmaintained) acknowledged with a documented ignore in `deny.toml`; migration to `jiff`/`time` tracked in `docs/BLOCKERS.md`.
- Data export no longer fails when the object URL for the browser download is unavailable. `triggerBrowserDownload` in `apps/desktop/src/lib/ipc.ts` treats the download as best-effort (try/catch), so the export notice renders and the exported content is kept even when `URL.createObjectURL` throws under Vitest 5's jsdom environment.

### Changed
- Widened canvas above 1440 px. Past the reading-column cap the layout no longer strands
  all spare width on the right: `layout.css` relaxes `max-width` to 1800 px, centres the
  column with `margin-inline: auto`, and widens horizontal page padding to `--space-8`;
  `components.css` raises card and masthead padding to `--space-6` and the masthead to
  176 px. Two Playwright cases (1920x1080 and 2560x1440) assert the widened band, margins
  symmetric within 2 px, and no horizontal overflow. Suite is now 14 cases.
- Settings validation moved into `AppSettings::sanitized()` (`crates/sfv-core/src/domain.rs`). The Tauri `update_settings` command, the CLI `config set` handler, and the React settings form now share one contract instead of three copies; `sanitize_settings` in `apps/desktop/src-tauri/src/commands.rs` is a thin wrapper around it.
- `SUPPORTED_INTERVAL_MINUTES` in `sfv-scheduler` re-exports `sfv_core::SUPPORTED_SCAN_INTERVAL_MINUTES` so the scheduler and the settings validator cannot drift apart.
- Dependabot dependency bumps merged into `main`: `quick-xml` 0.41 → 0.42 (str-based API), `rand` 0.8 → 0.10 (`rand::rng()` and the `RngExt` trait), `rusqlite` 0.41 → 0.44, `typescript` 5.9 → 6.0.3, `vitest` 5.1.2, `jsdom` 31.3.0, `globals` 17.15.0, `lucide-react`, plus GitHub Actions bumps (`actions/checkout`, `actions/setup-node`, `actions/download-artifact`, `pnpm/action-setup`, `gitleaks-action`).
- Regenerated the standalone `apps/desktop/src-tauri/Cargo.lock` twice to keep the Tauri build in sync after workspace dependency bumps, and refreshed `apps/desktop/pnpm-lock.yaml` for every npm bump.
- Compact tablet band. Between 960 px and 1199 px the layout now trims chrome instead of
  collapsing into the phone layout: `layout.css` narrows the in-flow sidebar to 212 px and
  reduces topbar and page padding, `components.css` drops the masthead and card padding one
  step and shortens the masthead to 132 px. The three grids keep their `auto-fit` reflow, no
  column is removed, and nothing below 960 px changes.

### Added
- Asset pipeline (Wave C). `scripts/build_assets.py` now has three modes: the default
  re-encodes the icon set, banner, onboarding still, menu crop and empty-state illustration
  from the original JPGs; `--report` rewrites `assets/manifest.json`; `--social-card` crops
  `apps/desktop/public/og-image.png` (1200x630) out of `assets/brand/readme-banner.png`.
  The source artwork stays outside the repo and is located through `SFV_ASSET_SOURCE_DIR`,
  so the two source-free modes run on a fresh clone and the others fail with a message
  naming the variable. The manifest records 35 shipped assets by path, bytes, SHA-256,
  width and height (6014113 bytes in total).
- `tools/asset-check.mjs`, a dependency-free Node ESM script that parses PNG, WebP and ICO
  headers itself. It verifies manifest fidelity, 42 local image references in docs and
  i18n, 49 local Markdown links, 4 imported frontend assets, 5 Tauri bundle icons and the
  `og:image` path: 6 checks passed, 0 failed. CI runs it and `tools/palette-check.mjs`
  after the frontend build.
- Social card metadata in `apps/desktop/index.html`: `og:image` points at the generated
  `/og-image.png`, with `og:image:width`, `og:image:height`, `og:title` and `og:type`.
- Playwright coverage for the settings giveaway section. `validates, adds, and removes
  giveaway feed URLs in settings` drives the URL field through three states (non-https
  scheme, loopback address, public https feed), asserting the disabled submit button, the
  inline `role="alert"` hint, the normalised list entry, the cleared draft, and the removal
  path back to the empty hint. `keeps at least one GamerPower platform enabled` checks that
  unchecking the last platform does not empty the set, because
  `normalizeGamerpowerPlatforms` falls back to `steam`. Both run against the existing
  harness fixture, so no production mock data was added. The suite is now 12 cases.
- Transient toast confirmations (Wave D follow-up). `apps/desktop/src/components/ToastStack.tsx`
  renders a fixed, bounded stack in a `role="status"`/`aria-live="polite"` region; each toast
  owns its own timer, so a second toast never restarts the first one's countdown, and the
  stack is dismissed by its button or after 6 s. `App.tsx` pushes one on a finished scan
  (`t.app.toastScanFinished`) and on a saved setting (`t.app.toastSettingsSaved`), which keeps
  routine success out of the persistent error banner. Four component tests plus two App
  integration tests cover the empty state, the accessible name, auto-dismiss, timer
  independence, and the fact that no `role="alert"` banner appears.
- Loading skeleton (Wave D follow-up). `apps/desktop/src/components/Skeleton.tsx` replaces the
  single status card on first paint with shaped placeholders: masthead, tier card, four KPI
  tiles, and the two-column panel row. It reuses the settled `kpi-grid` / `tier-grid` /
  `two-col-grid` classes, so no gap or radius changes twice. Exactly one polite `role="status"`
  announces the localised `t.app.loading` label, every shape is `aria-hidden`, the shell is
  `aria-busy`, and the sheen stops under `prefers-reduced-motion`. `--skeleton-base` /
  `--skeleton-sheen` derive from `--bg-elevated` and `--border-control` (via `color-mix()`,
  with a plain fallback), so all eight themes recolour the placeholder. Four component tests.
- Phase 2 architecture blueprint (`docs/UNIVERSAL_VAULT_PLAN.md`) and security review (`docs/SECURITY_REVIEW_PHASE2.md`).
- Milestone 14: Universal Data Model & Migration (`crates/sfv-core/src/universal_ids.rs`, `crates/sfv-core/src/universal_offer.rs`, `crates/sfv-storage/migrations/20261216000001_universal_vault.sql`) supporting multi-store accounts, products, entitlements, and backfill.
- Milestone 15: Universal Store Adapter Registry & Capability Verification (`crates/sfv-providers/src/capabilities.rs`, `sfv-providers/tests/registry_test.rs`) enforcing strict security invariants (`AUTO_CLAIM_UNSUPPORTED`, URL guards, credential vault isolation).
- Milestones 16–18: Store adapter skeletons for Epic Games Store (`epic.rs`), GOG (`gog.rs`), Amazon Prime Gaming (`amazon.rs`), itch.io (`itch.rs`), and IndieGala (`indiegala.rs`). Every trait method returns `ProviderError::Unsupported`; the registry reports these stores as `CapabilityStatus::Unsupported`. They ship as honest placeholders, not working integrations.
- Milestone 19: Store filtering and dashboard views that render each store's reported capability state, including `Unsupported` for the skeletons above.
- Test suite measured at 125 workspace tests passing (`cargo test --workspace`, 2026-12-17).
- Configurable giveaway sources. `AppSettings` gained `feed_urls` and `gamerpower_platforms`; `GamerPowerProvider::with_platforms` scopes the public feed to the platforms the user picked (default stays `steam`), and `AuthorizedFeedProvider` now reads its feed list from the persisted setting in both the desktop app and the CLI. Feed URLs pass `url_guard::validate_feed_url`, which rejects non-https schemes plus loopback, private, and link-local hosts. The Settings view gained section "9. Giveaway feeds and platforms" with URL entry, removal, validation feedback, and a platform checkbox grid.
- Wave D, Aurora UI: eight palettes (`dark`, `light`, `midnight`, `forest`, `ember`, `slate`, `sand`, `nightshade`) plus a `system` preference that follows `prefers-color-scheme`, each defined as a full token block in `apps/desktop/src/styles/tokens.css`. `SUPPORTED_THEMES` in `crates/sfv-core/src/domain.rs` validates theme names for both the Tauri command and the CLI. The Settings view exposes all nine choices as a swatch grid with `aria-pressed` state, the sidebar collapses to a rail and becomes a drawer below 959px, `Ctrl+K` opens a filterable command palette (`components/CommandPalette.tsx`, `lib/keyboard.ts`), and `prefers-reduced-motion` disables transitions.
- `tools/palette-check.mjs`, a repeatable WCAG check that parses `tokens.css` and fails under 4.5:1. Current run: `8 themes, 96 contrast checks, 0 failure(s)`.
- Wave M: `brag-output/composition` corrected to state only what the code does, ported to the plain CSS in `style.css`, and made actually renderable (fixed the `Composition` import collision, added an explicit Remotion entry point, pinned Remotion 4.0.550 and `zod` 4.6.7, allowed the esbuild build script). The rendered video measures 1920x1080, h264, 30 fps, 600 frames, 20.0 s, 1067499 bytes; `out/` stays gitignored.
- Test suite grown to 129 workspace tests (`cargo test --workspace`, 2026-12-17; 125 before the Wave D theme tests) and 46 frontend tests across 6 files (`pnpm --dir apps/desktop test`; 42 across 5 files before the skeleton tests). The 8-test Playwright suite passes against the preview build.

### Security
- Feed fetching is hardened against SSRF and DNS rebinding. `url_guard::validate_feed_url` now rejects embedded credentials, internal DNS suffixes (`localhost`, `.local`, `.internal`, `home.arpa`), and every private, reserved, CGNAT, multicast, broadcast, documentation, IPv4-mapped and 6to4 address literal; `is_blocked_feed_ip` is the single classification used both there and at resolution time. `sfv_providers::http` gained `GuardedResolver`, which screens a host's resolved addresses and discards the whole answer if any of them is internal, and the feed client re-validates every redirect target, caps redirects at five hops, and sets `https_only(true)`.
- Two gaps left by the first hardening pass are closed. `build_feed_client` calls `no_proxy()`, because reqwest enables `HTTPS_PROXY`/`ALL_PROXY` auto-detection by default and a proxy resolves the hostname itself, which would skip `GuardedResolver` entirely; `feed_client_ignores_configured_proxies` proves the unscreened client sends a CONNECT to a mock proxy while the feed client records none. `is_blocked_feed_ip` now denies IPv6 by default (only `2000::/3` is reachable) and passes the IPv4 payload of `::/96`, `::ffff:0:0/96`, `64:ff9b::/96`, `64:ff9b:1::/48` and `2002::/16` through the IPv4 classifier, with Teredo, benchmarking, ORCHID, documentation, and segment-routing prefixes rejected explicitly.
- `cargo deny check advisories licenses bans sources` and `pnpm audit --audit-level=moderate` both pass; the standalone Tauri lockfile is in sync (`cargo check --locked`); CI on `main` is green (run `49932998673`).

## [1.0.0] - 2026-12-16

### Added
- Complete Rust workspace (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`) with rigorous test coverage and zero clippy warnings.
- Tauri v2 desktop application with React 19, TypeScript strict, a plain-CSS design-token system (`styles/tokens.css`, no Tailwind), 11 navigation views, 12-step onboarding wizard, theme switcher, and EN/DE i18n.
- Headless CLI (`apps/cli`) sharing core workspace logic.
- Background scheduler, system tray integration, autostart management, and secure OS credential vault storage.
- Comprehensive unit tests (`cargo test`, `vitest run`) and Playwright E2E browser tests across multiple viewports and color schemes.
- Anti-slop and design craft validation passing across all code, documentation, and UI surfaces.
