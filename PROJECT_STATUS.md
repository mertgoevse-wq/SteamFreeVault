# Project Aurora (formerly SteamFreeVault) status

Current version: `2.0.0-beta.1` (synchronized across `Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, and `apps/desktop/package.json`).
Current phase: Phase A (Foundation) `VERIFIED`; Phase B-E starting via parallel Swarm execution.

## Completed in Phase A

- Fixed Tauri compilation by implementing `OfferProvider` on all five multi-store adapters (`EpicStoreAdapter`, `GogStoreAdapter`, `AmazonGamingAdapter`, `ItchIoAdapter`, `IndieGalaAdapter`) and wiring desktop and CLI through `ProviderRegistry::build_shared`.
- Eliminated missing-price defaults (`unwrap_or(0)` and fabricated `"USD"`) across providers via `PriceStatus`, float-free decimal minor-unit parsing, `OfferKind`, `OfferTrustLevel`, and `OfferEvidence`.
- Hardened outbound store HTTP traffic with `GuardedResolver` SSRF protection, `https_only(true)`, `no_proxy()`, redirect validation, and a 4 MiB bounded response limit (`MAX_HTTP_BODY_BYTES`).
- Built the 11-capability `StoreCapabilityRegistry` and `StoreDoctorReport` with per-provider outage isolation.
- Built the `GameDna` identity graph in `sfv-core` (11 relation types, 5 confidence states, multi-signal corroboration, store-license boundary preservation, and reversible override tokens).
- Fixed swapped SQLite bind parameters (`verification_status` vs `last_verified_at`) in `crates/sfv-storage/src/offers.rs` and added migration `20261218000001_aurora_platform.sql` with 19 Aurora platform tables plus profile/account isolation tests.
- Added macOS Keychain (`apple-native`) and multi-account `SecretKey::AccountToken` support to `sfv-auth`.
- Made `scripts/update_readmes.py` idempotent across all 11 localized `README*.md` files and removed duplicate blocks from `apps/desktop/src/styles/tokens.css` and `docs/DESIGN_SYSTEM.md`.

## Latest verified test and gate outputs

- `cargo fmt --all -- --check` and Tauri fmt check: exit 0
- `cargo clippy --workspace --all-targets -- -D warnings` and Tauri clippy: exit 0
- `cargo test --workspace`: 154 passed, 0 failed
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`: 2 passed, 0 failed
- `pnpm --dir apps/desktop lint`, `typecheck`, `test`, `build`: exit 0 (46 Vitest tests across 6 files)
- `python -B -m unittest tests/test_readme_updater.py`: 3 passed, 0 failed
- `node tools/palette-check.mjs`: 8 themes, 96 contrast checks, 0 failures
- `node tools/asset-check.mjs`: 6 checks passed, 0 failures

## Active gaps and next milestones

- Phase B-C: Claim Sentinel 13-check gate + history, Duplicate Intelligence, DLC Guardian 2.0, Bundle Analyzer, Deal Agent (`GameFit`), Hardware Lab (with Dell Latitude 5530 i5-1245U preset), Backlog Studio & PlayNext, Vault Doctor, Time Machine, Value Tracker, Concierge, Media Cache, and `aurora` CLI alias.
- Phase D: Full Aurora desktop navigation, Game Wall 2.0 (7 modes, virtualized up to 50k entries), Game Cinema, personalizable Home, 10-step Onboarding, Ambient/Performance modes, and EN/DE i18n.
- Phase E: Nano Banana visual masters, Screenshot Factory, 11-language README Suite 3.0, interactive 3D product website, BRAG 9-scene product video, and community documentation.
- Phase F: Real performance benchmarks, independent security/unslop audit, cross-platform CI/packaging, checksums/SBOM, and honest blocker documentation.
