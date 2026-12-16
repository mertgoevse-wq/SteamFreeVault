# SteamFreeVault architecture

## Crate topology

SteamFreeVault isolates every domain invariant inside pure Rust library crates so the Tauri desktop host (`apps/desktop/src-tauri`) and headless CLI (`apps/cli`) execute the exact same business logic:

```
apps/desktop/src-tauri  (IPC commands, Tray, Window, Updater, System Open)
apps/cli                (Clap CLI, JSON output, Daemon, Exit codes)
        |                     |
        +----------+----------+
                   |
         crates/sfv-scheduler   (Sleep-driven interval loop, jitter, scan.lock)
                   |
       +-----------+-----------+
       |                       |
crates/sfv-claims       crates/sfv-providers
(Safety gates, Queue,   (GamerPower, Steam Store,
 Assisted Claim,         ITAD v2, Authorized RSS/JSON,
 Dry-Run / Mock)         Rate limit & deduplication)
       |                       |
crates/sfv-auth         crates/sfv-storage
(OpenID 2.0, Keyring,   (Bundled SQLite, migrations,
 4-tier capabilities)    statistics, CSV/JSON, backup)
       |                       |
       +-----------+-----------+
                   |
            crates/sfv-core
 (Domain types, 12 offer categories, 16 lifecycle statuses,
  classifier, URL allowlist guard, paths, redacted logging)
```

## Security and capability boundaries

1. Tauri capabilities grant zero shell execution permission to the frontend. External URLs pass `sfv_core::url_guard::validate_external_url` before opening in the system browser.
2. Steam authentication splits identity (OpenID 2.0), library sync (optional Steam Web API key), store checkout (user's own browser only), and auto-claim permission (`NotAuthorizedByValve`).
3. Secrets live in the OS Credential Vault (`Windows Credential Manager` on Windows, `Secret Service` on Linux) or explicit environment variables on headless systems without writing plaintext fallback files.
4. Tracing layers pass every log line through `redact_secrets` before writing local diagnostic files.
