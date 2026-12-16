<div align="center">

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.de.md"><strong>Deutsch</strong></a> ·
  <a href="./README.fr.md">Français</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.hi.md">हिन्दी</a> ·
  <a href="./README.es.md">Español</a> ·
  <a href="./README.pt.md">Português</a> ·
  <a href="./README.tr.md">Türkçe</a>
</p>

<img src="../../assets/brand/logo-master.png" width="72" alt="SteamFreeVault icon" />

<h1>SteamFreeVault</h1>

<p><strong>Verpasse kein kostenloses Spiel.</strong> ("Never miss a free game.")</p>

<p>
  Lokale Desktop-App und Headless-CLI zur Überwachung von Steam Free-to-Keep-Spielen, kostenlosen DLCs, Bundles, Soundtracks und Giveaways.
</p>

<p>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/releases"><img src="https://img.shields.io/github/v/release/mertgoevse-wq/SteamFreeVault?label=Release&color=38bdf8&labelColor=151b23&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mertgoevse-wq/SteamFreeVault/ci.yml?branch=main&label=CI&color=4ade80&labelColor=151b23&style=flat-square" alt="CI" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?labelColor=151b23&style=flat-square" alt="License: MIT" /></a>
  <a href="../../INSTALLATION-DE.md"><img src="https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-9fb0c3?labelColor=151b23&style=flat-square" alt="Platforms: Windows & Linux" /></a>
</p>

<p>
  <a href="#screenshots">Screenshots</a> ·
  <a href="#entdeckungsquellen">Quellen</a> ·
  <a href="#betriebsmodi-und-steam-konformit%C3%A4t">Konformität</a> ·
  <a href="#desktop-app-und-headless-cli">CLI</a> ·
  <a href="../../INSTALLATION-DE.md">Installation (DE)</a> ·
  <a href="../../INSTALLATION-EN.md">Installation (EN)</a>
</p>

<img src="../../assets/brand/readme-banner.png" alt="SteamFreeVault archival vault banner" width="100%" />

</div>

SteamFreeVault verfolgt zeitlich begrenzte 100-%-Rabatte auf Steam und trennt dauerhafte Free-to-Play-Titel sauber ab. Browser-Cookies bleiben unberührt. Eine lokale SQLite-Datenbank speichert jedes gefundene Angebot.

## Was SteamFreeVault erfasst

Jedes Angebot durchläuft `classify_offer` und eine Null-Preis-Prüfung (`current_price_cents == Some(0)`), bevor es im aktiven Feed erscheint. Angebote mit Preisen über null wie `0.01` (`PriceMismatch`) oder fehlender Preisverifikation (`AmbiguousLicense`) bleiben für die Warteschlange gesperrt.

| Kategorie | Standard-Feed | Verhalten |
|---|---|---|
| `FREE_TO_KEEP` | Enthalten | Zeitlich begrenzte 100-%-Rabatte auf kostenpflichtige Steam-Spiele |
| `FREE_DLC`, `FREE_EXPANSION` | Enthalten | Kostenlose Erweiterungen mit Prüfung auf das Basisspiel über `fullgame.appid` |
| `FREE_BUNDLE`, `FREE_SOUNDTRACK`, `FREE_IN_GAME_CONTENT` | Enthalten | Store-Pakete, Original-Soundtracks und kostenlose Zusatzinhalte |
| `EXTERNAL_KEY_GIVEAWAY` | Enthalten | Externe Giveaways über geprüfte Links (`Unverified` beim Preis) |
| `FREE_TO_PLAY` | Eigener Bereich | Dauerhaft kostenlose Basisspiele getrennt von zeitlich begrenzten Aktionen |
| `FREE_WEEKEND`, `DEMO`, `PLAYTEST`, `TEMPORARY_LICENSE` | Ausgeschlossen | Standardmäßig ausgeblendet (`is_excluded_by_default`) |

SteamFreeVault startet keine Downloads und fügt nichts zur Installationswarteschlange hinzu. `validate_external_url` blockiert Links mit `steam://install/` oder `steam://run/`.

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-dark.png" alt="SteamFreeVault Übersicht im dunklen Design" width="100%" />
      <br />
      <sub>Übersicht (Dunkel)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/discover-dark.png" alt="SteamFreeVault Entdecken-Ansicht im dunklen Design" width="100%" />
      <br />
      <sub>Entdecken (Dunkel)</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/queue-dark.png" alt="SteamFreeVault Assistierte Claim-Warteschlange im dunklen Design" width="100%" />
      <br />
      <sub>Claim-Warteschlange (Dunkel)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../../assets/screenshots/overview-light.png" alt="SteamFreeVault Übersicht im hellen Design" width="100%" />
      <br />
      <sub>Übersicht (Hell)</sub>
    </td>
  </tr>
</table>

## Entdeckungsquellen

Die Suche kombiniert öffentliche Giveaway-Feeds mit direkter Prüfung im Steam Storefront und optionalen eigenen Quellen.

| Provider-ID | Endpunkt | Authentifizierung und Limits | Aufgabe |
|---|---|---|---|
| `gamerpower` | `https://www.gamerpower.com/api/giveaways?platform=steam` | Kein API-Key nötig; aktiver Link zu [GamerPower](https://www.gamerpower.com) | Primäre Erkennung für Steam-Giveaways und externe Key-Aktionen |
| `steam_store` | `store.steampowered.com/api/featuredcategories` und `appdetails` | Nur lesender JSON-Abruf; `429`-Backoff und Cache | Live-Prüfung auf `0.00`, `100%` Rabatt, App-Typ und DLC-Basisspiel |
| `isthereanydeal` | `https://api.isthereanydeal.com/giveaways/list/v2` | Optionaler `ITAD-API-Key`; meldet `Not configured`, falls leer | Zusätzliche regionsbezogene Giveaway-Abdeckung |
| `authorized_feeds` | Eigene `https://`-RSS-, Atom- oder JSON-Feeds | SSRF-Schutz (`validate_feed_url` sperrt `http://`, localhost, private IPs) | Lokales Parsen freigegebener Publisher-Feeds |

SteamFreeVault scrapt SteamDB zu keinem Zeitpunkt. Verweislinks öffnen sich erst nach Prüfung gegen die Host-Allowlist im Browser.

## Betriebsmodi und Steam-Konformität

Die Steamworks Web API von Valve stellt OpenID 2.0 zur Identitätsprüfung und optionale Bibliotheksabfragen (`IPlayerService/GetOwnedGames/v1/`) bereit. Valve bietet keine autorisierte öffentliche Schnittstelle an, über die Drittanbieter-Software Store-Lizenzen automatisch einlösen darf. Interne Endpunkte wie `checkout/addfreelicense/` oder `ClientRequestFreeLicense` erfordern Browser-Session-Cookies oder Steam-Client-Emulation, weshalb SteamFreeVault sie vollständig meidet.

| Modus | Kennung | Status | Verhalten |
|---|---|---|---|
| Modus A: Monitoring | `Monitoring` | Unterstützt | Scannt Quellen, prüft Null-Preis, dedupliziert Einträge und benachrichtigt lokal |
| Modus B: Assistierte Claim-Warteschlange | `AssistedClaim` | Standard | Prüft Preis, Ablaufzeit, Region und DLC-Basisspiel; öffnet geprüfte `https://store.steampowered.com/app/<id>/` oder `steam://store/<app_id>` im eigenen Browser (`MANUAL_ACTION_REQUIRED`) |
| Modus C: Auto-Claim | `AutoClaim` | Deaktiviert (`AUTO_CLAIM_UNSUPPORTED`) | Produktiv gesperrt; CI-Tests nutzen isoliert `DryRunClaimProvider` und `MockClaimProvider` mit `is_simulated = true` |

Ist ein Steam Web API-Schlüssel hinterlegt, prüft `AssistedClaim` den Besitz nach dem Checkout über `GetOwnedGames`; ohne Schlüssel speichert die App explizit `UNVERIFIED` oder den manuell bestätigten Status, ohne `CLAIMED` zu erfinden.

## Desktop-App und Headless-CLI

Alle Domänenregeln, SQLite-Zugriffe, Provider-Clients, Sicherheitsprüfungen und Zeitpläne liegen in sechs Rust-Workspace-Crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`). Sowohl die Tauri-v2-Desktop-App als auch die eigenständige CLI `steamfreevault` führen denselben Code aus.

Auf dem Desktop (`apps/desktop`, Binary `steamfreevault-desktop`) rendert Tauri v2 unter Windows mit WebView2 und unter Linux mit WebKitGTK, unterstützt Tray-Betrieb im Hintergrund, bietet dunkle (`#0d1117`) und helle (`#f4f6f9`) Themes sowie deutsche und englische Oberfläche inklusive 12-Schritte-Onboarding. Eine Dateisperre (`scan.lock`) verhindert parallele Scans zwischen Desktop-App und CLI.

Die Headless-CLI `steamfreevault` (`apps/cli`) kompiliert ohne GUI- oder Node.js-Abhängigkeiten für Server und Linux-ARM64-Geräte:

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

Weitere Unterbefehle sind `status`, `history`, `providers list`, `providers check`, `config show|set|path` und `version`. Die Option `--json` liefert strukturierte Ausgaben mit eindeutigen Exit-Codes.

Für Windows erscheinen NSIS `Setup.exe`, WiX `.msi`, Portable ZIP (mit `portable.marker` für lokale Daten unter `./data`), CLI-ZIP sowie ein Skript für nicht-administrative Aufgabenplanung (`packaging/windows/register-task.ps1`). Für Linux (`x86_64` und ARM64 `aarch64`) entstehen AppImage, `.deb`, `.rpm`, CLI `.tar.gz`, XDG-Desktop-Eintrag (`packaging/linux/steamfreevault.desktop`) und unprivilegierte `systemd`-User-Timer (`packaging/systemd/steamfreevault.service` und `packaging/systemd/steamfreevault.timer`).

## Sicherheit und Datenschutz

Zugangsdaten landen nie im Klartext auf der Festplatte. Unter Windows speichert `keyring` (`windows-native`) API-Schlüssel (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) im Windows Credential Manager. Unter Linux nutzt die App den Secret Service D-Bus (`sync-secret-service` via GNOME Keyring oder KWallet); Headless-Systeme ohne Keyring lesen Umgebungsvariablen über `HeadlessEnvVault`.

Die Anmeldung per Steam OpenID 2.0 öffnet den Systembrowser und kehrt über einen einmaligen Loopback-Listener auf `127.0.0.1` mit 16-Byte-CSRF-Nonce (`sfv_nonce`) sowie Signaturprüfung (`is_valid:true`) zurück. Das Tauri-Frontend besitzt keine Shell-Rechte, `redact_secrets` entfernt Schlüssel und Signaturen vor dem Schreiben lokaler Logs, alle Daten bleiben in einer gebündelten WAL-SQLite-Datei (`steamfreevault.db`) und Telemetrie beträgt null.

Release-Builds signieren Desktop-Updates mit Ed25519 (`TAURI_SIGNING_PRIVATE_KEY`) und liefern CycloneDX-SBOMs samt `SHA256SUMS.txt`. Einzelheiten stehen in [SECURITY.md](../../SECURITY.md), [PRIVACY.md](../../PRIVACY.md) und [docs/THREAT_MODEL.md](../THREAT_MODEL.md).

## Installation und Bauen aus dem Quellcode

Anleitungen für Windows-Installer, Portable ZIP, AppImage, `.deb`, `.rpm`, CLI und `systemd`-User-Timer stehen in [INSTALLATION-DE.md](../../INSTALLATION-DE.md) und [INSTALLATION-EN.md](../../INSTALLATION-EN.md).

Für eigene Builds sind Rust `1.80+`, Node.js LTS, `pnpm` sowie unter Debian/Ubuntu die Systembibliotheken `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf` und `libsecret-1-dev` erforderlich:

```bash
cargo build --release
pnpm --dir apps/desktop install
pnpm --dir apps/desktop tauri build
```

Die vollständigen Prüfungen im Workspace laufen über diese drei Befehle:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Lizenz und Hinweise

SteamFreeVault steht unter der MIT-Lizenz ([LICENSE](../../LICENSE)). Giveaway-Einträge stammen über die öffentliche [GamerPower](https://www.gamerpower.com)-API mit aktiver Verlinkung sowie über lesende Abrufe des Steam Storefront und optionale IsThereAnyDeal- oder HTTPS-Feeds. Alle Framework-Nachweise, Abhängigkeiten und Asset-Quellen sind in [docs/THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) und [docs/ARCHITECTURE.md](../ARCHITECTURE.md) dokumentiert.
