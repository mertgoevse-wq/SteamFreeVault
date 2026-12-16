# Technical research report

Checked date: 2026-12-16
Mission target: SteamFreeVault v1.0.0

## 1. Steam APIs, authentication, and Steam Subscriber Agreement

### Steamworks Web API (`api.steampowered.com`)

Steamworks documentation describes public and publisher endpoints under `https://api.steampowered.com/`.

Steam separates identity verification from library access and store authorization:

- Steam OpenID 2.0 (`https://steamcommunity.com/openid/login`) authenticates a 64-bit SteamID (`https://steamcommunity.com/openid/id/<SteamID64>`) verified via `openid.mode=check_authentication` (`is_valid:true`). OpenID proves account identity only; it does not issue an OAuth token and does not grant permission to purchase or claim store packages.
- An optional user-supplied Steam Web API key (`steamcommunity.com/dev/apikey`) reads owned games via `IPlayerService/GetOwnedGames/v1/` when the account's game details privacy setting is public. That endpoint does not expose any license-claiming method.

### Storefront endpoints and Auto-Claim limits

Valve does not provide an authorized public third-party API to automatically add store licenses to a Steam account.

Storefront endpoints (`https://store.steampowered.com/api/featuredcategories` and `https://store.steampowered.com/api/appdetails?appids=<id>&cc=<cc>&l=<lang>`) are public storefront JSON endpoints. SteamFreeVault queries them read-only to verify pricing (`price_overview.initial`, `price_overview.final`, `discount_percent`), `is_free`, app `type` (`game`, `dlc`, `music`, `demo`), and `fullgame.appid` (required base game for DLCs). Because these endpoints are storefront internals rather than versioned third-party contract APIs, SteamFreeVault enforces rate limits (`429`), caching, and strict schema validation.

Endpoints such as `https://store.steampowered.com/checkout/addfreelicense/` and CM protocol `ClientRequestFreeLicense` are internal Steam mechanisms requiring Steam session cookies (`steamLoginSecure`, `sessionid`) or raw client protocol authentication. Under Steam Subscriber Agreement (SSA) online conduct and automation terms, scraping browser cookies or automating client impersonation introduces account risk and violates SteamFreeVault security rules.

### Architectural conclusion for Claim Engine

1. Modus A (Monitoring): supported via public discovery providers plus storefront price and license-type checks.
2. Modus B (Assisted Claim and Claim Queue): supported. SteamFreeVault re-verifies zero price (`final == 0`), license type, expiration, and base-game requirements, then opens the verified Steam Store URL (`https://store.steampowered.com/app/<id>/`) in the user's own authenticated browser. Ownership confirmation uses `GetOwnedGames` when configured, or stores explicit `UNVERIFIED` / user-confirmed states without faking verified ownership.
3. Modus C (Auto-Claim): disabled in production (`AUTO_CLAIM_UNSUPPORTED`) because Valve does not expose an authorized public claiming API for third-party desktop clients. The `ClaimProvider` trait remains modular for future authorized APIs, while `DryRunClaimProvider` and `MockClaimProvider` execute offline CI validation strictly tagged `is_simulated = true`.

## 2. Primary discovery data sources

### GamerPower API (`https://www.gamerpower.com/api`)

Live inspection on 2026-12-16 (`GET /giveaways?platform=steam`) returned 28 active items. The API needs no authentication and requires displaying an active link back to `gamerpower.com`.

Observed JSON fields: `id`, `title`, `worth`, `thumbnail`, `image`, `description`, `instructions`, `open_giveaway_url`, `published_date`, `type` (`Game`, `DLC`, `Beta`), `platforms`, `end_date`, `users`, `status`, `gamerpower_url`, `open_giveaway`.

GamerPower listings can point either to Steam directly or to external third-party giveaway portals (`ExternalKeyGiveaway`), and `worth` may appear as `"N/A"` or `"$2.99"`. Discovery inspects target metadata and checks `store.steampowered.com/api/appdetails` before classifying a direct Steam Free-to-Keep promotion.

### IsThereAnyDeal API v2 (`https://github.com/IsThereAnyDeal/API`)

IsThereAnyDeal maintains an OpenAPI v2 specification covering `getGiveaways List`, `postLookup ITAD game IDs by IDs on shop`, and `postPrices`. Public requests accept an optional `ITAD-API-Key` header registered at `isthereanydeal.com/apps/`. When unconfigured, SteamFreeVault reports `Not configured` rather than misleading `0/0` counts.

### Authorized feeds and SteamDB policy

User-configured RSS 2.0, Atom, and JSON feeds parse via `quick-xml` and `serde_json` behind HTTPS and private-IP SSRF validation. SteamDB is never scraped automatically; reference links open only in the browser after URL allowlist verification.

## 3. Reference repositories audited (GitHub metadata checked 2026-12-16)

| Repository | License | Checked HEAD SHA | Last pushed | Role in research |
|---|---|---|---|---|
| `tauri-apps/tauri` | Apache-2.0 | `af4e56ebd66b61f1280c1f6bd912b2796b302afa` | 2026-12-16 | Core Tauri v2 runtime, WebView2 (Windows), WebKitGTK (Linux), tray support |
| `tauri-apps/plugins-workspace` | Apache-2.0 | `23dbf5400a3f2ff1f96c78255e187437cc97bb80` | 2026-12-16 | Official plugins (`autostart`, `notification`, `updater`, `opener`, `dialog`) |
| `SmailDot/FreeKeep-for-Steam` | MIT | `775bdaaf5ffaa96129a1f32d351bac1970fbc7e9` | 2026-11-25 | Browser extension relying on active browser `HttpOnly` cookies; confirms native desktop apps must not scrape browser cookies |
| `JustArchiNET/ArchiSteamFarm` | Apache-2.0 | `d173f5e4e6b757016ae316efa7b318d0be90f4ce` | 2026-12-16 | C# Steam CM client architecture reference; confirms `ClientRequestFreeLicense` needs full client session emulation (excluded here) |
| `DoctorMcKay/node-steam-user` | MIT | `02818bd08090b58ff54f1d9ce0073319b8e1eef7` | 2025-12-04 | Node Steam CM client reference (not used directly) |
| `DoctorMcKay/node-steamstore` | MIT (`package.json`) | `680f370f2d5c43936968e2d573373f7c419bd515` | 2024-09-03 | Cookie-backed `addFreeLicense` store request reference (not used directly) |
| `DoctorMcKay/node-steam-session` | MIT | `3ac0f34fd964b3f886ba18ef4824ac43c942e030` | 2025-12-04 | Steam `IAuthenticationService` QR and token reference (not used directly) |
| `GhravenLabs/Steam-Free-Games-Tracker` | MIT | `65f768df5bda326d02c65d2a205720755ab77486` | 2026-10-15 | Public-data tracker confirming credential-free offer aggregation |

## 4. Platform security and background service design

On Windows, credentials live in Windows Credential Manager via the Rust `keyring` crate (`windows-native`). On Linux, credentials use Secret Service D-Bus (`sync-secret-service` with GNOME Keyring or KWallet). Headless hosts without a running keyring read `SFV_STEAM_API_KEY` and `SFV_ITAD_API_KEY` from process environment variables or run unauthenticated without writing plaintext fallback files.

Windows background startup uses unprivileged `HKCU` autostart (`tauri-plugin-autostart`) and optional non-admin Task Scheduler rules. Linux supports XDG autostart (`.desktop` entries) and unprivileged `systemd` user units (`steamfreevault.service` and `steamfreevault.timer`). An advisory OS file lock (`scan.lock`) prevents desktop and CLI background processes from running concurrent scans.
