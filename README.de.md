<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>

# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>Project Aurora: Deine Spiele. Dein Universum. Deine Intelligenz.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.tr.md">Türkçe</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.pt.md">Português</a> |
  <a href="README.zh.md">中文</a> |
  <a href="README.hi.md">हिन्दी</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.ru.md">Русский</a>
</p>

[![CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml)
[![Lizenz: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](LICENSE)
[![Version](https://img.shields.io/badge/Vorabversion-v2.0.0--beta.1-0E7490.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/releases)

</div>

---

## Überblick

Project Aurora (ehemals SteamFreeVault) ist eine lokal arbeitende Desktop- und CLI-Plattform für Spielebibliotheken, Angebotsanalyse und sichere Gratis-Claims auf Basis von Rust, Tauri v2, React 19, TypeScript und SQLite. Die Anwendung führt plattformübergreifende Bibliotheken zusammen, prüft Preise ohne Gleitkomma-Annahmen, erkennt Duplikate und verwaiste DLCs, gleicht Hardware-Anforderungen transparent ab und speichert Zugangsdaten ausschließlich in nativen Betriebssystem-Keyrings.

## Downloads und Veröffentlichungsstatus

Aktuelle Version: `2.0.0-beta.1` (Vorabversion). Offizielle Installer und Prüfsummen erscheinen unter [GitHub Releases](https://github.com/mertgoevse-wq/SteamFreeVault/releases), sobald signierte Artefakte veröffentlicht sind. CLI und Tauri-v2-Desktop-App lassen sich direkt aus dem Quellcode bauen.

| Plattform | Architektur | Paketformate | Aktueller Status |
| --- | --- | --- | --- |
| Windows | x86-64 | NSIS, MSI, CLI-Binary | Lokal unter Windows gebaut und getestet; Signier-Zertifikat ausstehend |
| Linux | x86-64 | AppImage, DEB, RPM, CLI-Binary | In Ubuntu-CI gebaut und getestet |
| macOS | Apple Silicon, Intel | DMG, App-Bundle, CLI-Binary | Build-Workflow konfiguriert; Notarisierung ohne Apple-Zertifikat offen |

## Echte Anwendungsscreenshots

Reproduzierbar per Playwright (`apps/desktop/e2e/screenshot-factory.spec.ts`) mit klar gekennzeichneten Demo-Daten und ohne private Kontodaten aufgenommen:

<p align="center">
  <img src="./assets/screenshots/aurora-home-1280x800.png" alt="Project Aurora Übersicht" width="49%">
  <img src="./assets/screenshots/aurora-game-wall-1920x1080.png" alt="Project Aurora Universal Game Wall 2.0" width="49%">
</p>
<p align="center">
  <img src="./assets/screenshots/aurora-cinema-1920x1080.png" alt="Project Aurora Game Cinema" width="49%">
  <img src="./assets/screenshots/aurora-hardware-lab-1920x1080.png" alt="Project Aurora Hardware Lab" width="49%">
</p>

## Kernfunktionen

- Universal Game Wall 2.0: sieben Ansichten (Cinematic Grid, Compact Grid, Liste, Cover Wall, Poster, Timeline, Sammlungen) mit DOM-Virtualisierung, getestet bis 50.000 synthetische Einträge unter 120 gerenderten Elementen.
- Claim Sentinel und Preissicherheit: 13 Sicherheitsprüfungen vor jeder Aktion, persistente `claim_evidence_history`, exakte Ganzzahl-Preise (`PriceStatus`, fehlende Preise gelten niemals als kostenlos) und dauerhaft deaktiviertes `AUTO_CLAIM_UNSUPPORTED` für Steam und Stores ohne autorisierte Claim-API.
- Aurora GameDNA: kanonische Spiele-IDs, 11 Beziehungstypen, 5 Konfidenzstufen, Multi-Signal-Abgleich (keine automatische Zusammenführung allein über ähnliche Titel) und rückgängig machbare Korrekturen.
- Intelligenz-Module: Duplicate Intelligence (7 Warnstufen), DLC Guardian 2.0 mit nachweisbaren Editionsvergleichen, Bundle Intelligence, lokaler Deal-Agent (`GameFit`), Hardware Lab (inklusive Dell Latitude 5530 i5-1245U / Iris Xe Profil ohne erfundene FPS), Backlog Studio und PlayNext, Collection Atlas, Vault Doctor (11 Prüfungen mit Undo), Time Machine Preishistorie, Value Tracker, Game Journal und lokaler Concierge.
- Aurora Game Cinema und sicherer Media-Cache: lautlose Trailer-Warteschlange ohne Autoplay-Ton, Theatermodus und MIME-/Magic-Byte-geprüfter 1-GiB-LRU-Cache.
- Barrierefreiheit und Themes: 8 WCAG-AA-Themes mit 96 geprüften Kontrastwerten (`node tools/palette-check.mjs`), vollständige deutsche und englische Oberfläche, Eco/Balanced/Immersive-Modi sowie `prefers-reduced-motion`.

## Store-Capability-Matrix

Entspricht direkt `crates/sfv-providers/src/capabilities.rs` und [docs/STORE_CAPABILITIES.md](docs/STORE_CAPABILITIES.md):

| Store | Angebots-Discovery | Bibliotheksimport | Assisted Claim | Auto-Claim | Hinweise |
| --- | --- | --- | --- | --- | --- |
| Steam | Supported | RequiresAuthorization | Supported | Unsupported | Steam OpenID + eigener Web-API-Key für `GetOwnedGames`; `AUTO_CLAIM_UNSUPPORTED` |
| Epic Games Store | Supported | Partial | Supported | Unsupported | Offizieller `freeGamesPromotions`-JSON-Katalog + manueller JSON-Import |
| GOG | Supported | Partial | Supported | Unsupported | Offizielle `catalog.gog.com`-v1-Abfrage + manueller JSON-Import |
| Amazon Prime Gaming | RequiresAuthorization | Unsupported | Unsupported | Unsupported | Kein unauthentifizierter öffentlicher JSON-Katalog; autorisierten Feed oder GamerPower nutzen |
| itch.io | Partial | Unsupported | Unsupported | Unsupported | Konfigurierter autorisierter Endpunkt oder GamerPower-itch-Scope erforderlich |
| IndieGala | Partial | Unsupported | Unsupported | Unsupported | Konfigurierter autorisierter Endpunkt oder GamerPower-PC-Scope erforderlich |
| Humble, Fanatical, Xbox, MS Store, Ubisoft, EA, Battle.net | Unsupported | Unsupported | Unsupported | Unsupported | Dokumentierte künftige Erweiterungsziele |

## Schnellstart und Build aus dem Quellcode

Voraussetzungen: Rust Stable (`rustup`), Node.js 24+, `pnpm` 12+ sowie Tauri-v2-Systemabhängigkeiten (WebView2 unter Windows, `webkit2gtk-4.1` und `libsecret-1-dev` unter Linux).

```bash
git clone https://github.com/mertgoevse-wq/SteamFreeVault.git
cd SteamFreeVault

# Aurora CLI bauen und starten (steamfreevault-Alias bleibt erhalten)
cargo build --release -p steamfreevault --bin aurora
./target/release/aurora doctor --json

# Desktop-Frontend im Browser-Harness starten
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop dev

# Native Tauri-v2-Desktop-App bauen
pnpm --dir apps/desktop tauri build
```

## Datenschutz und Sicherheitsarchitektur

- Keine Klartext-Secrets auf der Festplatte: Zugangsdaten liegen ausschließlich im Windows Credential Manager, macOS Keychain oder Linux Secret Service (`crates/sfv-auth`).
- Gehärtete Netzwerkclient-Architektur: `GuardedResolver` gegen SSRF/DNS-Rebinding, `https_only(true)`, `no_proxy()`, Redirect-Validierung und 4-MiB-Antwortlimit (`crates/sfv-providers/src/http.rs`).
- Strikte URL-Allowlist: `sfv_core::url_guard` blockiert `steam://install/`, `steam://run/`, `javascript:`, unverschlüsseltes HTTP und nicht autorisierte Hosts.
- Lokale SQLite-WAL-Datenbank mit versionierten Migrationen, Foreign Keys, Integritätsprüfungen und Backups ohne Passwörter oder Tokens. Keine Telemetrie, kein Cloud-Zwang.

## Dokumentation und Community

- [Entwicklungsanleitung](docs/DEVELOPMENT.md)
- [Adapter-Entwicklung](docs/ADAPTER_DEVELOPMENT.md)
- [Datenmodell](docs/DATA_MODEL.md)
- [Datenschutz-Leitfaden](docs/PRIVACY_GUIDE.md)
- [Sicherheitsrichtlinie](SECURITY.md)
- [Store-Fähigkeiten](docs/STORE_CAPABILITIES.md)
- [Fehlerbehebung](docs/TROUBLESHOOTING.md) und [FAQ](docs/FAQ.md)
- [Beitragen](CONTRIBUTING.md), [Verhaltenskodex](CODE_OF_CONDUCT.md) und [Support](SUPPORT.md)

## Lizenz

Veröffentlicht unter der [MIT-Lizenz](LICENSE).
