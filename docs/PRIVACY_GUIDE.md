# Privacy guide

Project Aurora (`SteamFreeVault`) is a local-first desktop and CLI application. It operates without developer-hosted servers, collects zero telemetry, embeds zero analytics SDKs, and sends zero crash reports.

This guide documents the exact files stored on your device, where credentials live, which remote hosts the application contacts, and how backups handle sensitive data. See also the root [PRIVACY.md](../PRIVACY.md) and [SECURITY.md](../SECURITY.md).

## Local files stored on disk

Path resolution is implemented in `crates/sfv-core/src/paths.rs` (`AppPaths::resolve`) with this precedence:

1. `SFV_DATA_DIR` environment variable (if set): places all files under the specified directory.
2. Portable mode: if `portable.marker` exists next to the executable, all files live under `<exe_dir>/data/`.
3. Standard OS profile directories via `directories::ProjectDirs::from("com", "SteamFreeVault", "SteamFreeVault")`:
   - Windows: `%LOCALAPPDATA%\SteamFreeVault\SteamFreeVault`
   - Linux: `~/.local/share/steamfreevault` (config in `~/.config/steamfreevault`)
   - macOS: `~/Library/Application Support/com.SteamFreeVault.SteamFreeVault`

Run `steamfreevault config path` to print the exact resolved paths on your machine.

| File or directory | Contents | Contains secrets? |
|---|---|---|
| `<data_dir>/steamfreevault.db` | SQLite WAL database (offers, profiles, accounts, GameDNA, backlog, history, settings) | No |
| `<data_dir>/steamfreevault.db-wal` and `-shm` | Temporary SQLite WAL journal files while the database is open | No |
| `<data_dir>/logs/steamfreevault.log.*` | Daily JSON diagnostic logs scrubbed by `redact_secrets` (`crates/sfv-core/src/logging.rs`) | No (redacted before write) |
| `<data_dir>/backups/*.db` | User-created SQLite backup snapshots (`steamfreevault backup`) | No |
| `<data_dir>/steamfreevault.db.pre-migration-*.bak` | Automatic pre-migration recovery snapshots created by `apply_migrations` | No |
| `<data_dir>/scan.lock` | Advisory OS file lock preventing concurrent desktop and CLI scans | No |
| `<config_dir>/` | Application config directory created by `AppPaths::ensure_dirs` | No |

## Credential storage and OS keyring backends

Optional API keys and per-account tokens are managed by `crates/sfv-auth/src/vault.rs` under keyring service name `SteamFreeVault`:

| Platform | Backend identifier | Storage mechanism |
|---|---|---|
| Windows | `WINDOWS_CREDENTIAL_MANAGER` | Windows Credential Manager (`keyring` `windows-native`) |
| macOS | `MACOS_KEYCHAIN` | Apple Keychain (`keyring` `apple-native`) |
| Linux (desktop) | `LINUX_SECRET_SERVICE` | Freedesktop Secret Service (`gnome-keyring` / `kwallet`, `sync-secret-service`) |
| Headless / no keyring | `HEADLESS_ENV_NO_PLAINTEXT_DISK` | Process environment variables and ephemeral memory only; zero plaintext disk fallback |

Stored secret keys and their headless environment variable equivalents:

| Secret | Keyring entry name | Headless env variable |
|---|---|---|
| Steam Web API key | `steam_web_api_key` | `SFV_STEAM_API_KEY` |
| IsThereAnyDeal API key | `itad_api_key` | `SFV_ITAD_API_KEY` |
| Store account token | `account_<store_id>_<account_id>` | `AURORA_TOKEN_<STORE_ID>_<ACCOUNT_ID>` |

Project Aurora never asks for, reads, or stores storefront passwords, Steam Guard TOTP tokens, or browser cookies (`steamLoginSecure`, `sessionid`).

## Outbound HTTPS hosts

All production storefront and feed requests enforce HTTPS (`https_only(true)`), proxy bypass (`no_proxy()`), DNS-rebinding checks (`GuardedResolver`), and a 4 MiB body limit (`crates/sfv-providers/src/http.rs`).

| Host | Purpose | When contacted |
|---|---|---|
| `store.steampowered.com` | Featured specials and `appdetails` price/DLC verification | During scans and pre-claim verification |
| `steamcommunity.com` | Official Steam OpenID 2.0 login and `check_authentication` | Only when you initiate Steam sign-in |
| `api.steampowered.com` | `GetPlayerSummaries` and `GetOwnedGames` | Only when you configure a Steam Web API key |
| `store-site-backend-static.ak.epicgames.com` | Official Epic `freeGamesPromotions` static JSON catalog | During scans when Epic provider is enabled |
| `catalog.gog.com` | Official GOG v1 catalog JSON query | During scans when GOG provider is enabled |
| `www.gamerpower.com` | Public giveaway catalog (`GET /api/giveaways`) | During scans when GamerPower is enabled |
| `api.isthereanydeal.com` | Giveaway feed (`GET /giveaways/list/v2`) | Only when you provide an ITAD API key |
| User-configured HTTPS feeds | Authorized RSS, Atom, or JSON endpoints (`validate_feed_url`) | Only when you add custom feed URLs |
| `github.com` | Release manifest lookup (`releases/latest/download/latest.json`) | Only when `auto_check_updates` is enabled |

In the desktop webview (`apps/desktop/src-tauri/tauri.conf.json`), Content Security Policy restricts remote image loading to `shared.akamai.steamstatic.com`, `cdn.cloudflare.steamstatic.com`, `www.gamerpower.com`, `cdn1.epicgames.com`, and `images.gog-statics.com`.

## Zero telemetry and zero cloud requirement

- No usage analytics, device fingerprints, advertising IDs, or crash dumps are collected or transmitted.
- No Aurora account or cloud subscription is required to use any feature.
- Clicking a claim link opens the validated storefront URL (`validate_external_url`) in your own browser; Aurora does not proxy or intercept your checkout session.

## Backup and export privacy rules

- SQLite backups (`steamfreevault backup` and automatic `.pre-migration-*.bak` files) copy only `steamfreevault.db`. OS keyring secrets are excluded from unencrypted backups by design.
- JSON and CSV exports (`steamfreevault export --format json` or `--format csv`) export offer metadata and claim history without secrets.
- Before sharing any backup, export, or log snippet publicly, remove personal account labels, notes, or journal entries you do not want disclosed.
- Running Disconnect in desktop Settings executes `AuthService::disconnect_and_purge`, deleting stored keyring entries and clearing `auth_state` and `owned_library_cache`.
