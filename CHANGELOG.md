# Changelog

All notable changes to SteamFreeVault are documented in this file.
Format follows Keep a Changelog and Semantic Versioning.

## [1.0.0] - 2026-12-16

### Added
- Complete Rust workspace (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`) with rigorous test coverage and zero clippy warnings.
- Tauri v2 desktop application with React 19, TypeScript strict, Tailwind CSS design system tokens, 11 navigation views, 12-step onboarding wizard, theme switcher, and EN/DE i18n.
- Headless CLI (`apps/cli`) sharing core workspace logic.
- Background scheduler, system tray integration, autostart management, and secure OS credential vault storage.
- Comprehensive unit tests (`cargo test`, `vitest run`) and Playwright E2E browser tests across multiple viewports and color schemes.
- Anti-slop and design craft validation passing across all code, documentation, and UI surfaces.
