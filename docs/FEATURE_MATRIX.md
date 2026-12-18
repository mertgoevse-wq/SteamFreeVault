# Feature matrix

Allowed states: `NOT_STARTED`, `IN_PROGRESS`, `IMPLEMENTED`, `INTEGRATED`, `TESTED`, `VERIFIED`, `RELEASED`, `BLOCKED`, `UNSUPPORTED`.

| Area | Feature | State | Evidence / notes |
| --- | --- | --- | --- |
| Foundation | Typed `PriceStatus` and float-free minor-unit parser | `VERIFIED` | `crates/sfv-core/src/price.rs`, `offer_intelligence_test.rs` |
| Foundation | Typed `OfferKind`, `OfferTrustLevel`, `OfferEvidence` | `VERIFIED` | `crates/sfv-core/src/offer_type.rs`, `universal_offer.rs` |
| Foundation | Hardened store HTTP client (SSRF, redirect, 4 MiB cap) | `VERIFIED` | `crates/sfv-providers/src/http.rs`, `price_and_http_safety_test.rs` |
| Foundation | Shared 9-provider registry and Store Doctor isolation | `VERIFIED` | `crates/sfv-providers/src/registry.rs`, `store_doctor_test.rs`, `aurora_commands.rs` |
| Foundation | 11-capability truthful store matrix (`StoreCapabilityRegistry`) | `VERIFIED` | `crates/sfv-providers/src/capabilities.rs`, `registry_test.rs`, `StoreDoctorView.tsx` |
| Foundation | Aurora GameDNA identity engine (11 relations, 5 states, undo) | `VERIFIED` | `crates/sfv-core/src/gamedna.rs`, `gamedna_test.rs` |
| Foundation | Aurora SQLite platform migration (`20261218000001_aurora_platform.sql`) | `VERIFIED` | 19 new tables, `aurora_migrations_test.rs`, `aurora_intelligence_test.rs` |
| Foundation | Multi-account OS keyring (`apple-native`, `AccountToken`) | `VERIFIED` | `crates/sfv-auth/src/vault.rs`, `auth_tests.rs` |
| Security | Steam AutoClaim and non-Steam AutoClaim | `UNSUPPORTED` | Permanently disabled (`AUTO_CLAIM_UNSUPPORTED`) |
| Security | Claim Sentinel 13-check gate and Claim Evidence History | `VERIFIED` | `crates/sfv-claims/src/sentinel.rs`, `claim_sentinel_test.rs`, `aurora_commands.rs`, `ClaimSentinelView.tsx` |
| Core | Universal Game Wall 2.0 (7 modes, virtualized to 50k entries) | `VERIFIED` | `GameWallView.tsx`, `GameWallView.test.tsx` (< 120 DOM nodes at 50k) |
| Core | Vault Passport and Aurora local profiles | `VERIFIED` | `aurora_accounts.rs`, `aurora_commands.rs`, `VaultPassportView.tsx` |
| Core | Duplicate Intelligence (7 warning states) | `VERIFIED` | `crates/sfv-core/src/duplicates.rs`, `duplicates_and_dlc_test.rs`, `DuplicatesView.tsx` |
| Core | DLC Guardian 2.0 and factual Edition Comparison | `VERIFIED` | `crates/sfv-core/src/dlc.rs`, `duplicates_and_dlc_test.rs`, `DlcGuardianView.tsx` |
| Core | Bundle Intelligence Analyzer | `VERIFIED` | `crates/sfv-core/src/bundles.rs`, `bundles_deals_value_test.rs`, `BundlesView.tsx` |
| Core | Opportunity Radar (10 lenses) and Notification Center | `VERIFIED` | `VaultRadarView.tsx`, `NotificationsView.tsx`, `aurora_commands.rs` |
| Intelligence | Aurora Deal Agent and explainable `GameFit` scoring | `VERIFIED` | `crates/sfv-core/src/deal_agent.rs`, `bundles_deals_value_test.rs`, `DealsView.tsx` |
| Intelligence | Aurora Hardware Lab (host probe + Dell Latitude 5530 preset) | `VERIFIED` | `crates/sfv-core/src/hardware.rs`, `hardware_playnext_doctor_test.rs`, `HardwareLabView.tsx` |
| Intelligence | Aurora Backlog Studio and PlayNext | `VERIFIED` | `crates/sfv-core/src/playnext.rs`, `BacklogStudioView.tsx`, `PlayNextView.tsx` |
| Intelligence | Aurora Collection Atlas | `VERIFIED` | `CollectionAtlasView.tsx`, `AuroraViews.test.tsx` |
| Intelligence | Aurora Vault Doctor (11 checks + reversible undo) | `VERIFIED` | `crates/sfv-core/src/vault_doctor.rs`, `aurora_commands.rs`, `VaultDoctorView.tsx` |
| Intelligence | Aurora Time Machine and Value Tracker | `VERIFIED` | `price_history.rs`, `value_tracker.rs`, `DealsView.tsx` |
| Intelligence | Aurora Concierge (local query engine + prompt-injection sanitizer) | `VERIFIED` | `crates/sfv-core/src/concierge.rs`, `concierge_and_media_cache_test.rs`, `CommandPalette.tsx` |
| Intelligence | Aurora Game Journal and Year in Gaming | `VERIFIED` | `aurora_intelligence.rs`, `aurora_commands.rs`, `GameJournalView.tsx` |
| CLI | Shared `aurora` and `steamfreevault` CLI subcommands | `VERIFIED` | `apps/cli/src/aurora_commands.rs`, `aurora_cli_tests.rs`, release `aurora.exe` smoke tested |
| Experience | Aurora Game Cinema and 1 GiB LRU safe media cache | `VERIFIED` | `crates/sfv-core/src/media_cache.rs`, `aurora_commands.rs`, `GameCinemaView.tsx` |
| Experience | 22-view Aurora navigation, personalizable Home, 10-step Onboarding | `VERIFIED` | `Sidebar.tsx`, `OverviewView.tsx`, `OnboardingWizard.tsx`, `App.test.tsx`, `AuroraViews.test.tsx` |
| Experience | Aurora Studio themes (8 WCAG AA themes + Ambient + Eco/Balanced/Immersive) | `VERIFIED` | `palette-check.mjs` (96/96), `auroraPreferences.test.ts`, `SettingsView.tsx` |
| Brand | Nano Banana 3 brand masters, Tauri icons, provenance ledger | `VERIFIED` | 6 masters visually inspected, 80 manifest entries, `docs/ASSET_PROVENANCE.md` |
| Showcase | Screenshot Factory (`1280x800`, `1920x1080`, `2560x1440`) | `VERIFIED` | 42 captures via `screenshot-factory.spec.ts` (56/56 Playwright passed) |
| Showcase | 11-language GitHub README Suite 3.0 | `VERIFIED` | `tools/readme-check.mjs` + `tests/test_readme_updater.py` |
| Showcase | Interactive 3D product website and GitHub Pages workflow | `VERIFIED` | `apps/website/` (7/7 Vitest, build exit 0), `.github/workflows/pages.yml` |
| Showcase | BRAG 9-scene product video (45 s MP4 + poster + VTT captions) | `VERIFIED` | Rendered locally (`3.23 MB` MP4, `139.9 kB` poster, `brag-output/aurora-subtitles.vtt`) |
| Showcase | Open-source community docs and GitHub templates | `VERIFIED` | 16 files (`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SUPPORT.md`, templates, `docs/*`) |
| Release | Dependency, security, and performance audits | `VERIFIED` | `cargo deny check` exit 0, `docs/PERFORMANCE_REPORT.md`, `docs/SECURITY_REVIEW.md`, `docs/UNSLOP_AUDIT.md` |
| Release | Signed Windows/macOS installers and public GitHub Release publication | `BLOCKED` | No signing/notarization certificates provisioned; remote push awaits user confirmation (`docs/BLOCKERS.md`) |
