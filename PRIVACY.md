# Privacy policy

SteamFreeVault operates locally on your computer without developer-operated servers. The application collects zero telemetry, embeds zero analytics SDKs, and sends zero crash reports.

## Local data storage

Offer metadata, queue state, scan schedules, and user preferences live in a local SQLite database (`steamfreevault.db`) alongside redacted daily log files and optional backup snapshots. Standard installations store application data in your user profile directory (`directories::ProjectDirs::from("com", "SteamFreeVault", "SteamFreeVault")`); portable Windows builds place everything inside `./data` whenever `portable.marker` sits next to the executable, and `SFV_DATA_DIR` overrides both defaults (`crates/sfv-core/src/paths.rs`).

| Local artifact | Purpose | Location |
|---|---|---|
| `steamfreevault.db` | Cached offers, claim queue, claim history, owned library cache, provider status, notification dedup log, and settings | Standard data directory or `./data/` |
| `logs/steamfreevault.log.*` | Daily JSON diagnostic logs passed through `redact_secrets` | `<data_dir>/logs/` |
| `backups/*.db` | User-created SQLite backup snapshots | `<data_dir>/backups/` |
| `scan.lock` | Advisory OS file lock preventing concurrent desktop and CLI scans | `<data_dir>/scan.lock` |
| OS credential vault | Optional `steam_web_api_key` and `itad_api_key` stored under service `SteamFreeVault` | Windows Credential Manager or Linux Secret Service |

Headless hosts without a Secret Service daemon fall back to `HeadlessEnvVault`, which reads `SFV_STEAM_API_KEY` and `SFV_ITAD_API_KEY` from process environment variables. That fallback never writes plaintext secret files to disk.

## Outbound network connections

SteamFreeVault only contacts external hosts needed for offer discovery, optional Steam integration, user-configured feeds, and optional release update checks.

| Remote service | Data sent | When contacted |
|---|---|---|
| `https://www.gamerpower.com/api` | `GET /giveaways?platform=steam` or `/worth` with `SteamFreeVault/1.0.0` user agent; zero personal identifiers | During scheduled or manual scans when GamerPower is enabled |
| `https://store.steampowered.com/api` | `featuredcategories` and `appdetails` queries with `appids`, `cc` region code, and `l=english` | During scans and pre-claim zero-price verification |
| `https://api.isthereanydeal.com` | `GET /giveaways/list/v2` with `country` code and optional `ITAD-API-Key` header | Only when the user provides an IsThereAnyDeal API credential |
| User-configured HTTPS feeds | `GET` requests to user-supplied HTTPS RSS, Atom, or JSON URLs | Only when the user configures custom feeds |
| `https://steamcommunity.com/openid/login` | OpenID 2.0 authentication request and signature verification (`check_authentication`) | Only when the user initiates Steam sign-in |
| `https://api.steampowered.com` | `GetPlayerSummaries` and `GetOwnedGames` requests with `steamid` and user Steam Web API credential | Only when the user provides a Steam Web API credential after sign-in |
| GitHub Releases | Release manifest lookup for newer versions | Only when `auto_check_updates` is turned on |

SteamDB (`steamdb.info`) is never scraped or polled in the background. Storefront and reference links open only when you choose to launch them in your browser.

## Log redaction

Every diagnostic line written by `init_logging` passes through `RedactingMakeWriter` and `redact_secrets` in `crates/sfv-core/src/logging.rs`. Before anything hits disk, the scrubber replaces values matching `api_key`, `itad-api-key`, `sessionid`, `steamloginsecure`, `authorization`, `token`, `password`, `secret`, and `openid.sig` with `[REDACTED]`.

## Export and deletion

You control your local records. Export them or delete them whenever you choose:

1. Export offers as JSON or claim history as CSV with `steamfreevault export --format json` or `--format csv`, or create a full database snapshot with `steamfreevault backup`.
2. Disconnect Steam integration in desktop Settings to run `AuthService::disconnect_and_purge`, which deletes stored vault entries (`SteamWebApiKey`, `ItadApiKey`) and clears `auth_state` and `owned_library_cache` from SQLite (`crates/sfv-auth/src/session.rs`).
3. Uninstall the application and delete its local data folder (`%LOCALAPPDATA%\SteamFreeVault\SteamFreeVault` on Windows, `~/.local/share/steamfreevault` on Linux, or `./data/` in portable mode) to erase all remaining records.
