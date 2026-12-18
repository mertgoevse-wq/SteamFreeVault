# Reality audit

Audit baseline: commit `1a8b3504b4231d64408f73a1bb87ff20b07fb9a4` on `main`.
Audit update: Phase A foundation verified on `2026-12-18` (pre-release version `2.0.0-beta.1`).

## Discrepancy checklist

1. Nine-provider desktop registry:
   At baseline `1a8b350`, `apps/desktop/src-tauri/src/state.rs` registered five additional store adapters (`EpicStoreAdapter`, `GogStoreAdapter`, `AmazonGamingAdapter`, `ItchIoAdapter`, `IndieGalaAdapter`) that did not implement `OfferProvider`, causing `apps/desktop/src-tauri` to fail compilation.
   Phase A fix: all five adapters now implement `OfferProvider` and are wired through `ProviderRegistry::build_shared` in both desktop (`apps/desktop/src-tauri/src/state.rs`) and CLI (`apps/cli/src/commands.rs`). Epic and GOG parse live public JSON endpoints; Amazon Prime Gaming, itch.io, and IndieGala honestly report `is_configured() == false` and return `ProviderError::NotConfigured` rather than scraping HTML or fabricating zero-price entries.
   Status: `VERIFIED` (Rust workspace + Tauri Clippy and unit/integration tests pass).

2. Epic and multi-store price handling:
   At baseline, missing Epic price fields used `unwrap_or(0)` and missing currencies defaulted to `"USD"`, which could misclassify missing data as free.
   Phase A fix: `sfv-core` adds `PriceStatus` (`Known`, `Unknown`, `Invalid`, `NotApplicable`), float-free `parse_price_minor_units`, `verifiable_savings_minor`, 12-variant `OfferKind`, `OfferTrustLevel`, and `OfferEvidence`. All adapters enforce that a missing or invalid price is never free and an unknown original price never yields a saving.
   Status: `VERIFIED`.

3. Manifest version consistency:
   At baseline, `apps/desktop/src-tauri/tauri.conf.json` and `apps/desktop/package.json` still declared `1.0.0` while `Cargo.toml` declared `2.0.0` with no release artifacts.
   Phase A fix: `Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, and `apps/desktop/package.json` all synchronize to `2.0.0-beta.1` while preserving `"identifier": "com.steamfreevault.app"` so existing SQLite databases and OS keyring entries remain accessible during rebranding.
   Status: `VERIFIED`.

4. GitHub banner visual quality:
   Visual inspection of `assets/brand/readme-banner.png` confirmed harsh neon stripes and tiny bitmap text from programmatic PIL generation.
   Status: `IN_PROGRESS` (queued for Phase E Nano Banana visual asset pipeline and visual inspection).

5. README updater prefix duplication:
   At baseline, `scripts/update_readmes.py` prepended `# Project Aurora` repeatedly on re-runs and broke `tests/test_readme_updater.py`.
   Phase A fix: `scripts/update_readmes.py` is idempotent across all 11 `README*.md` files (`tests/test_readme_updater.py` 3/3 passed).
   Status: `VERIFIED`.

6. GitHub Releases and downloadable installers:
   No `v2.0.0` GitHub Release or cross-platform installer artifacts exist yet; earlier claims of a `2.0.0` public release in `PROJECT_STATUS.md` and `CHANGELOG.md` were untrue and have been corrected to `2.0.0-beta.1`.
   Status: `NOT_STARTED` (Phase F).

7. Prior HTTP 400 security review findings and SQLite bug:
   Phase A hardened outbound provider HTTP clients with `build_store_http_client` (`GuardedResolver`, `https_only(true)`, `no_proxy()`, redirect validation, and 4 MiB `get_text_bounded` cap), fixed swapped SQL parameters (`?19`/`?20` `verification_status` vs `last_verified_at`) in `crates/sfv-storage/src/offers.rs`, and added macOS Keychain support (`apple-native`) plus multi-account token keys in `sfv-auth`.
   Status: `VERIFIED`.

## Verified Phase A measurements

- `cargo fmt --all -- --check`: exit 0
- `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml --all -- --check`: exit 0
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0
- `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings`: exit 0
- `cargo test --workspace`: 154 passed, 0 failed (`sfv-auth` 5, `sfv-claims` 15, `sfv-core` 52, `sfv-providers` 56, `sfv-scheduler` 5, `sfv-storage` 16, `steamfreevault` CLI 5)
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`: 2 passed, 0 failed
- `pnpm --dir apps/desktop lint`, `typecheck`, `test`, `build`: all exit 0 (46 Vitest tests across 6 files)
- `python -B -m unittest tests/test_readme_updater.py`: 3 passed, 0 failed
- `node tools/palette-check.mjs`: 8 themes, 96 contrast checks, 0 failures
- `node tools/asset-check.mjs`: 6 checks passed, 0 failures
