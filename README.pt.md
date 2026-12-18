<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>A suíte definitiva, segura e de alto desempenho em Rust e Tauri para desktop e CLI para descobrir, gerenciar e resgatar jogos e DLCs gratuitos permanentes no Steam</strong>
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


## 🌟 Visão Geral

O **SteamFreeVault** é uma aplicação profissional de desktop e CLI para jogadores e colecionadores que desejam descobrir e gerenciar jogos permanentemente gratuitos, descontos de 100% e brindes no Steam sem perder nenhuma oferta por tempo limitado.

Desenvolvido com um backend de alto desempenho em **Rust Workspace** e uma interface ultrarrápida baseada em **Tauri v2 + React 19**, o SteamFreeVault combina segurança absoluta, armazenamento seguro de tokens no chaveiro do sistema operacional, persistência robusta em SQLite e o elegante sistema de design **Nano Banana 3**.

---

## 🚀 Principais Recursos

- **Motor Multi-Provedor (`sfv-providers`)**: Agrega ofertas ao vivo da API da Steam Store, GamerPower Giveaways, IsThereAnyDeal (ITAD) e feeds RSS verificados com desduplicação automática.
- **Autenticação Segura e Cofre de Credenciais (`sfv-auth`)**: Integra a autenticação oficial Steam OpenID Loopback e armazena tokens de sessão de forma segura no gerenciador de credenciais do sistema operacional (Windows Credential Manager / macOS Keychain / Linux Secret Service). Sem segredos em texto puro no disco.
- **Fila de Resgate Assistida (`sfv-claims`)**: Gerencia ciclos de vida de resgate com diretrizes rígidas de segurança. Nota: Como a Valve não oferece uma API oficial automatizada de licenças, o modo de resgate automático (`AutoClaim`) permanece permanentemente desativado (`AUTO_CLAIM_UNSUPPORTED`). Em vez disso, utiliza uma fila assistida com simulação dry-run e lista de permissões de URLs (`sfv_core::url_guard`).
- **Agendador em Segundo Plano e Bandeja do Sistema (`sfv-scheduler`)**: Varreduras periódicas automatizadas com backoff exponencial, configuração de horas de silêncio, integração com a bandeja do sistema, gerenciamento de inicialização automática e notificações nativas.
- **CLI Headless (`apps/cli`)**: Interface de linha de comando completa que utiliza exatamente a mesma lógica central da aplicação de desktop para servidores e scripts.
- **Interface de Desktop Tauri v2 (`apps/desktop`)**: 11 visualizações imersivas, assistente de integração de 12 etapas, localização completa em inglês e alemão (arquitetura i18n expansível), alternância de tema claro/escuro e conformidade WCAG-AA.

---

## 🛡️ Arquitetura e Crates

O SteamFreeVault é estruturado como um Cargo Workspace modular:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Modelos de domínio, regras de classificação, proteção de URLs, rotas
│   ├── sfv-storage      # Migrações SQLite, desduplicação, estatísticas, backups
│   ├── sfv-providers    # Registro de provedores Steam, GamerPower, ITAD e RSS
│   ├── sfv-auth         # Steam OpenID Loopback e OS Keyring Vault
│   ├── sfv-claims       # Fila de resgate, salvaguardas de segurança, simulação dry-run
│   └── sfv-scheduler    # Polling em segundo plano, horas de silêncio, notificações, autostart
├── apps/
│   ├── desktop          # Interface Tauri v2 + React 19 + TypeScript + Tailwind CSS
│   └── cli              # Interface CLI Headless
└── docs/                # Arquitetura, sistema de design, pesquisa e auditorias unslop
```

---

## 🛠️ Pilha Tecnológica

- **Backend**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Frontend**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Desktop**: Tauri v2, WebView2.
- **Qualidade e Design**: Prettier, ESLint, Ruff, Black, tokens de design Nano Banana 3, Clippy estrito `-D warnings`.

---

## 📦 Início Rápido e Instalação

### Pré-requisitos
- Cadeia de ferramentas Rust Stable (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) ou webkit2gtk / build-essential (Linux)

### Construir e Executar a Aplicação de Desktop
```bash
# Instalar dependências do frontend
pnpm --dir apps/desktop install

# Iniciar o modo de desenvolvimento Tauri
pnpm --dir apps/desktop tauri dev
```

### Construir e Executar a CLI
```bash
# Compilar a CLI headless
cargo build --release --bin steamfreevault

# Verificar o status da CLI
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Qualidade e Verificação de Testes

Todos os testes do workspace Rust, testes unitários de frontend e testes E2E do Playwright são executados com 100% de sucesso:

```bash
# Executar todas as verificações e testes do workspace Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Executar testes de frontend e verificações E2E
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Licencia

Licenciado sob a **Licença MIT**. Consulte o arquivo `LICENSE` para mais detalhes.

<div align="center">
  <p>🤖 Gerado com Claude Code • Sistema de Design Nano Banana 3</p>
</div>
