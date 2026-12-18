<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora — Universal Gaming Vault" width="100%">
</p>


# 🎮 Project Aurora — Project Aurora — SteamFreeVault v2.0.0

<p align="center">
  <strong>Project Aurora — Die universelle Spielewand, Game Cinema & Secure Claim Suite</strong>
</p>

<p align="center">
  <a href="README.md">English</a> •
  <a href="README.de.md">Deutsch</a> •
  <a href="README.tr.md">Türkçe</a> •
  <a href="README.es.md">Español</a> •
  <a href="README.fr.md">Français</a> •
  <a href="README.pt.md">Português</a> •
  <a href="README.zh.md">中文</a> •
  <a href="README.hi.md">हिन्दी</a> •
  <a href="README.ja.md">日本語</a> •
  <a href="README.it.md">Italiano</a> •
  <a href="README.ru.md">Русский</a>
</p>

[![Rust Workspace CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/rust.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/rust.yml)
[![Desktop UI CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/desktop.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/desktop.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2.13-blueviolet.svg)](https://tauri.app/)
[![React 19](https://img.shields.io/badge/React-19-61dafb.svg)](https://react.dev/)

</div>

---

## 🌟 Übersicht

**SteamFreeVault** ist eine professionelle Desktop- und CLI-Anwendung für Spieler und Sammler, die dauerhaft kostenlose Spiele, 100%-Rabattaktionen und Werbegeschenke auf Steam entdecken und verwalten möchten, ohne zeitlich begrenzte Angebote zu verpassen.

Entwickelt mit einem performanten **Rust-Workspace**-Backend und einer blitzschnellen **Tauri v2 + React 19**-Benutzeroberfläche vereint SteamFreeVault absolute Sicherheit, Verzicht auf unverschlüsselte Geheimnisse auf der Festplatte, robuste SQLite-Persistenz und das elegante **Nano Banana 3**-Designsystem.

---

## 🚀 Hauptmerkmale

- **Multi-Provider-Erkennungs-Engine (`sfv-providers`)**: Aggregiert Live-Angebote von der Steam Store API, GamerPower Giveaways, IsThereAnyDeal (ITAD) und verifizierten RSS-Feeds mit automatischer Deduplizierung.
- **Sichere Authentifizierung & Credential Vault (`sfv-auth`)**: Integriert die offizielle Steam OpenID Loopback-Authentifizierung und speichert Sitzungstokens sicher im Betriebssystem-Schlüsselbund (Windows Credential Manager / macOS Keychain / Linux Secret Service). Keine Klartext-Geheimnisse auf der Festplatte.
- **Unterstützte Anspruchswarteschlange (`sfv-claims`)**: Verwaltet Anspruchs-Lebenszyklen mit strengen Sicherheitsrichtlinien. Hinweis: Da Valve keine autorisierte öffentliche API zur automatischen Lizenzvergabe bereitstellt, bleibt die automatische Beanspruchung (`AutoClaim`) permanent deaktiviert (`AUTO_CLAIM_UNSUPPORTED`). Stattdessen erfolgt die Steuerung über eine robuste Assisted Claim Queue mit Dry-Run-CI-Simulation und URL-Allowlist (`sfv_core::url_guard`).
- **Hintergrund-Scheduler & System Tray (`sfv-scheduler`)**: Automatisierte periodische Scans mit exponentiellem Backoff, Konfiguration von Ruhezeiten (Quiet Hours), System-Tray-Integration, Autostart-Verwaltung und native Betriebssystem-Benachrichtigungen.
- **Headless CLI (`apps/cli`)**: Vollwertige Befehlszeilenschnittstelle, die exakt dieselbe Kernlogik wie die Desktop-App für Server und Skripte nutzt.
- **Tauri v2 Desktop-UI (`apps/desktop`)**: 11 immersive Ansichten, 12-stufiger Onboarding-Assistent, vollständige englische und deutsche Lokalisierung (erweiterbare i18n-Architektur), Dark/Light-Theme-Umschaltung und WCAG-AA-Konformität.

---

## 🛡️ Architektur & Crates

SteamFreeVault ist als modulares Cargo-Workspace strukturiert:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Domänenmodelle, Klassifizierungsregeln, URL-Guard, Pfadauflösung, Protokollierung
│   ├── sfv-storage      # SQLite-Migrationen, Deduplizierung, Statistiken, Backup, Wiederherstellung
│   ├── sfv-providers    # Steam-, GamerPower-, ITAD- und RSS-Provider-Registry
│   ├── sfv-auth         # Steam OpenID Loopback & OS Keyring Vault
│   ├── sfv-claims       # Anspruchswarteschlange, Sicherheitsleitplanken, Dry-Run-Simulation
│   └── sfv-scheduler    # Hintergrund-Polling, Ruhezeiten, Benachrichtigungen, Autostart
├── apps/
│   ├── desktop          # Tauri v2 + React 19 + TypeScript + Tailwind CSS UI
│   └── cli              # Headless CLI-Schnittstelle
└── docs/                # Architektur, Designsystem, Forschung und Unslop-Audits
```

---

## 🛠️ Technologie-Stack

- **Backend**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Frontend**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Desktop**: Tauri v2, WebView2.
- **Qualität & Design**: Prettier, ESLint, Ruff, Black, Nano Banana 3 Design-Token, strenges Clippy `-D warnings`.

---

## 📦 Schnellstart & Installation

### Voraussetzungen
- Rust Stable Toolchain (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) oder webkit2gtk / build-essential (Linux)

### Desktop-App bauen & starten
```bash
# Frontend-Abhängigkeiten installieren
pnpm --dir apps/desktop install

# Tauri-Entwicklungsmodus starten
pnpm --dir apps/desktop tauri dev
```

### CLI bauen & starten
```bash
# Headless CLI bauen
cargo build --release --bin steamfreevault

# CLI-Status prüfen
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Qualität & Testverifizierung

Alle Workspace-Tests, Frontend-Unit-Tests und Playwright-E2E-Browser-Tests laufen mit 100% Erfolg durch:

```bash
# Alle Rust-Workspace-Prüfungen & Tests ausführen
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Frontend-Tests & E2E-Browser-Prüfungen ausführen
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Lizenz

Lizenziert unter der **MIT-Lizenz**. Weitere Einzelheiten finden Sie in der `LICENSE`-Datei.

<div align="center">
  <p>🤖 Generiert mit Claude Code • Nano Banana 3 Design System</p>
</div>
