# Open tasks (Phase 2: Universal Multi-Store Gaming Vault & Claim Engine)

## Phase 2 Tasks
- [x] Milestone 14: Universal Data Model & Migration (`sfv-core` / `sfv-storage`)
  - Extend offer and library structures to support store source identifiers (`steam`, `epic`, `gog`, `amazon`, `itch`, `indiegala`).
  - Add SQLite database migration `20261216000001_universal_vault.sql`.
- [x] Milestone 15: Universal Store Adapter Registry (`sfv-providers`)
  - Implement extensible store provider trait and adapter registry.
  - Add robust unit and integration tests (`registry_test.rs`).
- [x] Milestone 16: Epic Games Store Vertical Integration
  - Epic free weekly games provider & assisted claim flow (`epic.rs`).
- [x] Milestone 17: GOG Vertical Integration
  - GOG giveaways & store integration (`gog.rs`).
- [x] Milestone 18: Amazon Gaming & itch.io Integration
  - Prime Gaming offers and itch.io free asset tracking (`amazon.rs`, `itch.rs`, `indiegala.rs`).
- [x] Milestone 19: Desktop UI Store Filtering & Multi-Store Dashboard
  - Update multi-store adapters and unit tests (`multistore_adapters_test.rs`).
- [x] Milestone 20: Phase 2 Security Review, Integration Tests, and Release
  - End-to-end security review, threat model update, and workspace test validation (`cargo test --workspace`).

## Maintenance (v1 CI remediation)

- [x] Restore green `Security Audit & Secret Scan` job on `main`
  - Allow `CDLA-Permissive-2.0` (via `webpki-roots`/`reqwest`) in `deny.toml`.
  - Acknowledge `RUSTSEC-2026-0543` (`chrono` informational-unmaintained); migration tracked in `docs/BLOCKERS.md`.
- [ ] Merge open Dependabot PRs into `main` and remove the merged branches.

## Maintenance (v1 CI remediation)

- [x] Restore green `Security Audit & Secret Scan` job on `main`
  - Allow `CDLA-Permissive-2.0` (via `webpki-roots`/`reqwest`) in `deny.toml`.
  - Acknowledge `RUSTSEC-2026-0543` (`chrono` informational-unmaintained); migration tracked in `docs/BLOCKERS.md`.
- [ ] Merge open Dependabot PRs into `main` and remove the merged branches.
