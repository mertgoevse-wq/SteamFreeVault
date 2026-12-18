<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>Современный, безопасный и высокопроизводительный набор инструментов на Rust и Tauri (десктоп и CLI) для поиска, управления и получения навсегда бесплатных игр и DLC в Steam</strong>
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


## 🌟 Обзор

**SteamFreeVault**: это профессиональное десктопное приложение и CLI-утилита для игроков и коллекционеров, которые хотят находить и управлять навсегда бесплатными играми, 100% скидками и раздачами в Steam, не пропуская ни одной временной акции.

Созданный на базе производительного бэкенда **Rust Workspace** и молниеносного интерфейса **Tauri v2 + React 19**, SteamFreeVault объединяет абсолютную безопасность, безопасное хранение токенов в системном ключе (Keyring), надежную персистентность SQLite и элегантную дизайн-систему **Nano Banana 3**.

---

## 🚀 Основные возможности

- **Мультипровайдерный движок (`sfv-providers`)**: Агрегирует актуальные предложения из Steam Store API, раздач GamerPower, IsThereAnyDeal (ITAD) и проверенных RSS-лент с автоматической дедупликацией.
- **Безопасная аутентификация и хранилище учетных данных (`sfv-auth`)**: Интегрирует официальную аутентификацию Steam OpenID Loopback и надежно сохраняет токены сеанса в системном менеджере ключей (Windows Credential Manager / macOS Keychain / Linux Secret Service). Никаких секретов в открытом виде на диске.
- **Очередь с поддержкой получения (`sfv-claims`)**: Управляет жизненным циклом запросов с соблюдением строгих правил безопасности. Примечание: Поскольку Valve не предоставляет официальный API для автоматического получения лицензий, режим автополучения (`AutoClaim`) навсегда отключен (`AUTO_CLAIM_UNSUPPORTED`). Вместо этого используется очередь с симуляцией dry-run и белым списком URL (`sfv_core::url_guard`).
- **Фоновый планировщик и системный тре (`sfv-scheduler`)**: Автоматизированные периодические сканирования с экспоненциальной задержкой, настройка часов тишины (Quiet Hours), интеграция с треем, управление автозапуском и нативные уведомления.
- **Интерфейс командной строки CLI (`apps/cli`)**: Полноценная консольная утилита, использующая ту же самую логику ядра, что и десктопное приложение, для серверов и скриптов.
- **Десктопный интерфейс Tauri v2 (`apps/desktop`)**: 11 погружающих экранов, 12-шаговый мастер начальной настройки, полная локализация на английский и немецкий языки (расширяемая i18n архитектура), переключение темной/светлой темы и соответствие стандарту WCAG-AA.

---

## 🛡️ Архитектура и крейты

SteamFreeVault организован как модульный Cargo Workspace:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Доменные модели, правила классификации, защита URL, разрешение путей
│   ├── sfv-storage      # Миграции SQLite, дедупликация, статистика, бэкапы и восстановление
│   ├── sfv-providers    # Реестр провайдеров Steam, GamerPower, ITAD и RSS
│   ├── sfv-auth         # Steam OpenID Loopback и хранилище ОС Keyring
│   ├── sfv-claims       # Очередь запросов, защитные механизмы, симуляция dry-run
│   └── sfv-scheduler    # Фоновый опрос, часы тишины, уведомления, автозапуск
├── apps/
│   ├── desktop          # Интерфейс Tauri v2 + React 19 + TypeScript + Tailwind CSS
│   └── cli              # Консольный интерфейс CLI
└── docs/                # Архитектура, дизайн-система, исследования и unslop-аудиты
```

---

## 🛠️ Технологический стек

- **Бэкенд**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Фронтенд**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Десктоп**: Tauri v2, WebView2.
- **Качество и дизайн**: Prettier, ESLint, Ruff, Black, токены дизайна Nano Banana 3, строгий Clippy `-D warnings`.

---

## 📦 Быстрый старт и установка

### Предварительные требования
- Инструментарий Rust Stable (`rustup`)
- Node.js LTS и pnpm
- MSVC Build Tools (Windows) или webkit2gtk / build-essential (Linux)

### Сборка и запуск десктопного приложения
```bash
# Установка зависимостей фронтенда
pnpm --dir apps/desktop install

# Запуск режима разработки Tauri
pnpm --dir apps/desktop tauri dev
```

### Сборка и запуск CLI
```bash
# Сборка headless CLI
cargo build --release --bin steamfreevault

# Проверка состояния CLI
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Качество и проверка тестов

Все тесты рабочей области Rust, модульные тесты фронтенда и E2E браузерные тесты Playwright проходят успешно со 100% результатом:

```bash
# Запуск всех проверок и тестов Rust Workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Запуск тестов фронтенда и E2E проверок
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Лицензия

Распространяется под **лицензией MIT**. Подробности см. в файле `LICENSE`.

<div align="center">
  <p>🤖 Сгенерировано с помощью Claude Code • Дизайн-система Nano Banana 3</p>
</div>
