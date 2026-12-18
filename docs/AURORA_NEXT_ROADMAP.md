# Project Aurora architecture and phased roadmap

This document summarizes the six architectural phases (Phases A through F) that evolve SteamFreeVault into Project Aurora while preserving local-first privacy, zero telemetry, `AUTO_CLAIM_UNSUPPORTED`, and `com.steamfreevault.app` upgrade continuity.

For historical wave logs and file-by-file evidence audits, see [docs/AURORA_ROADMAP.md](AURORA_ROADMAP.md) and [docs/REALITY_AUDIT.md](REALITY_AUDIT.md).

## Phase A: Core domain, security hardening, and SQLite platform

Scope:

- Exact monetary modeling in `sfv-core::price` (`PriceStatus`, `parse_price_minor_units`, `verifiable_savings_minor`) with zero floating-point rounding and zero missing-price-as-free bugs.
- Store-independent identity graph in `sfv-core::gamedna` (`GameDnaCandidate`, `evaluate_game_match`, `GameDnaEdge`, `OverrideUndoToken`) enforcing non-auto-merge on title-only matches and strict store-scoped license compatibility.
- SSRF-hardened networking in `sfv-core::url_guard` and `sfv-providers::http` (`GuardedResolver`, `build_store_http_client`, `build_feed_client`, `no_proxy()`, `https_only(true)`, 5-hop redirect screening, 4 MiB `get_text_bounded` cap).
- Bundled SQLite WAL persistence in `sfv-storage` with transactional migrations (`0001_init` through `20261218000001_aurora_platform`), pre-migration verified `.bak` snapshots, `PRAGMA foreign_keys = ON`, and profile/account isolation.

## Phase B: Multi-store adapters, capability matrix, and Store Doctor

Scope:

- Unified 9-provider `ProviderRegistry::build_shared` shared identically across `steamfreevault` CLI, `steamfreevault-desktop`, and `sfv-scheduler`.
- Live official JSON adapters for Steam (`store.steampowered.com`), Epic Games Store (`freeGamesPromotions`), and GOG (`catalog.gog.com`), plus honest capability-gated adapters for Amazon Prime Gaming, itch.io, IndieGala, GamerPower, IsThereAnyDeal, and user-configured authorized HTTPS feeds.
- Truthful 11-capability `StoreCapabilityRegistry` (`crates/sfv-providers/src/capabilities.rs`) and `StoreDoctorReport` surfacing provider health, freshness, missing permissions, and rate-limit guidance.
- DLC Guardian (`dlc_guardian_status`) verifying Steam base-game ownership before assisted DLC claiming.

## Phase C: Desktop UI, themes, and personal vault workflows

Scope:

- Token-driven CSS architecture (`apps/desktop/src/styles/tokens.css`, `docs/DESIGN_SYSTEM.md`) with 8 WCAG 4.5:1-verified palettes (`dark`, `light`, `midnight`, `forest`, `ember`, `slate`, `sand`, `nightshade`) plus OS `system` preference and reduced-motion support.
- Responsive sidebar, mobile drawer, and keyboard command palette (`Ctrl+K`).
- Dedicated views for Vault Radar (multi-store offer discovery), Claim Sentinel (evidence-backed assisted claim workflow), Vault Passport (portable library JSON export/import), GameDNA relations, DLC Guardian, hardware profiles, backlog, collections, and game journal.

## Phase D: Quality, security, and performance verification gates

Scope:

- Automated CI gates in `.github/workflows/ci.yml`: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` for both workspace and Tauri host, `pnpm` lint/typecheck/test/build, `tools/asset-check.mjs`, `tools/palette-check.mjs`, `cargo audit`, `cargo deny check`, and `gitleaks`.
- End-to-end desktop UI tests via Playwright (`pnpm --dir apps/desktop test:e2e`).
- Measured large-library performance benchmarks (100, 1,000, 5,000, and 10,000 game records) backed by real timings rather than estimates.

## Phase E: Open-source community files and technical documentation

Scope:

- Community governance and contribution standards: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SUPPORT.md`, structured GitHub Issue forms, and `PULL_REQUEST_TEMPLATE.md`.
- Technical documentation suite synchronized directly with real code: `docs/DEVELOPMENT.md`, `docs/ADAPTER_DEVELOPMENT.md`, `docs/DATA_MODEL.md`, `docs/PRIVACY_GUIDE.md`, `docs/STORE_CAPABILITIES.md`, `docs/TROUBLESHOOTING.md`, `docs/FAQ.md`, `docs/RELEASE_GUIDE.md`, and this roadmap.

## Phase F: Packaging, signed releases, and post-beta expansion

Scope:

- Automated Windows x64 (`nsis`, `msi`, portable zip) and Linux x86_64/ARM64 (`deb`, `rpm`, `appimage`, tar.gz) release pipeline in `.github/workflows/release.yml` with CycloneDX SBOM (`SteamFreeVault-SBOM.cdx.json`) and `SHA256SUMS.txt`.
- Ed25519 Tauri updater signatures (`TAURI_SIGNING_PRIVATE_KEY`) and future Windows Authenticode + macOS Developer ID signing and notarization.
- Future direct storefront adapters for documented extension targets (`HumbleBundle`, `Fanatical`, `Xbox`, `MicrosoftStore`, `Ubisoft`, `Ea`, `BattleNet`) only when official, authorized APIs are available and verified.
