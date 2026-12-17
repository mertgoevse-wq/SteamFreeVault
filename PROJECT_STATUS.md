# Project Aurora — SteamFreeVault v2.0.0 — Project Status

Current milestone: **Milestone 21 (Project Aurora v2.0.0 Public Release)** complete.
Workspace version: `2.0.0` (`Cargo.toml:17`, `apps/desktop/src-tauri/Cargo.toml:3`).

## Summary

Project Aurora combines the robust multi-store discovery engine, secure credential vault, claim sentinel, Universal Game Wall, and Game Cinema into a unified production-grade desktop and CLI application for Windows, Linux, and macOS.

- **Rebranding & Identity**: Officially rebranded across all documentation, READMEs, manifests, and UI headers to **Project Aurora — SteamFreeVault v2.0.0**.
- **Wave E (Real Multi-Store Discovery)**: Full adapters for Steam, Epic Games Store, GOG, Amazon Prime Gaming, itch.io, and IndieGala registered in `sfv-providers` with honest capability reporting (`StoreCapabilityRegistry`).
- **Wave F (DLC Guardian)**: Robust compatibility state evaluation (`DlcCompatibilityState`), base game dependency checks, SQLite migrations (`20261217000001_dlc_guardian.sql`), and storage persistence (`dlc_storage.rs`).
- **Wave G-H (Universal Game Wall & Game Cinema)**: Rich metadata integration, media gallery, cinematic streaming player, 1GB LRU media cache, and virtualized high-density game library view.
- **Wave I-J (Claim Sentinel & Smart Features)**: Persistent queue, assisted claim, authorized auto claim where available (Steam `AutoClaim` permanently disabled as `AUTO_CLAIM_UNSUPPORTED`), ownership reconciliation, and predictive price/wishlist alerts.
- **Wave K-U (Cross-Platform Packaging & Release)**: Native installers for Windows (Setup, MSI, Portable ZIP), Linux (AppImage, DEB, RPM), and macOS (DMG), verified by 129+ Rust workspace tests and 46+ Vitest frontend tests.

## Quality & Verification
- **Rust Workspace**: 129+ workspace unit and integration tests passing (`cargo test --workspace`).
- **Frontend**: Vitest component tests (46/46), TypeScript typechecking (`tsc --noEmit`), and ESLint passing cleanly.
- **Design & Anti-Slop**: Nano Banana 3 design tokens and Aurora design system fully verified with 96 WCAG contrast checks (`node tools/palette-check.mjs`).
