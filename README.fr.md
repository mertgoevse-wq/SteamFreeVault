<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>La suite ultime, sécurisée et performante en Rust et Tauri pour bureau et CLI afin de découvrir, gérer et réclamer des jeux et DLCs gratuits permanents sur Steam</strong>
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


## 🌟 Vue d'ensemble

**SteamFreeVault** est une application professionnelle de bureau et CLI pour les joueurs et collectionneurs qui souhaitent découvrir et gérer des jeux définitivement gratuits, des réductions de 100 % et des cadeaux sur Steam sans rater aucune offre à durée limitée.

Développée avec un backend haute performance en **Rust Workspace** et une interface ultra-rapide propulsée par **Tauri v2 + React 19**, SteamFreeVault allie sécurité absolue, stockage sécurisé des jetons dans le trousseau du système d'exploitation, persistance SQLite robuste et le système de design élégant **Nano Banana 3**.

---

## 🚀 Caractéristiques Principales

- **Moteur Multi-Fournisseur (`sfv-providers`)** : Agrège les offres en direct de l'API Steam Store, de GamerPower Giveaways, d'IsThereAnyDeal (ITAD) et de flux RSS vérifiés avec déduplication automatique.
- **Authentification Sécurisée & Coffre de Secrets (`sfv-auth`)** : Intègre l'authentification officielle Steam OpenID Loopback et stocke les jetons de session en toute sécurité dans le gestionnaire d'identifiants du système d'exploitation (Windows Credential Manager / macOS Keychain / Linux Secret Service). Aucun secret en clair sur le disque.
- **File d'Attente de Réclamation Assistée (`sfv-claims`)** : Gère les cycles de vie des réclamations avec des directives de sécurité strictes. Remarque : Valve ne proposant pas d'API de réclamation de licence automatisée officielle, le mode de réclamation automatique (`AutoClaim`) reste définitivement désactivé (`AUTO_CLAIM_UNSUPPORTED`). À la place, une file d'attente assistée avec simulation dry-run et liste blanche d'URL (`sfv_core::url_guard`) est utilisée.
- **Planificateur en Arrière-Plan & Tray (`sfv-scheduler`)** : Scans périodiques automatisés avec backoff exponentiel, configuration des heures calmes, intégration dans la barre des tâches, gestion du démarrage automatique et notifications natives.
- **CLI Headless (`apps/cli`)** : Interface en ligne de commande complète partageant exactement la même logique centrale que l'application de bureau pour les serveurs et les scripts.
- **Interface Bureau Tauri v2 (`apps/desktop`)** : 11 vues immersives, assistant d'accueil en 12 étapes, localisation complète en anglais et en allemand (architecture i18n extensible), bascule de thème sombre/clair et conformité WCAG-AA.

---

## 🛡️ Architecture & Crates

SteamFreeVault est structuré comme un espace de travail Cargo modulaire :

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Modèles de domaine, règles de classification, protection d'URL, chemins
│   ├── sfv-storage      # Migrations SQLite, déduplication, statistiques, sauvegardes
│   ├── sfv-providers    # Registre des fournisseurs Steam, GamerPower, ITAD et RSS
│   ├── sfv-auth         # Steam OpenID Loopback et OS Keyring Vault
│   ├── sfv-claims       # File d'attente de réclamation, garanties de sécurité, simulation dry-run
│   └── sfv-scheduler    # Polling en arrière-plan, heures calmes, notifications, démarrage auto
├── apps/
│   ├── desktop          # Interface Tauri v2 + React 19 + TypeScript + Tailwind CSS
│   └── cli              # Interface CLI Headless
└── docs/                # Architecture, système de design, recherche et audits unslop
```

---

## 🛠️ Pile Technologique

- **Backend** : Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Frontend** : React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Bureau** : Tauri v2, WebView2.
- **Qualité & Design** : Prettier, ESLint, Ruff, Black, jetons de design Nano Banana 3, Clippy strict `-D warnings`.

---

## 📦 Démarrage Rapide & Installation

### Prérequis
- Chaîne d'outils Rust Stable (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) ou webkit2gtk / build-essential (Linux)

### Construire et Lancer l'Application Bureau
```bash
# Installer les dépendances du frontend
pnpm --dir apps/desktop install

# Lancer le mode développement Tauri
pnpm --dir apps/desktop tauri dev
```

### Construire et Lancer la CLI
```bash
# Compiler la CLI headless
cargo build --release --bin steamfreevault

# Vérifier l'état de la CLI
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Qualité & Vérification des Tests

Tous les tests du workspace Rust, tests unitaires frontend et tests E2E Playwright s'exécutent avec 100 % de réussite :

```bash
# Exécuter toutes les vérifications et tests du workspace Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Exécuter les tests frontend et vérifications E2E
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Licence

Distribué sous la **licence MIT**. Voir le fichier `LICENSE` pour plus de détails.

<div align="center">
  <p>🤖 Généré avec Claude Code • Système de design Nano Banana 3</p>
</div>
