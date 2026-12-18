<div align="center">

<p align="center">
  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">
</p>

# Project Aurora: SteamFreeVault v2.0.0-beta.1

<p align="center">
  <strong>Project Aurora: Your games. Your universe. Your intelligence.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.tr.md">Türkçe</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.pt.md">Português</a> |
  <a href="README.zh.md">中文</a> |
  <a href="README.hi.md">हिन्दी</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.ru.md">Русский</a>
</p>

[![CI](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml/badge.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](LICENSE)
[![Version](https://img.shields.io/badge/Pre--Release-v2.0.0--beta.1-0E7490.svg)](https://github.com/mertgoevse-wq/SteamFreeVault/releases)

</div>

---

## Overview

Project Aurora (formerly SteamFreeVault) is a local-first desktop and CLI gaming intelligence platform built with a Rust workspace, Tauri v2, React 19, TypeScript, and SQLite. It unifies multi-store game libraries, tracks verified free-to-keep promotions with strict price safety, flags cross-store duplicates and orphaned DLCs, matches hardware requirements transparently, and keeps user credentials strictly in native OS keyrings.

## Downloads and release status

Current version: `2.0.0-beta.1` (pre-release). Official binaries and checksums are published at [GitHub Releases](https://github.com/mertgoevse-wq/SteamFreeVault/releases) as release artifacts are signed and uploaded. You can build both the headless CLI and the Tauri v2 desktop app directly from source using the instructions below.

| Platform | Target architecture | Packaging formats | Current status |
| --- | --- | --- | --- |
| Windows | x86-64 | NSIS, MSI, CLI binary | Built and tested on Windows; code signing pending certificate |
| Linux | x86-64 | AppImage, DEB, RPM, CLI binary | Built and tested on Ubuntu CI |
| macOS | Apple Silicon, Intel | DMG, App bundle, CLI binary | Build workflow configured; notarization pending Apple Developer cert |

## Application screenshots

Captured deterministically via Playwright (`apps/desktop/e2e/screenshot-factory.spec.ts`) using an explicitly labeled demo dataset with zero private account credentials:

<p align="center">
  <img src="./assets/screenshots/aurora-home-1280x800.png" alt="Project Aurora Vault Overview" width="49%">
  <img src="./assets/screenshots/aurora-game-wall-1920x1080.png" alt="Project Aurora Universal Game Wall 2.0" width="49%">
</p>
<p align="center">
  <img src="./assets/screenshots/aurora-cinema-1920x1080.png" alt="Project Aurora Game Cinema" width="49%">
  <img src="./assets/screenshots/aurora-hardware-lab-1920x1080.png" alt="Project Aurora Hardware Lab" width="49%">
</p>

## Core capabilities

- Universal Game Wall 2.0: seven layouts (Cinematic Grid, Compact Grid, List, Cover Wall, Poster, Timeline, Collections) with DOM virtualization tested up to 50,000 synthetic entries under 120 rendered items.
- Claim Sentinel and price safety: 13 pre-action safety checks, persistent `claim_evidence_history`, float-free minor-unit `PriceStatus` (missing prices are never free), and permanent `AUTO_CLAIM_UNSUPPORTED` enforcement for Steam and stores without an authorized claim API.
- Aurora GameDNA identity engine: canonical game IDs, 11 relation types, 5 confidence levels, multi-signal corroboration that never auto-merges on title similarity alone, and reversible overrides.
- Intelligence modules: Duplicate Intelligence (7 warning states), DLC Guardian 2.0 with factual edition comparisons, Bundle Intelligence, local Deal Agent (`GameFit`), Hardware Lab (including Dell Latitude 5530 i5-1245U / Iris Xe preset with zero fabricated FPS), Backlog Studio and PlayNext, Collection Atlas, Vault Doctor (11 health checks with undo), Time Machine price history, Value Tracker, Game Journal, and local Concierge query routing.
- Aurora Game Cinema and safe media cache: silent trailer queue (no autoplay audio), Theater Mode, MIME and magic-byte verified 1 GiB configurable LRU cache.
- Accessibility and theming: 8 WCAG AA themes verified by 96 contrast checks (`node tools/palette-check.mjs`), full English and German desktop localization, Eco/Balanced/Immersive performance modes, and `prefers-reduced-motion` support.

## Store capability matrix

Matches `crates/sfv-providers/src/capabilities.rs` and [docs/STORE_CAPABILITIES.md](docs/STORE_CAPABILITIES.md):

| Store | Offer discovery | Library import | Assisted claim | Auto-claim | Notes |
| --- | --- | --- | --- | --- | --- |
| Steam | Supported | RequiresAuthorization | Supported | Unsupported | Steam OpenID + user Web API key for `GetOwnedGames`; `AUTO_CLAIM_UNSUPPORTED` |
| Epic Games Store | Supported | Partial | Supported | Unsupported | Official `freeGamesPromotions` JSON catalog + manual JSON import |
| GOG | Supported | Partial | Supported | Unsupported | Official `catalog.gog.com` v1 query + manual JSON import |
| Amazon Prime Gaming | RequiresAuthorization | Unsupported | Unsupported | Unsupported | No unauthenticated public JSON catalog; configure authorized feed or GamerPower |
| itch.io | Partial | Unsupported | Unsupported | Unsupported | Requires configured authorized endpoint or GamerPower itch scope |
| IndieGala | Partial | Unsupported | Unsupported | Unsupported | Requires configured authorized endpoint or GamerPower PC scope |
| Humble, Fanatical, Xbox, MS Store, Ubisoft, EA, Battle.net | Unsupported | Unsupported | Unsupported | Unsupported | Documented future extension targets only |

## Quick start and build from source

Prerequisites: Rust stable toolchain (`rustup`), Node.js 24+, `pnpm` 12+, and Tauri v2 platform prerequisites (WebView2 on Windows, `webkit2gtk-4.1` and `libsecret-1-dev` on Linux).

```bash
git clone https://github.com/mertgoevse-wq/SteamFreeVault.git
cd SteamFreeVault

# Build and run the Aurora CLI (steamfreevault alias also preserved)
cargo build --release -p steamfreevault --bin aurora
./target/release/aurora doctor --json

# Run the desktop frontend in browser harness mode
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop dev

# Build the native Tauri v2 desktop application
pnpm --dir apps/desktop tauri build
```

## CLI reference

Both `aurora` and `steamfreevault` binaries execute the same Rust core and Claim Sentinel rules:

```bash
aurora doctor --json
aurora discover --json
aurora offers --json
aurora duplicates --json
aurora dlc --json
aurora bundles --json
aurora hardware --json
aurora backlog --json
aurora health --json
aurora claim --dry-run --json
aurora backup
```

## Privacy and security architecture

- Zero plaintext credentials on disk: secrets live only in Windows Credential Manager, macOS Keychain, or Linux Secret Service (`crates/sfv-auth`).
- Outbound HTTP hardening: `GuardedResolver` SSRF protection, `https_only(true)`, `no_proxy()`, redirect target validation, and a 4 MiB bounded response cap (`crates/sfv-providers/src/http.rs`).
- Strict URL allowlist: `sfv_core::url_guard` blocks `steam://install/`, `steam://run/`, `javascript:`, non-HTTPS, and untrusted hosts.
- Local SQLite WAL database with versioned migrations, foreign keys, integrity checks, and backups that exclude credentials. Zero telemetry and no mandatory cloud account.

## Project architecture

```text
SteamFreeVault/
├── crates/
│   ├── sfv-core        # Pricing, OfferEvidence, GameDNA, URL guard, intelligence engines, media cache
│   ├── sfv-storage     # SQLite WAL, 4 versioned migrations, accounts, intelligence CRUD, backups
│   ├── sfv-providers   # 9-provider registry, SSRF HTTP client, StoreCapabilityRegistry, Store Doctor
│   ├── sfv-auth        # Steam OpenID loopback and OS native keyring vault
│   ├── sfv-claims      # Claim Sentinel (13 checks), Claim Evidence History, assisted queue
│   └── sfv-scheduler   # Background scan scheduler, quiet hours, notification deduplication
├── apps/
│   ├── desktop         # Tauri v2 + React 19 + TypeScript UI (22 views) + Playwright E2E
│   ├── cli             # Shared headless aurora and steamfreevault CLI
│   └── website         # Interactive 3D Digital Vault product website (GitHub Pages)
├── brag-output/        # Remotion 9-scene product video composition and subtitles
└── docs/               # Architecture, Data Model, Privacy, Store Capabilities, Audits, Roadmap
```

## Testing and verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
pnpm --dir apps/desktop lint && pnpm --dir apps/desktop typecheck && pnpm --dir apps/desktop test
pnpm --dir apps/desktop test:e2e
pnpm --dir apps/website typecheck && pnpm --dir apps/website test && pnpm --dir apps/website build
node tools/palette-check.mjs && node tools/asset-check.mjs && node tools/readme-check.mjs
```

## Documentation and community

- [Development Guide](docs/DEVELOPMENT.md)
- [Adapter Development Guide](docs/ADAPTER_DEVELOPMENT.md)
- [Data Model](docs/DATA_MODEL.md)
- [Privacy Guide](docs/PRIVACY_GUIDE.md)
- [Security Policy](SECURITY.md)
- [Store Capabilities](docs/STORE_CAPABILITIES.md)
- [Troubleshooting](docs/TROUBLESHOOTING.md) and [FAQ](docs/FAQ.md)
- [Contributing](CONTRIBUTING.md), [Code of Conduct](CODE_OF_CONDUCT.md), and [Support](SUPPORT.md)

## License

Licensed under the [MIT License](LICENSE).
