# SteamFreeVault project status

Current milestone: Milestone 16–20 completed (Universal Multi-Store Expansion & Adapters)
Target version: v2.0.0-phase2

## Summary

Phase 2 expansion on branch `feature/universal-gaming-vault`:
- **Universal Multi-Store Core**: `sfv-core`, `sfv-storage`, and `sfv-providers` successfully extended to support Steam, Epic Games Store, GOG, Amazon Gaming, itch.io, and IndieGala.
- **Store Adapters Implemented**: Epic Games Store, GOG, Amazon Prime Gaming, itch.io, and IndieGala freebie adapters fully implemented with capability reporting, discovery, library import, and safe dry-run/assisted claim execution.
- **Strict Invariants Preserved**: Automatic claiming remains strictly disabled for Steam (`AUTO_CLAIM_UNSUPPORTED`), all URL navigations pass `sfv_core::url_guard::validate_external_url`, and credentials remain secured in the OS Credential Vault.
- **Testing**: All 51+ workspace tests passing successfully (`cargo test --workspace`).
- **Anti-Slop & Design**: Applied unslop and design-craft guidelines across all new components and documentation.

## Completed milestones

- Milestone 0-11: Core Steam Free Vault v1.0.0 release.
- Milestone 12: Phase 2 Baseline Security & Architecture Audit (`docs/SECURITY_REVIEW_PHASE2.md`, `docs/UNIVERSAL_VAULT_PLAN.md`).
- Milestone 13: Universal Open Source Research & Unslop Audit Suite.
- Milestone 14: Universal Data Model & Migration (`sfv-core` / `sfv-storage`).
- Milestone 15: Universal Store Adapter Registry & Capability Verification (`sfv-providers`).
- Milestone 16–18: Epic Games Store, GOG, Amazon Gaming, itch.io, and IndieGala Vertical Integrations (`crates/sfv-providers/src/*.rs`).
- Milestone 19–20: Multi-Store Adapters Integration Tests and Security Verification (`cargo test --workspace`).

## Known blockers

- Steam Modus C (Auto-Claim): Valve does not expose an authorized public API to automatically grant free store licenses (`AUTO_CLAIM_UNSUPPORTED`). Assisted Claim Queue and Dry-Run CI simulation proceed cleanly.
- Epic Games & GOG: Authentication flows rely on official store web login and secure OAuth tokens stored exclusively in OS Credential Vault.
- `chrono` is flagged informational-unmaintained (`RUSTSEC-2026-0543`); accepted in `deny.toml` with migration tracked in `docs/BLOCKERS.md`.
- `chrono` is flagged informational-unmaintained (`RUSTSEC-2026-0543`); accepted in `deny.toml` with migration tracked in `docs/BLOCKERS.md`.
