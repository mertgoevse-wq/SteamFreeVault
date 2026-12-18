<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora — Universal Gaming Vault" width="100%">
</p>


# 🎮 Project Aurora — Project Aurora — SteamFreeVault v2.0.0

<p align="center">
  <strong>Project Aurora — The Universal Game Wall, Game Cinema & Secure Claim Suite</strong>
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

## 🌟 Overview

**SteamFreeVault** is a professional desktop and CLI application built for gamers and collectors who want to discover, track, and claim permanent free-to-keep games, 100% discount promotions, and promotional giveaways on Steam without missing limited-time offers. 

Engineered with a high-performance **Rust workspace** backend and a blazing-fast **Tauri v2 + React 19** frontend, SteamFreeVault combines absolute security, zero plaintext secret storage, robust offline SQLite persistence, and an elegant **Nano Banana 3** design system.

---

## 🚀 Key Features

- **Multi-Provider Discovery Engine (`sfv-providers`)**: Aggregates live offers from Steam Store API, GamerPower giveaways, IsThereAnyDeal (ITAD), and verified RSS feeds with automatic deduplication.
- **Secure Authentication & Credential Vault (`sfv-auth`)**: Integrates official Steam OpenID loopback authentication and stores session tokens securely in the OS native credential vault (Windows Credential Manager / macOS Keychain / Linux Secret Service). Zero plaintext secrets on disk.
- **Assisted Claim Queue (`sfv-claims`)**: Manages claim lifecycles with strict safety guards. Note: As Valve does not provide an authorized automatic store license claim API, automatic claiming (`AutoClaim`) remains permanently disabled (`AUTO_CLAIM_UNSUPPORTED`), operating via a bulletproof Assisted Claim Queue with dry-run CI simulation and URL allowlisting (`sfv_core::url_guard`).
- **Background Scheduler & System Tray (`sfv-scheduler`)**: Automated periodic scanning with exponential backoff, quiet hours configuration, system tray integration, autostart management, and native OS notifications.
- **Headless CLI (`apps/cli`)**: Full-featured command-line interface sharing the exact same core business logic as the desktop app for headless servers, scripts, and automation.
- **Tauri v2 Desktop UI (`apps/desktop`)**: 11 immersive views, 12-step onboarding wizard, full English and German localization (with extensible i18n architecture), eight color palettes plus a system-following preference, a command palette, and WCAG AA contrast compliance verified per palette by `node tools/palette-check.mjs`.

---

## 🛡️ Architecture & Crates

SteamFreeVault is structured as a robust Cargo workspace:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Domain models, classification rules, URL guard, path resolution, logging
│   ├── sfv-storage      # SQLite migrations, deduplication, statistics, backup, restore
│   ├── sfv-providers    # Steam, GamerPower, ITAD, and RSS provider registry
│   ├── sfv-auth         # Steam OpenID loopback & OS native credential vault
│   ├── sfv-claims       # Claim queue, safety guardrails, dry-run simulation
│   └── sfv-scheduler    # Background polling, quiet hours, notifications, autostart
├── apps/
│   ├── desktop          # Tauri v2 + React 19 + TypeScript + Tailwind CSS UI
│   └── cli              # Headless CLI interface
└── docs/                # Architecture, design system, research, and unslop audits
```

---

## 🛠️ Tech Stack

- **Backend**: Rust 2024 Edition, Tokio async runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Frontend**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Desktop**: Tauri v2, WebView2.
- **Quality & Design**: Prettier, ESLint, Ruff, Black, Nano Banana 3 design tokens, strict clippy `-D warnings`.

---

## 📦 Quick Start & Installation

### Prerequisites
- Rust stable toolchain (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) or webkit2gtk / build-essential (Linux)

### Build & Run Desktop App
```bash
# Install frontend dependencies
pnpm --dir apps/desktop install

# Run Tauri development mode
pnpm --dir apps/desktop tauri dev
```

### Build & Run CLI
```bash
# Build headless CLI
cargo build --release --bin steamfreevault

# Check CLI health & status
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Quality & Test Verification

All workspace tests, frontend unit tests, and Playwright E2E browser tests pass with 100% success:

```bash
# Run all Rust workspace checks & tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Run frontend tests & E2E browser checks
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 License

Distributed under the **MIT License**. See `LICENSE` for more information.

<div align="center">
  <p>🤖 Generated with Claude Code • Nano Banana 3 Design System</p>
</div>
