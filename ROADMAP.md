# SteamFreeVault roadmap

Target release: `v2.0.0` (Universal Gaming Vault & Claim Engine)

Status legend: `[x]` shipped and verified against the tree, `[~]` skeleton or partial,
`[ ]` not started.

## Milestones

- [x] Milestone 0: Environment audit, repository bootstrap, GitHub remote creation
- [x] Milestone 1: Technical research, local anti-slop skill setup, design system, Nano Banana brand assets
- [x] Milestone 2: Shared Rust core (`sfv-core`) and SQLite storage (`sfv-storage`)
- [x] Milestone 3: Discovery engine (`sfv-providers`) with GamerPower, Steam Store, ITAD v2, and authorized feeds.
  GamerPower now scans a user-configurable platform scope (default `steam`) and
  `AuthorizedFeedProvider` reads its feed list from the persisted `feed_urls` setting,
  validated through `url_guard::validate_feed_url` before any request..
  GamerPower now scans a user-configurable platform scope (default `steam`) and
  `AuthorizedFeedProvider` reads its feed list from the persisted `feed_urls` setting,
  validated through `url_guard::validate_feed_url` before any request.
- [x] Milestone 4: Steam OpenID identity, OS credential vault (`sfv-auth`), and Assisted Claim queue (`sfv-claims`)
- [x] Milestone 5: Tauri v2 + React desktop UI, i18n (EN/DE), 12-step onboarding, visual QA
- [x] Milestone 6: Background scheduler (`sfv-scheduler`), system tray, autostart, systemd units, native notifications
- [x] Milestone 7: Headless `steamfreevault` CLI sharing workspace core logic
- [x] Milestone 8: Windows installer (`Setup.exe`, `.msi`), portable ZIP, CLI ZIP, install/uninstall verification
- [x] Milestone 9: Linux AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, optional ARM64 build via GitHub Actions
- [x] Milestone 10: Security audit, threat model, real performance benchmarks, 8-language READMEs, final unslop gates
- [x] Milestone 11: Public GitHub `v1.0.0` release, SHA256 checksums, SBOM, local `dist/` and Downloads delivery
- [x] Milestone 12: Phase 2 Baseline Security & Architecture Audit (`docs/SECURITY_REVIEW_PHASE2.md`, `docs/UNIVERSAL_VAULT_PLAN.md`)
- [x] Milestone 13: Universal Open Source Research & Unslop Audit Suite
- [x] Milestone 14: Universal Data Model & Migration (`sfv-core` / `sfv-storage`)
- [x] Milestone 15: Universal Store Adapter Registry (`sfv-providers`)
- [~] Milestone 16: Epic Games Store adapter — skeleton returning
  `ProviderError::Unsupported` (`crates/sfv-providers/src/epic.rs:43,53,68`)
- [~] Milestone 17: GOG adapter — skeleton returning `Unsupported`
  (`crates/sfv-providers/src/gog.rs:43,53,68`)
- [~] Milestone 18: Amazon Gaming, itch.io, IndieGala — skeletons returning `Unsupported`
  (`amazon.rs:45,55,70`, `itch.rs:43,53,68`, `indiegala.rs:45,55,70`)
- [~] Milestone 19: Desktop UI store filtering — the filter UI ships; non-Steam store
  rows correctly render `Unsupported` from `StoreCapabilityRegistry`
- [ ] Milestone 20: Phase 2 release — blocked on Milestone 16–18. Not released.

## Why 16–18 stay open

Each store would need a public, authorized feed and (for library import) a user-authorized
OAuth flow. Neither exists in the code today. The project rule is that a capability is
reported as supported only when the backing call works, so these milestones stay `[~]`
rather than being ticked on the strength of compiling stubs. See
`docs/FEATURE_EVIDENCE_MATRIX.md` and `docs/BLOCKERS.md`.

## Aurora pass

The Aurora waves (A–U) are tracked separately in `docs/AURORA_ROADMAP.md`.

## Measured baseline

At `c8e76be` the workspace ran 99 tests. After the Wave D settings work the same command
reports 115 passing tests, and all frontend gates pass (`lint`, `typecheck`, `test` 19/19,
`build`, `test:e2e` 8/8). Settings validation lives in `AppSettings::sanitized()` and is
shared by the Tauri command, the CLI `config set` handler, and the React settings form.

## Measured baseline

At `c8e76be` the workspace ran 99 tests. After the Wave D settings work the same command
reports 115 passing tests, and all frontend gates pass (`lint`, `typecheck`, `test` 19/19,
`build`, `test:e2e` 8/8). Settings validation lives in `AppSettings::sanitized()` and is
shared by the Tauri command, the CLI `config set` handler, and the React settings form.
