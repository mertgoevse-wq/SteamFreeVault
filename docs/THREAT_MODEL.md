# SteamFreeVault threat model

Last updated: 2026-12-16
Target version: v1.0.0

## System trust boundaries

SteamFreeVault splits responsibilities across four trust boundaries so untrusted external feeds and frontend WebView code cannot reach OS secrets, shell execution, or automated Steam account actions directly:

1. Untrusted external inputs: GamerPower JSON payloads, IsThereAnyDeal responses, Steam Storefront JSON, custom RSS/Atom/JSON feeds, and OpenID callback query strings.
2. Frontend WebView (`apps/desktop/src`): React UI running inside WebView2 (Windows) or WebKitGTK (Linux) under least-privilege Tauri v2 capabilities.
3. Rust core and storage (`crates/sfv-*` and `apps/desktop/src-tauri`): domain classifier, URL allowlist guard, SQLite repository, claim safety gates, and OS keyring adapter.
4. External privileged contexts: OS credential vault (`Windows Credential Manager` / Linux `Secret Service`), GitHub Actions release signing environment, and the user's own authenticated browser for Steam Store checkout.

## Protected assets

| Asset | Sensitivity | Storage and lifetime |
|---|---|---|
| Steam Web API credential (`SteamWebApiKey`) | High | Stored in OS keyring (`OsKeyringVault`) or process env (`SFV_STEAM_API_KEY`); deleted on disconnect |
| IsThereAnyDeal API credential (`ItadApiKey`) | Medium | Stored in OS keyring (`OsKeyringVault`) or process env (`SFV_ITAD_API_KEY`); deleted on disconnect |
| Steam OpenID `steam_id64` and `persona_name` | Low | Public 64-bit SteamID stored locally in SQLite `auth_state` table |
| Local database (`steamfreevault.db`) and backups | Medium | Local filesystem (`ProjectDirs`, `./data`, or `SFV_DATA_DIR`); zero remote sync |
| Updater private signing material (`TAURI_SIGNING_PRIVATE_KEY`) | High | Stored only in GitHub Actions release secrets; never distributed in source or artifacts |

## Threat matrix and mitigations (Section 20)

Every threat vector identified for SteamFreeVault maps to implemented controls across the Rust workspace, Tauri configuration, and CI/CD release pipeline.

| # | Threat vector | Attack scenario | Mitigating controls | Verification and code path |
|---|---|---|---|---|
| 1 | Credential theft | Reading plaintext API credentials from config files, SQLite, or backups | `OsKeyringVault` uses `keyring` (`windows-native` and `sync-secret-service`). `HeadlessEnvVault` reads `SFV_STEAM_API_KEY` and `SFV_ITAD_API_KEY` without writing plaintext disk files. Steam passwords and Steam Guard codes are never collected. | `crates/sfv-auth/src/vault.rs`; `crates/sfv-auth/tests/auth_tests.rs` |
| 2 | Session theft | Extracting `steamLoginSecure` or `sessionid` cookies to impersonate a user | `openid.rs` runs Steam OpenID 2.0 identity sign-in only. Store checkout runs exclusively in the user's external browser (`EXTERNAL_BROWSER_ONLY`), and `AutoClaim` stays disabled (`AUTO_CLAIM_UNSUPPORTED`). | `crates/sfv-auth/src/openid.rs`; `crates/sfv-core/src/domain.rs` |
| 3 | Supply chain attacks | Compromised Cargo/npm packages, untrusted git sources, or poisoned build scripts | Root `Cargo.lock` and `apps/desktop/pnpm-lock.yaml` pin exact dependency trees. `deny.toml` sets `unknown-registry = "deny"` and `unknown-git = "deny"`. CI pins major GitHub Action tags and runs `gitleaks`. Development skills in `.claude/skills/` never ship in runtime binaries. | `deny.toml`; `.github/workflows/ci.yml`; `.github/workflows/release.yml` |
| 4 | Insecure dependencies | Known CVEs or unsafe Rust blocks inside workspace crates | Workspace `Cargo.toml` sets `unsafe_code = "forbid"` and denies `unwrap_used`, `expect_used`, and `panic`. CI executes `cargo audit` and `cargo deny check`; Dependabot tracks `cargo`, `npm`, and `github-actions` weekly. | `Cargo.toml`; `.github/dependabot.yml`; `.github/workflows/ci.yml` |
| 5 | Manipulated API responses | Malicious or malformed JSON claiming a paid title is free, or SSRF via custom feed URLs | Typed `serde` parsing rejects unexpected shapes. `SteamStoreProvider::enrich_offer` cross-checks third-party offers against `store.steampowered.com/api/appdetails`. `classify_offer` and `evaluate_claim_eligibility` reject `current_price_cents = Some(1)`, `None`, `FreeWeekend`, `Demo`, `Playtest`, and `AmbiguousLicense`. `validate_feed_url` blocks non-HTTPS schemes, `localhost`, `127.0.0.1`, `::1`, `.local`, and private/link-local IPs. | `crates/sfv-providers/src/`; `crates/sfv-core/src/classify.rs`; `crates/sfv-core/src/url_guard.rs` |
| 6 | Manipulated store links | Crafted `steam://install/`, `steam://run/`, `javascript:`, `http://`, or `/checkout/addfreelicense/` links | `validate_external_url` permits only `steam://store/<digits>` or `https://` URLs on `ALLOWED_HTTPS_HOSTS` (`store.steampowered.com`, `steamcommunity.com`, `www.gamerpower.com`, `gamerpower.com`, `isthereanydeal.com`, `steamdb.info`, `github.com`), with `store.steampowered.com` paths restricted to `/app/<id>`, `/sub/<id>`, `/bundle/<id>`, and `/account/licenses`. | `crates/sfv-core/src/url_guard.rs` |
| 7 | Phishing | Homograph or lookalike domains (`store.steampowered.com.evil.example`) or spoofed OpenID callbacks | Exact lowercase host equality against `ALLOWED_HTTPS_HOSTS` rejects subdomain spoofing and embedded `user:pass@` authority tricks. `bind_loopback_listener` binds `127.0.0.1:0` with a 128-bit `sfv_nonce` CSRF token (`generate_csrf_nonce`) and validates `openid.mode=check_authentication` (`is_valid:true`) directly against `STEAM_OPENID_ENDPOINT`. | `crates/sfv-core/src/url_guard.rs`; `crates/sfv-auth/src/openid.rs` |
| 8 | XSS (cross-site scripting) | Script injection from untrusted offer titles, descriptions, or feed summaries into the desktop UI | React JSX escapes interpolated strings by default without `dangerouslySetInnerHTML`. Tauri `tauri.conf.json` enforces Content Security Policy without remote script origins, and all backend domain models treat offer descriptions as plain text. | `apps/desktop/src/`; `apps/desktop/src-tauri/tauri.conf.json` |
| 9 | Command injection | Shell execution triggered by crafted offer metadata, titles, or file paths | Least-privilege Tauri capabilities exclude shell execution permissions. External URLs open only via `validate_external_url` before passing to the system URL opener, and CLI operations invoke direct Rust APIs without shell string interpolation. | `apps/desktop/src-tauri/capabilities/default.json`; `crates/sfv-core/src/url_guard.rs` |
| 10 | Path traversal | `..` segments in URLs, untrusted backup files, or uncontrolled data directories | `validate_external_url` blocks `..` path segments. `AppPaths` confines storage to `ProjectDirs`, `exe_dir/data` (with `portable.marker`), or `SFV_DATA_DIR`. `VaultStore::restore_backup_into` verifies source existence, `PRAGMA integrity_check`, and `offers` table schema before copying into `live_db_path`. | `crates/sfv-core/src/url_guard.rs`; `crates/sfv-core/src/paths.rs`; `crates/sfv-storage/src/backup.rs` |
| 11 | SQL injection | Malicious offer titles, search strings, or provider IDs manipulating SQLite statements | Every read and write query in `crates/sfv-storage` binds inputs with parameterized `rusqlite` `params![...]` placeholders. Dynamic SQL string formatting of untrusted input is absent across the repository. | `crates/sfv-storage/src/` |
| 12 | Insecure IPC | Compromised WebView content invoking privileged filesystem, shell, or state mutations | `apps/desktop/src-tauri/capabilities/default.json` limits frontend permissions to required Tauri APIs only. Backend IPC commands enforce Rust-side eligibility, URL, and `ClaimMode` checks instead of trusting frontend arguments. | `apps/desktop/src-tauri/capabilities/default.json`; `crates/sfv-claims/` |
| 13 | Insecure auto-updates | Man-in-the-middle update substitution or unauthorized unsigned binary replacement | Tauri v2 updater requires Ed25519 signature verification against the embedded public verification string when `TAURI_SIGNING_PRIVATE_KEY` signs release bundles. Automatic update checks are toggleable (`auto_check_updates` in `AppSettings`). | `.github/workflows/release.yml`; `crates/sfv-core/src/domain.rs` |
| 14 | Tampered release files | Corrupted or altered `.exe`, `.msi`, `.zip`, `.AppImage`, `.deb`, `.rpm`, or `.tar.gz` downloads | `release.yml` generates `SHA256SUMS.txt` over every artifact plus a CycloneDX SBOM (`SteamFreeVault-SBOM.cdx.json`) in the `publish-release` job. Installation guides document verification commands before launch. | `.github/workflows/release.yml`; `INSTALLATION-EN.md`; `INSTALLATION-DE.md` |
| 15 | Logfile leaks | Secrets, API headers, or OpenID signatures written into diagnostic logs | `init_logging` wraps the daily file appender in `RedactingMakeWriter` (`RedactingWriter`), running `redact_secrets` over every written buffer to mask `api_key`, `itad-api-key`, `sessionid`, `steamloginsecure`, `authorization`, `token`, `password`, `secret`, and `openid.sig`. | `crates/sfv-core/src/logging.rs`; `crates/sfv-claims/tests/` |
| 16 | Unauthorized actions | Unintended real claims, paid purchases, infinite retry loops, or concurrent database corruption | `ClaimMode::AutoClaim` is blocked (`AutoClaimUnsupported`). `evaluate_claim_eligibility` rejects non-zero/missing prices, expired offers, excluded categories, missing base games (`BaseGameRequired`), and `attempts >= max_retries`. `DryRunClaimProvider` and `MockClaimProvider` isolate `is_simulated = true` entries from real savings. `ScanLock` (`fs2` lock on `scan.lock`) stops parallel desktop/CLI scans. | `crates/sfv-claims/`; `crates/sfv-scheduler/` |

## Security invariants enforced by automated tests

CI rejects merges whenever workspace tests fail for these invariants:

1. `crates/sfv-core`: `url_guard` tests verify rejection of `steam://install/`, `steam://run/`, `javascript:`, `http://`, embedded credentials, `/checkout/addfreelicense/`, and lookalike hosts; `classify` tests reject `current_price_cents = Some(1)` and `None`; `logging` tests verify secret redaction.
2. `crates/sfv-auth`: OpenID tests validate `is_valid:true`, signature rejection, and CSRF nonce checks; `HeadlessEnvVault` and `InMemorySecretStore` verify zero plaintext disk files.
3. `crates/sfv-claims`: safety gate tests verify rejection of 1-cent offers, unknown prices, temporary licenses, missing DLC base games, unallowlisted URLs, `AutoClaim`, retry caps, and isolation of `is_simulated = true` records.
4. `crates/sfv-storage`: parameterized CRUD, WAL integrity checks, and backup/restore validation tests pass without data corruption.
