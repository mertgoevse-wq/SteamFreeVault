<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>基于 Rust 与 Tauri 构建的终极、安全且高性能桌面与 CLI 套件，用于发现、管理和领取 Steam 永久免费游戏及 DLC</strong>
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


## 🌟 概览

**SteamFreeVault** 是一款专为玩家和收藏家打造的专业桌面及命令行（CLI）应用程序，旨在帮助用户发现和管理 Steam 上的永久免费游戏、100% 折扣以及福利发放，绝不错过任何限时优惠。

SteamFreeVault 采用高性能的 **Rust Workspace** 后端与极速的 **Tauri v2 + React 19** 用户界面构建，完美融合了绝对安全性、操作系统密钥链凭据存储、稳健的 SQLite 持久化以及优雅的 **Nano Banana 3** 设计系统。

---

## 🚀 核心功能

- **多提供商引擎 (`sfv-providers`)**：自动去重并聚合来自 Steam Store API、GamerPower Giveaways、IsThereAnyDeal (ITAD) 以及经过验证的 RSS 订阅源的实时特惠信息。
- **安全认证与凭据保险库 (`sfv-auth`)**：集成官方 Steam OpenID Loopback 认证，并将会话令牌安全存储在操作系统密钥链（Windows Credential Manager / macOS Keychain / Linux Secret Service）中，磁盘上绝不保存明文机密。
- **辅助申领队列 (`sfv-claims`)**：通过严格的安全准则管理申领生命周期。注意：由于 Valve 不提供官方自动授权许可证 API，自动申领模式 (`AutoClaim`) 保持永久禁用状态 (`AUTO_CLAIM_UNSUPPORTED`)。取而代之的是带有空跑（dry-run）模拟和 URL 白名单的辅助申领队列（`sfv_core::url_guard`）。
- **后台调度器与系统托盘 (`sfv-scheduler`)**：具有指数退避机制的自动定期扫描、免打扰时间（Quiet Hours）配置、系统托盘集成、自启动管理以及原生桌面通知。
- **无头命令行工具 (`apps/cli`)**：功能完备的命令行界面，为服务器和脚本提供与桌面端完全相同的核心逻辑。
- **Tauri v2 桌面界面 (`apps/desktop`)**：11 种沉浸式视图、12 步新手引导向导、完整的英语和德语本地化（可扩展的 i18n 架构）、暗黑/明亮主题切换以及符合 WCAG-AA 标准。

---

## 🛡️ 架构与 Crates

SteamFreeVault 采用模块化的 Cargo Workspace 结构：

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # 领域模型、分类规则、URL 保护、路径解析、日志记录
│   ├── sfv-storage      # SQLite 迁移、去重、统计信息、备份与恢复
│   ├── sfv-providers    # Steam、GamerPower、ITAD 和 RSS 提供商注册表
│   ├── sfv-auth         # Steam OpenID Loopback 及 OS 密钥链保险库
│   ├── sfv-claims       # 申领队列、安全护栏、干运行（dry-run）模拟
│   └── sfv-scheduler    # 后台轮询、免打扰时间、通知、自启动管理
├── apps/
│   ├── desktop          # Tauri v2 + React 19 + TypeScript + Tailwind CSS UI
│   └── cli              # 无头 CLI 界面
└── docs/                # 架构、设计系统、研究与 unslop 审计
```

---

## 🛠️ 技术栈

- **后端**：Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring。
- **前端**：React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E。
- **桌面端**：Tauri v2, WebView2。
- **质量与设计**：Prettier, ESLint, Ruff, Black, Nano Banana 3 设计令牌，严格的 Clippy 警告检查（`-D warnings`）。

---

## 📦 快速开始与安装

### 前提条件
- Rust Stable 工具链 (`rustup`)
- Node.js LTS & pnpm
- MSVC 构建工具（Windows）或 webkit2gtk / build-essential（Linux）

### 构建并运行桌面应用
```bash
# 安装前端依赖
pnpm --dir apps/desktop install

# 启动 Tauri 开发模式
pnpm --dir apps/desktop tauri dev
```

### 构建并运行 CLI
```bash
# 构建无头 CLI
cargo build --release --bin steamfreevault

# 检查 CLI 状态
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 质量与测试验证

所有 Rust 工作区测试、前端单元测试以及 Playwright E2E 浏览器测试均以 100% 的成功率通过：

```bash
# 运行所有 Rust 工作区检查与测试
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 运行前端测试与 E2E 浏览器检查
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 许可证

本项目采用 **MIT 许可证** 开源。详情请参阅 `LICENSE` 文件。

<div align="center">
  <p>🤖 由 Claude Code 生成 • Nano Banana 3 设计系统</p>
</div>
