# Security review

Audit date: `2026-12-18`
Version reviewed: `2.0.0-beta.1`

## Verified security invariants

1. Memory safety and panic hygiene:
   - Static scan across `crates/`, `apps/cli/src/`, and `apps/desktop/src-tauri/src/` confirmed `0` `unsafe` code blocks (enforced by `#![forbid(unsafe_code)]`).
   - `cargo clippy --workspace --all-targets -- -D warnings` and `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` exit `0` with `unwrap_used = "deny"`, `expect_used = "deny"`, `panic = "deny"`, `todo = "deny"`, and `unimplemented = "deny"`.

2. Price and claim safety (`sfv-core`, `sfv-providers`, `sfv-claims`):
   - `PriceStatus` (`Known`, `Unknown`, `Invalid`, `NotApplicable`) and float-free minor-unit parsing prevent missing or malformed prices from ever resolving as free.
   - `ClaimSentinel` enforces 13 pre-action checks and logs every decision in `claim_evidence_history`.
   - `AutoClaim` for Steam and all stores without an authorized public claim API remains permanently disabled (`AUTO_CLAIM_UNSUPPORTED`).
   - Opening a store page never sets `ownership_confirmed = true`.

3. Network and URL hardening (`sfv-core::url_guard`, `sfv-providers::http`):
   - Outbound provider HTTP clients use `GuardedResolver` DNS screening (blocking loopback, link-local, RFC 1918, carrier-grade NAT, and mapped IPv6 ranges), `https_only(true)`, `no_proxy()`, redirect target re-validation, and a 4 MiB `MAX_HTTP_BODY_BYTES` cap (`get_text_bounded`).
   - `sfv_core::url_guard` blocks `steam://install/`, `steam://run/`, `javascript:`, non-HTTPS URLs, and untrusted hosts.

4. Credential isolation and backup safety (`sfv-auth`, `sfv-storage`):
   - Secrets are stored exclusively in native OS keyrings (Windows Credential Manager, macOS Keychain via `apple-native`, Linux Secret Service).
   - `HeadlessEnvVault` writes zero plaintext secret files to disk (verified in `auth_tests.rs`).
   - SQLite WAL backups exclude credentials; tracing redacts API keys, cookies, and OpenID signatures (verified in `claim_safety_tests.rs` and `sfv-core::logging`).

5. Untrusted metadata and local Concierge defense (`sfv-core::concierge`, `sfv-core::media_cache`):
   - `sanitize_untrusted_game_text` strips prompt-injection directives from external store descriptions and feed metadata before local query processing.
   - `MediaCache` validates MIME types and PNG/JPEG/WebP magic bytes, enforces bounded download sizes and decode dimensions, and caps disk usage at a configurable 1 GiB LRU budget.
   - Manual JSON library import (`aurora_commands.rs`) enforces a 2 MiB payload cap and strict array validation without executing scripts.

6. Supply-chain and license verification (`cargo-deny`):
   - `cargo deny check` passed with exit code `0` (`advisories ok, bans ok, licenses ok, sources ok`).

