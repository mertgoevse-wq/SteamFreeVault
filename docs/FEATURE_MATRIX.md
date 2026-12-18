# Feature matrix

Allowed states: `NOT_STARTED`, `IN_PROGRESS`, `IMPLEMENTED`, `INTEGRATED`, `TESTED`, `VERIFIED`, `RELEASED`, `BLOCKED`, `UNSUPPORTED`.

| Area | Feature | State | Evidence / notes |
| --- | --- | --- | --- |
| Foundation | Typed `PriceStatus` and float-free minor-unit parser | `VERIFIED` | `crates/sfv-core/src/price.rs`, `offer_intelligence_test.rs` (4 tests) |
| Foundation | Typed `OfferKind`, `OfferTrustLevel`, `OfferEvidence` | `VERIFIED` | `crates/sfv-core/src/offer_type.rs`, `universal_offer.rs` |
| Foundation | Hardened store HTTP client (SSRF, redirect, 4 MiB cap) | `VERIFIED` | `crates/sfv-providers/src/http.rs`, `price_and_http_safety_test.rs` (5 tests) |
| Foundation | Shared 9-provider registry and Store Doctor isolation | `VERIFIED` | `crates/sfv-providers/src/registry.rs`, `store_doctor_test.rs` (2 tests) |
| Foundation | 11-capability truthful store matrix (`StoreCapabilityRegistry`) | `VERIFIED` | `crates/sfv-providers/src/capabilities.rs`, `registry_test.rs` (2 tests) |
| Foundation | Aurora GameDNA identity engine (11 relations, 5 confidence states, undo) | `VERIFIED` | `crates/sfv-core/src/gamedna.rs`, `gamedna_test.rs` (4 tests) |
| Foundation | Aurora SQLite platform migration (`20261218000001_aurora_platform.sql`) | `VERIFIED` | 19 new tables, `aurora_migrations_test.rs` (2 tests) |
| Foundation | Multi-account OS keyring (`apple-native`, `AccountToken`) | `VERIFIED` | `crates/sfv-auth/src/vault.rs`, `auth_tests.rs` (5 tests) |
| Security | Steam AutoClaim | `UNSUPPORTED` | Permanently disabled (`AUTO_CLAIM_UNSUPPORTED`) |
| Security | Non-Steam AutoClaim (Epic, GOG, Amazon, itch, IndieGala) | `UNSUPPORTED` | Permanently disabled (`AUTO_CLAIM_UNSUPPORTED`) |
| Security | Claim Sentinel 13-check gate and Claim Evidence History | `IN_PROGRESS` | Base `sfv-claims` (15 tests); Phase B extends to full 13 checks + history table |
| Core | Universal Game Wall 2.0 (7 modes, virtualization up to 50k entries) | `IN_PROGRESS` | Phase B-D frontend & storage integration |
| Core | Vault Passport and Aurora Profiles UI | `IN_PROGRESS` | Storage layer `VERIFIED`; UI + IPC in Phase B |
| Core | Duplicate Intelligence (7 warning levels) | `NOT_STARTED` | Queued for Phase B |
| Core | DLC Guardian 2.0 and Edition Comparison | `IN_PROGRESS` | Steam base-app detection `VERIFIED`; cross-store/edition UI in Phase B |
| Core | Bundle Intelligence Analyzer | `NOT_STARTED` | Queued for Phase B |
| Core | Aurora Opportunity Radar and Notification Center | `IN_PROGRESS` | Existing Discover + scheduler `VERIFIED`; 10 lenses + center in Phase B |
| Intelligence | Aurora Deal Agent and GameFit scoring | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Hardware Lab (including Latitude 5530 i5-1245U preset) | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Backlog Studio and PlayNext | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Collection Atlas | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Vault Doctor (11 checks + undo) | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Time Machine and Price History | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Value Tracker | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Concierge (local query engine + injection guard) | `NOT_STARTED` | Queued for Phase C |
| Intelligence | Aurora Game Journal and Year in Gaming | `NOT_STARTED` | Queued for Phase C |
| Experience | Aurora Game Cinema and 1 GB LRU safe media pipeline | `NOT_STARTED` | Queued for Phase D |
| Experience | Navigation overhaul, personalizable Home, 10-step Onboarding | `IN_PROGRESS` | 11 existing views `VERIFIED`; Aurora IA in Phase D |
| Experience | Aurora Studio themes (8 WCAG AA themes + Ambient + Eco/Balanced/Immersive) | `IN_PROGRESS` | 8 base themes `VERIFIED` (96 contrast checks); Ambient/Studio in Phase D |
| Brand | Nano Banana branding masters and asset pipeline | `NOT_STARTED` | Queued for Phase E |
| Showcase | Screenshot Factory (1280x800, 1920x1080, 2560x1440) | `NOT_STARTED` | Queued for Phase E |
| Showcase | 11-language GitHub README Suite 3.0 | `IN_PROGRESS` | Idempotency `VERIFIED`; content + visuals upgrade in Phase E |
| Showcase | Interactive 3D product website and GitHub Pages | `NOT_STARTED` | Queued for Phase E |
| Showcase | BRAG 9-scene product video | `IN_PROGRESS` | Legacy 20s composition exists; 9-scene Aurora video in Phase E |
| Release | Cross-platform native builds, CI/CD, SHA256SUMS, SBOM, signing | `NOT_STARTED` | Queued for Phase F |
