# Security policy

SteamFreeVault handles Steam account identifiers, optional third-party API credentials, local offer history, and external store links. This policy defines supported releases, private vulnerability reporting, and the security boundaries enforced in the codebase.

## Supported versions

Security updates apply only to the current release line. Older pre-release snapshots receive no backports.

| Version | Supported | Notes |
|---|---|---|
| 1.0.x | Yes | Active Windows and Linux release branch |
| < 1.0.0 | No | Pre-release development builds |

## Reporting a vulnerability

Report security vulnerabilities privately through [GitHub Security Advisories](https://github.com/mertgoevse-wq/SteamFreeVault/security/advisories/new). Do not open public GitHub issues or pull requests for unpatched flaws.

Include these details in your advisory so maintainers can reproduce and isolate the problem:

1. Affected component (`steamfreevault` CLI, `steamfreevault-desktop`, or a workspace crate under `crates/`).
2. Version tag or commit hash, plus operating system and architecture.
3. Step-by-step reproduction notes or a minimal proof of concept.
4. Impact assessment (such as credential disclosure, URL guard bypass, or IPC privilege escalation).

Maintainers acknowledge reports in the advisory thread, validate fixes against regression tests before merging, and publish patched binaries with updated checksums in `SHA256SUMS.txt`.

## Security controls overview

SteamFreeVault isolates every security invariant inside shared Rust crates (`crates/sfv-core`, `crates/sfv-auth`, `crates/sfv-storage`, `crates/sfv-providers`, `crates/sfv-claims`, and `crates/sfv-scheduler`) so the desktop host and CLI execute identical checks.

| Control area | Mechanism | Code location |
|---|---|---|
| Credential storage | `OsKeyringVault` via `keyring` (`windows-native`, `sync-secret-service`) and `HeadlessEnvVault` with zero plaintext disk fallback | `crates/sfv-auth/src/vault.rs` |
| Steam authentication | OpenID 2.0 loopback verification (`127.0.0.1`, 128-bit `sfv_nonce`, `check_authentication`) with external browser checkout | `crates/sfv-auth/src/openid.rs`, `crates/sfv-auth/src/session.rs` |
| Storefront and feed URLs | `validate_external_url` host and path allowlist; `validate_feed_url` HTTPS and private-IP SSRF checks | `crates/sfv-core/src/url_guard.rs` |
| Claim eligibility | `AUTO_CLAIM_UNSUPPORTED` policy gate; zero-price verification, expiration, and base-game ownership checks | `crates/sfv-core/src/classify.rs`, `crates/sfv-claims/` |
| Local persistence | Bundled SQLite with parameterized `rusqlite` queries (`params!`) and integrity-checked backup/restore | `crates/sfv-storage/src/` |
| Log hygiene | `RedactingWriter` and `redact_secrets` masking API tokens, session cookies, and OpenID signatures | `crates/sfv-core/src/logging.rs` |
| Desktop IPC boundary | Tauri v2 least-privilege permissions (`capabilities/default.json`) without frontend shell execution | `apps/desktop/src-tauri/capabilities/default.json` |
| Memory and build safety | `unsafe_code = "forbid"`, denied `unwrap`/`expect`/`panic` lints, `cargo audit`, `cargo deny check`, and `gitleaks` | `Cargo.toml`, `deny.toml`, `.github/workflows/ci.yml` |
| Release verification | Ed25519 Tauri updater signatures (when configured), CycloneDX SBOM, and `SHA256SUMS.txt` | `.github/workflows/release.yml` |

For the complete 16-vector analysis, read the [SteamFreeVault threat model](docs/THREAT_MODEL.md).

## Out-of-scope credentials and browser data

SteamFreeVault does not ask for, store, or process Steam account passwords, Steam Guard TOTP tokens, or browser cookies such as `steamLoginSecure` and `sessionid`. Assisted claiming opens validated `https://store.steampowered.com/` or `steam://store/<app_id>` links in the user's own external browser; automatic claiming (`AutoClaim`) stays disabled until Valve provides an authorized third-party claiming API.
