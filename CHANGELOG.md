# Changelog

All notable changes to SteamFreeVault are documented in this file.
Format follows Keep a Changelog and Semantic Versioning.

## [Unreleased]

### Added
- Initialized repository governance, MIT license, roadmap, and architecture decision records.
- Audited all 16 reference and anti-slop repositories with pinned GitHub commit SHAs in `docs/RESEARCH.md` and `docs/THIRD_PARTY_NOTICES.md`.
- Configured project-local anti-slop rules under `.claude/skills/`, `CLAUDE.md`, `AGENTS.md`, `unslop.palette.json`, `unslop.style.json`, and `docs/DESIGN_SYSTEM.md`.
- Generated brand logo, README banner, onboarding backdrop, header surface, and empty-vault assets with Tauri and Linux icon sets (`scripts/build_assets.py`).
