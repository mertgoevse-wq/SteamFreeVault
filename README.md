<div align="center">

<p>
  <a href="README.md"><strong>English</strong></a> ·
  <a href="docs/i18n/README.de.md">Deutsch</a> ·
  <a href="docs/i18n/README.fr.md">Français</a> ·
  <a href="docs/i18n/README.zh-CN.md">简体中文</a> ·
  <a href="docs/i18n/README.hi.md">हिन्दी</a> ·
  <a href="docs/i18n/README.es.md">Español</a> ·
  <a href="docs/i18n/README.pt.md">Português</a> ·
  <a href="docs/i18n/README.tr.md">Türkçe</a>
</p>

<img src="assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>Never miss a free game.</strong></p>

<p>
  Local-first desktop app and headless CLI that monitors Steam Free-to-Keep games, free DLCs, and promotional bundles or giveaways.
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="INSTALLATION-EN.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#screenshots">Screenshots</a> ·
  <a href="#discovery-sources">Sources</a> ·
  <a href="#operating-modes-and-steam-compliance">Compliance</a> ·
  <a href="#desktop-app-and-headless-cli">CLI</a> ·
  <a href="INSTALLATION-EN.md">Install (EN)</a> ·
  <a href="INSTALLATION-DE.md">Install (DE)</a>
</p>

<img src="assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault tracks temporary 100% discounts on Steam while keeping permanent Free-to-Play titles separate. Browser cookies stay untouched. Local SQLite storage holds every discovered listing.

## What SteamFreeVault tracks

Every offer passes `classify_offer` and a zero-price check (`current_price_cents == Some(0)`) before joining the active feed. Eligibility checks reject listings priced at `0.01` (`PriceMismatch`) or missing price verification (`AmbiguousLicense`).

| Category | Default feed | Behavior |
|---|---|---|
| `FREE_TO_KEEP` | Included | Time-limited 100% discounts on paid Steam games |
| `FREE_DLC`, `FREE_EXPANSION` | Included | Free add-ons checked against `fullgame.appid` base-game ownership |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | Included | Storefront packages, original soundtracks, and permanent zero-price items |
| `EXTERNAL_KEY_GIVEAWAY` | Included | Third-party giveaways routed via allowlisted links (`Unverified` price) |
| `FREE_TO_PLAY` | Separate tab | Permanently free base titles separated from limited promotions |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | Excluded | Excluded by default (`is_excluded_by_default`) |

SteamFreeVault adds nothing to your download or install queue. `validate_external_url` rejects links using `steam://install/` or `steam://run/`.

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/overview-dark.png" alt="SteamFreeVault overview dashboard in dark theme" width="100%" />
      <br />
      <sub>Overview (dark theme)</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/discover-dark.png" alt="SteamFreeVault discover feed in dark theme" width="100%" />
      <br />
      <sub>Discover feed (dark theme)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/queue-dark.png" alt="SteamFreeVault assisted claim queue in dark theme" width="100%" />
      <br />
      <sub>Assisted claim queue (dark theme)</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/overview-light.png" alt="SteamFreeVault overview dashboard in light theme" width="100%" />
      <br />
      <sub>Overview (light theme)</sub>
    </td>
  </tr>
</table>

## Discovery sources

Discovery combines public giveaway feeds with direct Steam Storefront verification and optional user-configured sources.

| Provider ID | Source endpoint | Auth and limits | Purpose |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | No key required; displays active link to [GamerPower](https://www.gamerpower.com) | Primary giveaway discovery for Steam apps and external keys |
| `steam_store` | `store.steampowered.com/api/featuredcategories` and `appdetails` | Read-only JSON; `429` backoff and local caching | Live `0.00` price check, `100%` discount check, DLC base-game lookup |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | Optional `ITAD-API-Key`; reports `Not configured` when unset | Secondary giveaway feed filtered by region |
| `authorized_feeds` | User-configured `https://` RSS, Atom, or JSON feeds | SSRF protection (`validate_feed_url` blocks `http://`, localhost, private IPs) | Publisher announcements parsed locally |

SteamFreeVault never scrapes SteamDB. Reference links open in your browser only after passing the URL host allowlist.

## Operating modes and Steam compliance

Valve's Steamworks Web API exposes OpenID 2.0 identity sign-in and optional library reads (`IPlayerService/GetOwnedGames/v1/`). Valve does not offer an authorized public API for third-party software to claim store licenses automatically. Internal endpoints (`checkout/addfreelicense/` and `ClientRequestFreeLicense`) require scraping browser session cookies or emulating a Steam client authentication session, so SteamFreeVault avoids them completely.

| Mode | Identifier | Status | Behavior |
|---|---|---|---|
| Modus A: Monitoring | `Monitoring` | Supported | Scans sources, verifies zero price, deduplicates rows, and sends alerts |
| Modus B: Assisted Claim Queue | `AssistedClaim` | Default | Checks price, expiry, region, and DLC base game; opens allowlisted `https://store.steampowered.com/app/<id>/` or `steam://store/<app_id>` in your browser (`MANUAL_ACTION_REQUIRED`) |
| Modus C: Auto-Claim | `AutoClaim` | Disabled (`AUTO_CLAIM_UNSUPPORTED`) | Blocked in production; CI tests run `DryRunClaimProvider` and `MockClaimProvider` with `is_simulated = true` |

With a Steam Web API key configured, `AssistedClaim` checks `GetOwnedGames` to confirm ownership after checkout; without one, it records `UNVERIFIED` or user-confirmed status without fabricating `CLAIMED` records.

## Desktop app and headless CLI

All domain rules, SQLite persistence, provider clients, safety gates, and scheduling live inside six Rust workspace crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`). Both the Tauri v2 desktop app and the standalone `steamfreevault` binary run that shared Rust code.

On desktop (`apps/desktop`, binary `steamfreevault-desktop`), Tauri v2 renders with WebView2 on Windows and WebKitGTK on Linux, supports system tray background runs, offers dark (`#0d1117`) and light (`#f4f6f9`) themes, and includes English and German UI translations plus a 12-step onboarding flow. An advisory OS file lock (`scan.lock`) stops background desktop and CLI runs from scanning at the same time.

The headless `steamfreevault` CLI (`apps/cli`) compiles without GUI or Node.js dependencies for servers and Linux ARM64 devices:

```bash
steamfreevault scan [--provider <id>] [--notify] [--json]
steamfreevault offers [--type free-to-keep|dlc|free-to-play|bundle|soundtrack|all] [--status <s>] [--json]
steamfreevault claim --dry-run [--offer-id <id>] [--json]
steamfreevault daemon [--interval-minutes <n>]
steamfreevault doctor [--json]
steamfreevault export --format json|csv [--output <path>]
steamfreevault backup [--output <path>]
steamfreevault restore <path>
```

You can also inspect state and settings via `status`, `history`, `providers list`, `providers check`, `config show|set|path`, and `version`. Pass `--json` on supported commands for structured output and deterministic exit codes.

Windows targets ship as NSIS `Setup.exe`, WiX `.msi`, Portable ZIP (with `portable.marker` placing local files in `./data`), CLI ZIP, and an unprivileged Task Scheduler script (`packaging/windows/register-task.ps1`). Linux targets (`x86_64` and `aarch64` ARM64-ready builds) ship as AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, XDG desktop entry (`packaging/linux/steamfreevault.desktop`), and unprivileged `systemd` user timer units (`packaging/systemd/steamfreevault.service` and `packaging/systemd/steamfreevault.timer`).

## Security and privacy

Secrets never touch plaintext config files. On Windows, API keys (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) go into Windows Credential Manager (`windows-native`). On Linux, they go into Secret Service D-Bus (`sync-secret-service` via GNOME Keyring or KWallet); headless systems without a keyring read environment variables in memory (`HeadlessEnvVault`).

Steam OpenID 2.0 sign-in opens in your system browser and returns to a one-shot `127.0.0.1` loopback listener validated by a 16-byte CSRF nonce (`sfv_nonce`) and Steam's `check_authentication` endpoint (`is_valid:true`). The Tauri frontend holds zero shell execution permissions, `redact_secrets` strips API keys and signatures from diagnostic logs, local storage stays inside bundled WAL-mode SQLite (`steamfreevault.db`), and telemetry stays at zero.

Release builds sign Tauri updater payloads with Ed25519 keys (`TAURI_SIGNING_PRIVATE_KEY`) and publish CycloneDX SBOMs alongside `SHA256SUMS.txt`. Read [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md), and [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) for the full control mapping.

## Installation and source builds

Follow [INSTALLATION-EN.md](INSTALLATION-EN.md) or [INSTALLATION-DE.md](INSTALLATION-DE.md) for Windows installer, portable ZIP, AppImage, `.deb`, `.rpm`, CLI, and `systemd` user timer instructions.

Building from source needs Rust `1.80+`, Node.js LTS, `pnpm`, and platform WebView headers (`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libsecret-1-dev` on Debian/Ubuntu):

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

Run the workspace verification suite after changes:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License and notices

SteamFreeVault ships under the MIT License ([LICENSE](LICENSE)). Giveaway listings integrate data from [GamerPower](https://www.gamerpower.com) with active attribution alongside Steam Storefront JSON endpoints and optional IsThereAnyDeal or user RSS/JSON feeds. See [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for framework credits, pinned research sources, and crate boundaries.
