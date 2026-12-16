# Architecture decision records

## ADR-001: Tauri v2 + Rust workspace shared with headless CLI

Status: Accepted

Context:
SteamFreeVault requires a low-footprint native desktop client (Windows WebView2 and Linux WebKitGTK) plus a headless CLI (`steamfreevault`) that runs on servers and Raspberry Pi 400 without a display server or Node.js runtime.

Decision:
Place all domain rules, SQLite persistence, HTTP discovery providers, authentication, claim eligibility validation, and scheduling inside pure Rust workspace crates (`crates/sfv-*`). Both `apps/desktop/src-tauri` and `apps/cli` link directly against these crates.

Consequences:
Zero duplication of discovery, classification, or safety rules between desktop and CLI. Headless CLI compiles without GUI or WebKit dependencies.

## ADR-002: Bundled Rusqlite over SQLx for local SQLite storage

Status: Accepted

Context:
The application is local-first, offline-readable, and targets Windows x64, Linux x86_64, and Linux ARM64 without external database services.

Decision:
Use `rusqlite` with the `bundled` feature and explicit versioned SQL migrations managed in `crates/sfv-storage`.

Consequences:
Zero runtime dependency on system `libsqlite3` versions across Debian, Fedora, Arch, and Windows. Synchronous WAL-mode reads/writes wrapped in clean repository methods remain deterministic and fast to test.

## ADR-003: Auto-Claim blocker documentation and Assisted Claim Queue design

Status: Accepted

Context:
Valve's official Steam Web API (`api.steampowered.com`) provides identity verification (OpenID 2.0) and public library queries (`IPlayerService/GetOwnedGames`), but provides no officially authorized public API for third-party applications to automatically claim free store licenses. Endpoints such as `store.steampowered.com/checkout/addfreelicense/` and CM `ClientRequestFreeLicense` are undocumented internal endpoints that require full Store session cookies or Steam client impersonation, which operates outside official third-party API authorization and touches Steam Subscriber Agreement automation clauses.

Decision:
1. Separate Steam capabilities strictly into identity, library sync, store session (external system browser only), and auto-claim permission.
2. Disable real `AutoClaim` in production (`AUTO_CLAIM_UNSUPPORTED`) with transparent documentation in the UI, CLI, and `docs/RESEARCH.md`.
3. Deliver a full `Monitoring` mode and a multi-item sequential `AssistedClaim` queue that re-verifies zero price, checks ownership/base-game prerequisites, opens the validated Steam Store page in the user's authenticated system browser, and verifies resulting library ownership where authorized.
4. Keep the `ClaimProvider` trait clean and include `DryRunClaimProvider` and `MockClaimProvider` strictly isolated with `is_simulated = true` for automated CI verification.

Consequences:
Zero risk of triggering Valve anti-automation bans, zero cookie scraping, and honest capability reporting while preserving extensibility if Valve publishes an authorized OAuth license-claim scope in the future.
