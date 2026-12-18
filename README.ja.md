<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>Steamの永久無料ゲームやDLCを発見、管理、請求するための、究極かつ安全で高パフォーマンスなRust & TauriデスクトップおよびCLIスイート</strong>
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


## 🌟 概要

**SteamFreeVault**は、期間限定のセールを逃すことなく、Steam上の永久無料ゲーム、100%割引、およびGiveawayを発見・管理したいゲーマーやコレクターのためのプロフェッショナルなデスクトップおよびCLIアプリケーションです。

高パフォーマンスな**Rust Workspace**バックエンドと超高速な**Tauri v2 + React 19**ユーザーインターフェイスで構築されており、絶対的な安全性、OSキーリングによる安全なトークン保存、堅牢なSQLite永続性、そして洗練された**Nano Banana 3**デザインシステムを統合しています。

---

## 🚀 主な機能

- **マルチプロバイダーエンジン (`sfv-providers`)**: Steam Store API、GamerPower Giveaways、IsThereAnyDeal (ITAD)、および検証済みのRSSフィードからライブのオファーを自動重複排除付きで集約します。
- **セキュア認証 & クレデンシャル・バルト (`sfv-auth`)**: 公式のSteam OpenID Loopback認証を統合し、セッショントークンをOSのセキュアキーリング（Windows Credential Manager / macOS Keychain / Linux Secret Service）に安全に保存します。ディスク上に平文の機密情報は残りません。
- **アシスト型請求キュー (`sfv-claims`)**: 厳格なセキュリティガイドラインに従って請求のライフサイクルを管理します。注意：Valveは公式の自動ライセンス請求APIを提供していないため、自動請求モード (`AutoClaim`) は永続的に無効化されています (`AUTO_CLAIM_UNSUPPORTED`)。代わりに、ドライランシミュレーションとURLホワイトリスト（`sfv_core::url_guard`）を備えたアシスト型請求キューを使用します。
- **バックグラウンドスケジューラー & システムトレイ (`sfv-scheduler`)**: 指数バックオフ付きの自動定期スキャン、クワイエットアワー（おやすみ時間）の設定、システムトレイ統合、自動起動管理、ネイティブ通知機能。
- **ヘッドレスCLI (`apps/cli`)**: サーバーやスクリプト向けに、デスクトップアプリと全く同じコアロジックを利用する本格的なコマンドラインインターフェイス。
- **Tauri v2 デスクトップUI (`apps/desktop`)**: 11種類の没入型ビュー、12ステップのオンボーディングウィザード、英語・ドイツ語の完全ローカライズ（拡張可能なi18nアーキテクチャ）、ダーク/ライトテーマ切り替え、WCAG-AA準拠。

---

## 🛡️ アーキテクチャ & クレート

SteamFreeVaultは、モジュール式のCargo Workspaceとして構成されています。

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # ドメインモデル、分類規則、URLガード、パス解決、ロギング
│   ├── sfv-storage      # SQLiteマイグレーション、重複排除、統計、バックアップ
│   ├── sfv-providers    # Steam、GamerPower、ITAD、RSSプロバイダーレジストリ
│   ├── sfv-auth         # Steam OpenID Loopback & OSキーリング・バルト
│   ├── sfv-claims       # 請求キュー、セキュリティガードレール、ドライランシミュレーション
│   └── sfv-scheduler    # バックグラウンドポーリング、クワイエットアワー、通知、自動起動
├── apps/
│   ├── desktop          # Tauri v2 + React 19 + TypeScript + Tailwind CSS UI
│   └── cli              # ヘッドレスCLIインターフェイス
└── docs/                # アーキテクチャ、デザインシステム、リサーチ、unslop監査
```

---

## 🛠️ 技術スタック

- **バックエンド**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **フロントエンド**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **デスクトップ**: Tauri v2, WebView2.
- **品質 & デザイン**: Prettier, ESLint, Ruff, Black, Nano Banana 3デザイン変数、厳格なClippy警告チェック (`-D warnings`)。

---

## 📦 クイックスタート & インストール

### 前提条件
- Rust Stable ツールチェーン (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) または webkit2gtk / build-essential (Linux)

### デスクトップアプリのビルドと起動
```bash
# フロントエンド依存関係のインストール
pnpm --dir apps/desktop install

# Tauri開発モードの起動
pnpm --dir apps/desktop tauri dev
```

### CLIのビルドと実行
```bash
# ヘッドレスCLIのビルド
cargo build --release --bin steamfreevault

# CLIステータスの確認
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 品質 & テスト検証

すべてのRustワークスペーステスト、フロントエンドユニットテスト、Playwright E2Eブラウザテストが100%の成功率でパスします：

```bash
# すべてのRustワークスペースチェックとテストの実行
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# フロントエンドテストとE2Eチェックの実行
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 ライセンス

**MITライセンス**の下でライセンスされています。詳細は `LICENSE` ファイルをご覧ください。

<div align="center">
  <p>🤖 Claude Codeで生成 • Nano Banana 3 デザインシステム</p>
</div>
