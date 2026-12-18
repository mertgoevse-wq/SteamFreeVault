<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>La suite definitiva, sicura e ad alte prestazioni in Rust e Tauri per desktop e CLI per scoprire, gestire e riscattare giochi e DLC gratuiti permanenti su Steam</strong>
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

[![Rust Workspace CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml)
[![Desktop UI CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2.13-blueviolet.svg)](https://tauri.app/)
[![React 19](https://img.shields.io/badge/React-19-61dafb.svg)](https://react.dev/)

</div>

---

<p align="center">
  <img src="./assets/screenshots/aurora-home-1280x800.png" alt="Project Aurora Overview" width="49%">
  <img src="./assets/screenshots/aurora-game-wall-1920x1080.png" alt="Project Aurora Universal Game Wall 2.0" width="49%">
</p>


## 🌟 Panoramica

**SteamFreeVault** è un'applicazione professionale desktop e CLI per giocatori e collezionisti che desiderano scoprire e gestire giochi permanentemente gratuiti, sconti del 100% e omaggi su Steam senza perdere alcuna offerta a tempo limitato.

Sviluppato con un backend ad alte prestazioni in **Rust Workspace** e un'interfaccia utente ultraveloce basata su **Tauri v2 + React 19**, SteamFreeVault unisce sicurezza assoluta, archiviazione sicura dei token nel portachiavi del sistema operativo, persistenza SQLite robusta e l'elegante sistema di design **Nano Banana 3**.

---

## 🚀 Caratteristiche Principali

- **Motore Multi-Provider (`sfv-providers`)**: Aggrega offerte in tempo reale dall'API di Steam Store, GamerPower Giveaways, IsThereAnyDeal (ITAD) e feed RSS verificati con deduplicazione automatica.
- **Autenticazione Sicura e Vault delle Credenziali (`sfv-auth`)**: Integra l'autenticazione ufficiale Steam OpenID Loopback e memorizza i token di sessione in modo sicuro nel gestore di credenziali del sistema operativo (Windows Credential Manager / macOS Keychain / Linux Secret Service). Nessun segreto in chiaro sul disco.
- **Coda di Riscatto Assistita (`sfv-claims`)**: Gestisce i cicli di vita dei riscatti con rigide linee guida di sicurezza. Nota: poiché Valve non offre un'API ufficiale automatizzata per il rilascio di licenze, la modalità di riscatto automatico (`AutoClaim`) rimane permanentemente disabilitata (`AUTO_CLAIM_UNSUPPORTED`). Invece, utilizza una coda di riscatto assistita con simulazione dry-run e whitelist di URL (`sfv_core::url_guard`).
- **Pianificatore in Background e System Tray (`sfv-scheduler`)**: Scansioni periodiche automatizzate con backoff esponenziale, configurazione delle ore di silenzio, integrazione nella tray di sistema, gestione dell'avvio automatico e notifiche native.
- **CLI Headless (`apps/cli`)**: Interfaccia a riga di comando completa che utilizza esattamente la stessa logica di base dell'applicazione desktop per server e script.
- **Interfaccia Desktop Tauri v2 (`apps/desktop`)**: 11 viste immersive, procedura guidata di onboarding in 12 passaggi, localizzazione completa in inglese e tedesco (architettura i18n espandibile), commutazione tema scuro/chiaro e conformità WCAG-AA.

---

## 🛡️ Architettura e Crates

SteamFreeVault è strutturato come un Cargo Workspace modulare:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Modelli di dominio, regole di classificazione, protezione URL, percorsi
│   ├── sfv-storage      # Migrazioni SQLite, deduplicazione, statistiche, backup
│   ├── sfv-providers    # Registro provider Steam, GamerPower, ITAD e RSS
│   ├── sfv-auth         # Steam OpenID Loopback e OS Keyring Vault
│   ├── sfv-claims       # Coda di riscatto, salvaguardie di sicurezza, simulazione dry-run
│   └── sfv-scheduler    # Polling in background, ore di silenzio, notifiche, avvio automatico
├── apps/
│   ├── desktop          # Interfaccia Tauri v2 + React 19 + TypeScript + Tailwind CSS
│   └── cli              # Interfaccia CLI Headless
└── docs/                # Architettura, sistema di design, ricerca e audit unslop
```

---

## 🛠️ Stack Tecnologico

- **Backend**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Frontend**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Desktop**: Tauri v2, WebView2.
- **Qualità e Design**: Prettier, ESLint, Ruff, Black, token di design Nano Banana 3, Clippy rigoroso `-D warnings`.

---

## 📦 Avvio Rapido e Installazione

### Prerequisiti
- Toolchain Rust Stable (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) o webkit2gtk / build-essential (Linux)

### Compilazione e Avvio dell'Applicazione Desktop
```bash
# Installa le dipendenze del frontend
pnpm --dir apps/desktop install

# Avvia la modalità di sviluppo Tauri
pnpm --dir apps/desktop tauri dev
```

### Compilazione e Avvio della CLI
```bash
# Compila la CLI headless
cargo build --release --bin steamfreevault

# Verifica lo stato della CLI
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Qualità e Verifica dei Test

Tutti i test del workspace Rust, i test unitari del frontend e i test E2E di Playwright vengono eseguiti con una percentuale di successo del 100%:

```bash
# Esegui tutti i controlli e i test del workspace Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Esegui i test del frontend e i controlli E2E
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Licenza

Concesso in licenza con la **Licenza MIT**. Per ulteriori dettagli, consultare il file `LICENSE`.

<div align="center">
  <p>🤖 Generato con Claude Code • Sistema di Design Nano Banana 3</p>
</div>
