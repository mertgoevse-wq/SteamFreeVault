<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>La suite definitiva, segura y de alto rendimiento en Rust y Tauri para escritorio y CLI para descubrir, gestionar y reclamar juegos y DLCs gratuitos permanentes en Steam</strong>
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


## 🌟 Descripción General

**SteamFreeVault** es una aplicación profesional de escritorio y CLI para jugadores y coleccionistas que desean descubrir y gestionar juegos permanentemente gratuitos, descuentos del 100% y sorteos en Steam sin perderse ninguna oferta por tiempo limitado.

Desarrollada con un backend de alto rendimiento en **Rust Workspace** y una interfaz ultrarrápida basada en **Tauri v2 + React 19**, SteamFreeVault combina seguridad absoluta, almacenamiento cifrado en el llavero del sistema operativo, persistencia robusta en SQLite y el elegante sistema de diseño **Nano Banana 3**.

---

## 🚀 Características Principales

- **Motor Multi-Proveedor (`sfv-providers`)**: Agrega ofertas en vivo desde la API de Steam Store, GamerPower Giveaways, IsThereAnyDeal (ITAD) y fuentes RSS verificadas con deduplicación automática.
- **Autenticación Segura y Almacenamiento de Credenciales (`sfv-auth`)**: Integra la autenticación oficial Steam OpenID Loopback y almacena tokens de sesión de forma segura en el llavero del sistema operativo (Windows Credential Manager / macOS Keychain / Linux Secret Service). Sin secretos en texto plano en el disco.
- **Cola de Reclamos Asistida (`sfv-claims`)**: Gestiona los ciclos de vida de reclamos con estrictas pautas de seguridad. Nota: Dado que Valve no ofrece una API oficial automatizada de licencias, el modo de reclamo automático (`AutoClaim`) permanece permanentemente deshabilitado (`AUTO_CLAIM_UNSUPPORTED`). En su lugar, utiliza una cola de reclamos asistida con simulación dry-run y lista blanca de URLs (`sfv_core::url_guard`).
- **Programador en Segundo Plano y Bandeja del Sistema (`sfv-scheduler`)**: Escaneos periódicos automatizados con retroceso exponencial, configuración de horas de silencio, integración en la bandeja del sistema, gestión de inicio automático y notificaciones nativas.
- **CLI Headless (`apps/cli`)**: Interfaz de línea de comandos completa que utiliza exactamente la misma lógica central que la aplicación de escritorio para servidores y scripts.
- **Interfaz de Escritorio Tauri v2 (`apps/desktop`)**: 11 vistas inmersivas, asistente de incorporación de 12 pasos, localización completa en inglés y alemán (arquitectura i18n ampliable), alternancia de tema oscuro/claro y conformidad WCAG-AA.

---

## 🛡️ Arquitectura y Crates

SteamFreeVault está estructurado como un Cargo Workspace modular:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Modelos de dominio, reglas de clasificación, protección de URLs, rutas
│   ├── sfv-storage      # Migraciones SQLite, deduplicación, estadísticas, respaldos
│   ├── sfv-providers    # Registro de proveedores Steam, GamerPower, ITAD y RSS
│   ├── sfv-auth         # Steam OpenID Loopback y OS Keyring Vault
│   ├── sfv-claims       # Cola de reclamos, salvaguardas de seguridad, simulación dry-run
│   └── sfv-scheduler    # Sondeo en segundo plano, horas de silencio, notificaciones, autostart
├── apps/
│   ├── desktop          # Interfaz Tauri v2 + React 19 + TypeScript + Tailwind CSS
│   └── cli              # Interfaz CLI Headless
└── docs/                # Arquitectura, sistema de diseño, investigación y auditorías unslop
```

---

## 🛠️ Pila Tecnológica

- **Backend**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Frontend**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Escritorio**: Tauri v2, WebView2.
- **Calidad y Diseño**: Prettier, ESLint, Ruff, Black, tokens de diseño Nano Banana 3, Clippy estricto `-D warnings`.

---

## 📦 Inicio Rápido e Instalación

### Requisitos previos
- Cadena de herramientas Rust Stable (`rustup`)
- Node.js LTS y pnpm
- MSVC Build Tools (Windows) o webkit2gtk / build-essential (Linux)

### Construir y Ejecutar la Aplicación de Escritorio
```bash
# Instalar dependencias del frontend
pnpm --dir apps/desktop install

# Iniciar el modo de desarrollo de Tauri
pnpm --dir apps/desktop tauri dev
```

### Construir y Ejecutar la CLI
```bash
# Construir la CLI headless
cargo build --release --bin steamfreevault

# Verificar el estado de la CLI
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Calidad y Verificación de Pruebas

Todas las pruebas del workspace de Rust, pruebas unitarias de frontend y pruebas E2E de Playwright se ejecutan con un 100% de éxito:

```bash
# Ejecutar todas las verificaciones y pruebas del workspace de Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Ejecutar pruebas de frontend y verificaciones E2E
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Licencia

Licenciado bajo la **Licencia MIT**. Consulte el archivo `LICENSE` para más detalles.

<div align="center">
  <p>🤖 Generado con Claude Code • Sistema de Diseño Nano Banana 3</p>
</div>
