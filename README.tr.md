<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>


# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>Steam'deki kalıcı olarak ücretsiz oyunları ve DLC'leri keşfetmek, yönetmek ve talep etmek için nihai, güvenli ve yüksek performanslı Rust & Tauri masaüstü ve CLI paketi</strong>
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


## 🌟 Genel Bakış

**SteamFreeVault**, oyuncuların ve koleksiyonerlerin Steam'deki kalıcı olarak ücretsiz oyunları, %100 indirimleri ve çekilişleri kaçırmadan keşfetmeleri için geliştirilmiş profesyonel bir masaüstü ve komut satırı (CLI) uygulamasıdır.

Yüksek performanslı bir **Rust Workspace** arka ucu ve son derece hızlı **Tauri v2 + React 19** kullanıcı arayüzü ile oluşturulan SteamFreeVault; diskte şifrelenmemiş kimlik bilgisi tutmama, sağlam SQLite kalıcılığı ve zarif **Nano Banana 3** tasarım sistemini birleştirir.

---

## 🚀 Temel Özellikler

- **Çoklu Sağlayıcı Motoru (`sfv-providers`)**: Steam Store API, GamerPower, IsThereAnyDeal (ITAD) ve doğrulanmış RSS beslemelerinden canlı fırsatları otomatik tekilleştirme ile toplar.
- **Güvenli Kimlik Doğrulama & Vault (`sfv-auth`)**: Resmi Steam OpenID Loopback kimlik doğrulamasını entegre eder ve oturum belirteçlerini işletim sisteminin güvenli anahtar zincirinde (Windows Credential Manager / macOS Keychain / Linux Secret Service) saklar.
- **Destekli Talep Kuyruğu (`sfv-claims`)**: Katı güvenlik kurallarıyla talep yaşam döngülerini yönetir. Not: Valve yetkili bir otomatik lisans talep API'si sunmadığı için, otomatik talep modu (`AutoClaim`) kalıcı olarak devre dışıdır (`AUTO_CLAIM_UNSUPPORTED`). Bunun yerine kuru çalışma (dry-run) simülasyonu ve URL beyaz listesi içeren güvenli bir kuyruk sunar.
- **Arka Plan Zamanlayıcı & Sistem Tepsisi (`sfv-scheduler`)**: Üstel geri çekilme (exponential backoff), sessiz saatler, sistem tepsisi entegrasyonu, başlangıç yönetimi ve yerel bildirimlerle otomatik taramalar.
- **Headless CLI (`apps/cli`)**: Sunucular ve komut dosyaları için masaüstü uygulamasıyla aynı çekirdek mantığı kullanan eksiksiz CLI arayüzü.
- **Tauri v2 Masaüstü Arayüzü (`apps/desktop`)**: 11 sürükleyici görünüm, 12 adımlı karşılama kılavuzu, tam İngilizce ve Almanca yerelleştirme (genişletilebilir i18n mimarisi), koyu/açık tema değiştirme ve WCAG-AA uyumluluğu.

---

## 🛡️ Mimari & Modüller

SteamFreeVault modüler bir Cargo Workspace olarak yapılandırılmıştır:

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core         # Alan modelleri, sınıflandırma kuralları, URL koruması, yol çözünürlüğü
│   ├── sfv-storage      # SQLite geçişleri, tekilleştirme, istatistikler, yedekleme
│   ├── sfv-providers    # Steam, GamerPower, ITAD ve RSS sağlayıcı kayıt defteri
│   ├── sfv-auth         # Steam OpenID Loopback & OS Keyring Vault
│   ├── sfv-claims       # Talep kuyruğu, güvenlik korumaları, dry-run simülasyonu
│   └── sfv-scheduler    # Arka plan yoklama, sessiz saatler, bildirimler, otomatik başlatma
├── apps/
│   ├── desktop          # Tauri v2 + React 19 + TypeScript + Tailwind CSS Arayüzü
│   └── cli              # Headless CLI arayüzü
└── docs/                # Mimari, tasarım sistemi, araştırma ve unslop denetimleri
```

---

## 🛠️ Teknoloji Yığını

- **Arka Uç (Backend)**: Rust 2024 Edition, Tokio Async Runtime, Rusqlite, Reqwest, Serde, Keyring.
- **Ön Uç (Frontend)**: React 19, TypeScript strict, Tailwind CSS, Lucide React, Vitest, Playwright E2E.
- **Masaüstü**: Tauri v2, WebView2.
- **Kalite & Tasarım**: Prettier, ESLint, Ruff, Black, Nano Banana 3 tasarım token'ları, katı Clippy `-D warnings`.

---

## 📦 Hızlı Başlangıç & Kurulum

### Gereksinimler
- Rust Stable Toolchain (`rustup`)
- Node.js LTS & pnpm
- MSVC Build Tools (Windows) veya webkit2gtk / build-essential (Linux)

### Masaüstü Uygulamasını Derleme ve Çalıştırma
```bash
# Ön uç bağımlılıklarını yükle
pnpm --dir apps/desktop install

# Tauri geliştirme modunu başlat
pnpm --dir apps/desktop tauri dev
```

### CLI'yı Derleme ve Çalıştırma
```bash
# Headless CLI'yı derle
cargo build --release --bin steamfreevault

# CLI durumunu kontrol et
cargo run --bin steamfreevault -- doctor
```

---

## 🧪 Kalite & Test Doğrulaması

Tüm workspace testleri, frontend birim testleri ve Playwright E2E tarayıcı testleri %100 başarıyla çalışmaktadır:

```bash
# Tüm Rust workspace kontrollerini ve testlerini çalıştır
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Frontend testlerini ve E2E tarayıcı kontrollerini çalıştır
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
```

---

## 📄 Lisans

**MIT Lisansı** altında lisanslanmıştır. Daha fazla ayrıntı için `LICENSE` dosyasına bakın.

<div align="center">
  <p>🤖 Claude Code ile oluşturuldu • Nano Banana 3 Tasarım Sistemi</p>
</div>
