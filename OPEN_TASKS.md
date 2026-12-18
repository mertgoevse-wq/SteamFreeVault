# Open tasks

Status legend: `[x]` verified, `[~]` in progress, `[ ]` open.

## Phase A: Foundation

- [x] Fix Tauri provider registration (`OfferProvider` on all 9 providers via `ProviderRegistry::build_shared`).
- [x] Replace missing-price `unwrap_or(0)` and fabricated `"USD"` defaults with `PriceStatus`, float-free minor-unit parsing, and `OfferEvidence`.
- [x] Harden store HTTP client (`GuardedResolver`, `https_only(true)`, `no_proxy()`, redirect validation, 4 MiB response cap).
- [x] Implement 11-capability `StoreCapabilityRegistry`, `StoreDoctorReport`, `GameDna`, and migration `20261218000001_aurora_platform.sql`.
- [x] Fix swapped `?19`/`?20` SQL parameters in `crates/sfv-storage/src/offers.rs`.
- [x] Synchronize workspace, Tauri, and frontend manifests to `2.0.0-beta.1` while keeping `com.steamfreevault.app`.
- [x] Make `scripts/update_readmes.py` idempotent and deduplicate `tokens.css` and `docs/DESIGN_SYSTEM.md`.

## Phase B: Core product

- [ ] Extend `sfv-claims` into Claim Sentinel (13 safety checks + `claim_evidence_history` persistence).
- [ ] Implement Duplicate Intelligence (`sfv-core::duplicates`), DLC Guardian 2.0, and Bundle Analyzer (`sfv-core::bundles`).
- [ ] Wire Vault Passport, Opportunity Radar (10 views), and Notification Center through Tauri IPC and desktop UI.

## Phase C: Intelligence and CLI

- [ ] Implement Deal Agent (`GameFit`), Hardware Lab (host detector + Dell Latitude 5530 preset), Backlog Studio & PlayNext, Vault Doctor (11 checks + undo), Time Machine, Value Tracker, Game Journal, Concierge (with prompt-injection guard), and 1 GB LRU media cache.
- [ ] Add `aurora` CLI binary alias and subcommands (`discover`, `library`, `accounts`, `offers`, `wishlist`, `duplicates`, `dlc`, `bundles`, `hardware`, `backlog`, `health`, `claim`, `export`, `backup`, `doctor`) with JSON/table output.

## Phase D: Desktop experience

- [ ] Upgrade desktop sidebar IA, Command Palette, personalizable Home dashboard, and 10-step Onboarding.
- [ ] Implement virtualized Universal Game Wall 2.0 (7 modes, tested up to 50,000 synthetic entries) and Game Cinema theater mode.
- [ ] Implement Ambient/Performance modes (`Eco`, `Balanced`, `Immersive`), Aurora Studio themes, `ViewStateBoundary` 6 states, and EN/DE i18n parity.

## Phase E: Brand, website, video, and docs

- [ ] Generate and visually verify Nano Banana dark-vault brand masters (`readme-banner`, `logo-master`, `website-hero`, `onboarding-backdrop`, `menu-header-bg`, `empty-vault-illustration`).
- [ ] Build interactive 3D Digital Vault website in `apps/website/` with WebGL fallback, reduced-motion, EN/DE toggle, and `.github/workflows/pages.yml`.
- [ ] Add community and architecture docs (`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SUPPORT.md`, GitHub templates, `docs/*`).
- [ ] Run Screenshot Factory (`1280x800`, `1920x1080`, `2560x1440`), render BRAG 9-scene product video, and upgrade all 11 `README*.md` files.

## Phase F: Release engineering

- [ ] Run real scale and host benchmarks and record results in `docs/PERFORMANCE_REPORT.md`.
- [ ] Run independent security and unslop audits (`docs/SECURITY_REVIEW.md`, `docs/UNSLOP_AUDIT.md`).
- [ ] Update `.github/workflows/ci.yml` and `release.yml`, run native packaging smoke tests, and document any signing/certificate blockers in `docs/BLOCKERS.md`.
