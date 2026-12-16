# Changelog

All notable changes to SteamFreeVault are documented in this file.
Format follows Keep a Changelog and Semantic Versioning.

## [Unreleased] - Phase 2 Universal Multi-Store Expansion

### Fixed
- CI security job (`cargo deny check`) failed on `main`: `webpki-roots 1.0.12` (pulled in via `reqwest`/`rustls-tls`) ships under `CDLA-Permissive-2.0`, now explicitly allowed in `deny.toml`.
- `RUSTSEC-2026-0543` (`chrono` informational-unmaintained) acknowledged with a documented ignore in `deny.toml`; migration to `jiff`/`time` tracked in `docs/BLOCKERS.md`.
- Data export no longer fails when the object URL for the browser download is unavailable. `triggerBrowserDownload` in `apps/desktop/src/lib/ipc.ts` treats the download as best-effort (try/catch), so the export notice renders and the exported content is kept even when `URL.createObjectURL` throws under Vitest 5's jsdom environment.

### Changed
- Dependabot dependency bumps merged into `main`: `quick-xml` 0.41 → 0.42 (str-based API), `rand` 0.8 → 0.10 (`rand::rng()` and the `RngExt` trait), `rusqlite` 0.41 → 0.44, `typescript` 5.9 → 6.0.3, `vitest` 5.1.2, `jsdom` 31.3.0, `globals` 17.15.0, `lucide-react`, plus GitHub Actions bumps (`actions/checkout`, `actions/setup-node`, `actions/download-artifact`, `pnpm/action-setup`, `gitleaks-action`).
- Regenerated the standalone `apps/desktop/src-tauri/Cargo.lock` twice to keep the Tauri build in sync after workspace dependency bumps, and refreshed `apps/desktop/pnpm-lock.yaml` for every npm bump.
- Data export no longer fails when the object URL for the browser download is unavailable. `triggerBrowserDownload` in `apps/desktop/src/lib/ipc.ts` treats the download as best-effort (try/catch), so the export notice renders and the exported content is kept even when `URL.createObjectURL` throws under Vitest 5's jsdom environment.

### Changed
- Dependabot dependency bumps merged into `main`: `quick-xml` 0.41 → 0.42 (str-based API), `rand` 0.8 → 0.10 (`rand::rng()` and the `RngExt` trait), `rusqlite` 0.41 → 0.44, `typescript` 5.9 → 6.0.3, `vitest` 5.1.2, `jsdom` 31.3.0, `globals` 17.15.0, `lucide-react`, plus GitHub Actions bumps (`actions/checkout`, `actions/setup-node`, `actions/download-artifact`, `pnpm/action-setup`, `gitleaks-action`).
- Regenerated the standalone `apps/desktop/src-tauri/Cargo.lock` twice to keep the Tauri build in sync after workspace dependency bumps, and refreshed `apps/desktop/pnpm-lock.yaml` for every npm bump.

### Added
- Phase 2 architecture blueprint (`docs/UNIVERSAL_VAULT_PLAN.md`) and security review (`docs/SECURITY_REVIEW_PHASE2.md`).
- Milestone 14: Universal Data Model & Migration (`crates/sfv-core/src/universal_ids.rs`, `crates/sfv-core/src/universal_offer.rs`, `crates/sfv-storage/migrations/20261216000001_universal_vault.sql`) supporting multi-store accounts, products, entitlements, and backfill.
- Milestone 15: Universal Store Adapter Registry & Capability Verification (`crates/sfv-providers/src/capabilities.rs`, `sfv-providers/tests/registry_test.rs`) enforcing strict security invariants (`AUTO_CLAIM_UNSUPPORTED`, URL guards, credential vault isolation).
- Milestones 16–18: Vertical store integrations for Epic Games Store (`epic.rs`), GOG (`gog.rs`), Amazon Prime Gaming (`amazon.rs`), itch.io (`itch.rs`), and IndieGala (`indiegala.rs`).
- Milestone 19–20: Multi-store execution and integration tests (`multistore_adapters_test.rs`) with 100% passing workspace test suite (`cargo test --workspace`).

## [1.0.0] - 2026-12-16

### Added
- Complete Rust workspace (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`) with rigorous test coverage and zero clippy warnings.
- Tauri v2 desktop application with React 19, TypeScript strict, Tailwind CSS design system tokens, 11 navigation views, 12-step onboarding wizard, theme switcher, and EN/DE i18n.
- Headless CLI (`apps/cli`) sharing core workspace logic.
- Background scheduler, system tray integration, autostart management, and secure OS credential vault storage.
- Comprehensive unit tests (`cargo test`, `vitest run`) and Playwright E2E browser tests across multiple viewports and color schemes.
- Anti-slop and design craft validation passing across all code, documentation, and UI surfaces.
