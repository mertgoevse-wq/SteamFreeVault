# Project Aurora roadmap

Status legend: `VERIFIED`, `IN_PROGRESS`, `NOT_STARTED`, `UNSUPPORTED`.
Legacy milestones R01-R28 form the v1 SteamFreeVault core (Steam discovery, SQLite WAL storage, keyring vault, assisted claim safety, 11-view React desktop UI, 8 WCAG AA themes, Playwright suite).

## Phase A: Foundation (`VERIFIED`)

- Reality audit and truthful tracking updates (`docs/REALITY_AUDIT.md`, `docs/FEATURE_MATRIX.md`).
- Price safety (`PriceStatus`, integer minor units, `OfferKind`, `OfferEvidence`) and SSRF/redirect/body-cap HTTP hardening.
- Unified 9-provider `ProviderRegistry::build_shared`, 11-capability `StoreCapabilityRegistry`, and `StoreDoctorReport`.
- Aurora GameDNA identity engine (`sfv-core::gamedna`) and Aurora SQLite schema (`20261218000001_aurora_platform.sql`).
- Version alignment (`2.0.0-beta.1`) preserving `com.steamfreevault.app` app ID and keyring compatibility.
- Idempotent README updater and deduplicated CSS/design-system tokens.

## Phase B: Core product (`IN_PROGRESS`)

- Claim Sentinel 13-check gate and persistent `claim_evidence_history` (AutoClaim remains `UNSUPPORTED`).
- Vault Passport multi-account management and Aurora local profiles.
- Duplicate Intelligence (7 warning states, cross-store/edition awareness).
- DLC Guardian 2.0 (same-store/account verification, orphan detection, edition comparison).
- Bundle Intelligence analyzer and comparison.
- Opportunity Radar (10 views), Deadline Intelligence, and Notification Center.

## Phase C: Intelligence (`IN_PROGRESS`)

- Aurora Deal Agent and explainable `GameFit` scoring.
- Aurora Hardware Lab (host detection, multi-profile, Dell Latitude 5530 i5-1245U preset).
- Aurora Backlog Studio and PlayNext session/mood recommender.
- Aurora Collection Atlas, Vault Doctor (11 health checks + undo), Time Machine price history, Value Tracker, Game Journal, and local Concierge query router.
- `aurora` CLI binary alias with JSON/table modes sharing Rust core rules.

## Phase D: Experience (`IN_PROGRESS`)

- Universal Game Wall 2.0 (7 views, virtualized and benchmarked up to 50,000 synthetic entries).
- Aurora Game Cinema theater mode and 1 GB LRU safe media cache pipeline.
- Complete sidebar IA, Command Palette, personalizable Home dashboard, 10-step Onboarding, Ambient and Eco/Balanced/Immersive performance modes, Aurora Studio themes, and full EN/DE i18n.

## Phase E: Brand and showcase (`IN_PROGRESS`)

- Nano Banana dark-vault brand master assets and reproducible `scripts/build_assets.py` exports.
- Screenshot Factory at 1280x800, 1920x1080, and 2560x1440.
- Interactive 3D product website (`apps/website/`) and GitHub Pages workflow.
- 11-language GitHub README Suite 3.0 and validation tests.
- BRAG 9-scene product video (`brag-output/`) and open-source community docs.

## Phase F: Release engineering (`NOT_STARTED`)

- Real host and scale benchmarks (`docs/PERFORMANCE_REPORT.md`).
- Independent security and unslop audits (`docs/SECURITY_REVIEW.md`, `docs/UNSLOP_AUDIT.md`, `cargo deny check`).
- Windows, Linux, and macOS CI/release workflows, native packaging smoke tests, `SHA256SUMS.txt`, SBOM, and honest signing blocker reporting (`docs/BLOCKERS.md`).
