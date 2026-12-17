# SteamFreeVault project status

Current milestone: Milestone 15 complete; Milestone 16–20 are adapter skeletons, not
live integrations. Workspace version: `1.0.0` (`Cargo.toml:17`,
`apps/desktop/src-tauri/Cargo.toml:3`).

## Summary

Phase 2 work on `main`, stated at the level the code actually reaches:

- **Universal data model**: `sfv-core` and `sfv-storage` carry store source identifiers
  for `steam`, `epic`, `gog`, `amazon`, `itch`, and `indiegala`, with migration
  `20261216000001_universal_vault.sql`.
- **Capability reporting is truthful**: `StoreCapabilityRegistry` seeds only
  `StoreId::Steam`; every missing entry resolves to `CapabilityStatus::Unsupported`
  (`crates/sfv-providers/src/capabilities.rs:51-93`). The UI reports that state as it is.
- **Non-Steam adapters are skeletons**: `epic`, `gog`, `amazon`, `itch`, and
  `indiegala` return `ProviderError::Unsupported` from all three trait methods. They
  compile, are covered by tests, and do not claim to work.
- **What is live**: Steam Store discovery, IsThereAnyDeal v2, and GamerPower with a
  configurable platform scope (default `steam`). `AuthorizedFeedProvider` reads its feed
  list from the persisted `feed_urls` setting, so it discovers nothing until the user
  configures feeds.
- **One settings contract for every surface**: `AppSettings::sanitized()` in
  `crates/sfv-core/src/domain.rs` validates the scan interval, downgrades
  `ClaimMode::AutoClaim` to `AssistedClaim`, rejects feed URLs that fail
  `url_guard::validate_feed_url`, and whitelists `GamerPower` platform slugs. The Tauri
  command (`apps/desktop/src-tauri/src/commands.rs`), the CLI (`apps/cli/src/commands.rs`),
  and the React form all go through it instead of re-implementing the rules.
- **Strict invariants preserved**: `ClaimMode::AutoClaim` stays disabled
  (`AUTO_CLAIM_UNSUPPORTED`), all URL navigations pass
  `sfv_core::url_guard::validate_external_url`, and credentials live only in the OS
  credential vault or an in-memory headless vault.
- **Testing**: 129 workspace tests pass with `cargo test --workspace` (0 failed, run
  2026-12-17 against this working tree); `cargo test` in `apps/desktop/src-tauri` adds
  2 more. Frontend: `pnpm lint`, `pnpm typecheck`, `pnpm test` (46/46 across 6 files),
  `pnpm build`, and `pnpm test:e2e` (14/14) all pass.
- **Aurora UI (Wave D)**: eight palettes plus a system-following preference, all
  WCAG-checked by `node tools/palette-check.mjs` (`8 themes, 96 contrast checks, 0
  failure(s)`); collapsible sidebar, command palette with `Ctrl+K`, reduced-motion
  support, and transient toast confirmations (`components/ToastStack.tsx`) for scans and
  saved settings, each with its own timer and a polite `role="status"` region. A shaped
  loading skeleton (`components/Skeleton.tsx`) paints the overview grid on first paint, with
  one polite `role="status"`, `aria-busy`, and no sheen under `prefers-reduced-motion`. A
  compact tablet band between `960px` and `1199px` keeps the sidebar in flow at 212px and
  trims padding instead of falling back to the phone drawer; covered by two Playwright
  viewport cases. The settings giveaway section has e2e coverage too: the feed URL field is
  driven through a rejected scheme, a rejected loopback address, an accepted public feed, and
  removal, and the platform grid is proven to keep at least one entry. Above `1440px` the
  reading-column cap relaxes to `1800px` and centres, so wide displays get symmetric
  margins instead of one dead strip; the extra width goes into padding and a taller
  masthead, and two Playwright cases cover 1920x1080 and 2560x1440.
- **Asset pipeline (Wave C)**: `scripts/build_assets.py` re-encodes the icon set, banner,
  onboarding still, menu crop and empty-state illustration from the original artwork and
  has two source-free modes: `--report` rewrites `assets/manifest.json` and `--social-card`
  crops `apps/desktop/public/og-image.png` (1200x630) out of
  `assets/brand/readme-banner.png`. The source JPGs are not committed; every mode that
  needs them reads `SFV_ASSET_SOURCE_DIR` and fails loudly when it is unset. The manifest
  freezes 35 assets by bytes, SHA-256 and dimensions (6014113 bytes in total).
  `tools/asset-check.mjs` is a dependency-free Node script that parses PNG, WebP and ICO
  headers itself and checks manifest fidelity, 42 local image references, 49 local
  Markdown links, 4 imported frontend assets, 5 Tauri bundle icons and the `og:image`
  path; it reports 6 checks passed, 0 failed. CI runs it and `tools/palette-check.mjs`
  after the frontend build.
- **Security**: user-configured feed URLs are screened lexically by
  `url_guard::validate_feed_url` and again after DNS resolution by
  `sfv_providers::http::GuardedResolver`, which also re-validates redirect targets. The
  feed client calls `.no_proxy()`, so a configured `HTTPS_PROXY` cannot resolve the host
  on the app's behalf and bypass the resolver, and the IPv6 classifier denies everything
  outside `2000::/3` except public unicast, unwrapping `::/96`, `64:ff9b::/96`,
  `64:ff9b:1::/48` and `2002::/16` payloads into the IPv4 classifier. A regression test
  proves the unscreened client reaches a mock proxy while the feed client records zero
  attempts.
  `cargo deny check advisories licenses bans sources` and `pnpm audit` both exit 0;
  the Tauri lockfile is in sync; CI run `49932998673` on `main` is green. See
  `docs/AUTONOMOUS_TASKS.md`, Wave B.

## Completed milestones

- Milestone 0-11: Core Steam Free Vault v1.0.0 release.
- Milestone 12: Phase 2 Baseline Security & Architecture Audit (`docs/SECURITY_REVIEW_PHASE2.md`, `docs/UNIVERSAL_VAULT_PLAN.md`).
- Milestone 13: Universal Open Source Research & Unslop Audit Suite.
- Milestone 14: Universal Data Model & Migration (`sfv-core` / `sfv-storage`).
- Milestone 15: Universal Store Adapter Registry & Capability Verification (`sfv-providers`).

## Not complete

- Milestone 16–18 (Epic, GOG, Amazon, itch.io, IndieGala): trait skeletons and tests
  only. No store API is called and no library import works. Tracked in
  `docs/BLOCKERS.md`.
- Milestone 19 (multi-store dashboard): the Dashboard and Store Filtering UI exist, but
  the non-Steam store rows report `Unsupported` because they must.
- Milestone 20 (Phase 2 release): not released. Security review is green; the
  integrations it would need are not implemented.

## Known blockers

- Steam Modus C (Auto-Claim): Valve does not expose an authorized public API to
  automatically grant free store licenses (`AUTO_CLAIM_UNSUPPORTED`). Assisted Claim
  Queue and Dry-Run simulation proceed cleanly.
- Epic Games & GOG: the adapters are unimplemented. There is no OAuth flow and no token
  storage path in use for them yet. `PROJECT_STATUS.md` previously described these as
  working; that was wrong.
- `chrono` is flagged informational-unmaintained (`RUSTSEC-2026-0543`); accepted in
  `deny.toml` with migration tracked in `docs/BLOCKERS.md`.

For the file-and-line evidence behind every claim above, see
`docs/FEATURE_EVIDENCE_MATRIX.md`.
