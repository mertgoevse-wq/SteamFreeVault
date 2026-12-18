# Local development setup

This guide covers building, running, and testing Project Aurora (`SteamFreeVault`) from source on Windows, Linux, and macOS.

## Prerequisites

Install these core toolchains across all platforms:

- Rust stable 1.89 or newer (`rust-version = "1.89"` in `Cargo.toml`) with `rustfmt` and `clippy` components
- Node.js 24 LTS (matches `.github/workflows/ci.yml`)
- pnpm 12 (`corepack enable` or standalone install)
- Python 3.11 or newer (used for `scripts/build_assets.py` and XML validation)

### Windows

1. Install Visual Studio Build Tools with the "Desktop development with C++" workload (MSVC linker and Windows SDK).
2. Ensure Microsoft Edge WebView2 Runtime is installed (included by default on Windows 11; downloadable from Microsoft on Windows 10).
3. Install Rust via `rustup-init.exe`, Node.js 24, pnpm 12, and Python 3.
4. For Windows packaging script validation, PowerShell 7 (`pwsh`) is recommended.

### Linux (Ubuntu / Debian)

Install the Tauri v2, WebKitGTK, and Secret Service development libraries (matching `.github/workflows/ci.yml`):

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential \
  libwebkit2gtk-4.1-dev \
  libappindicator3-dev \
  librsvg2-dev \
  patchelf \
  libsecret-1-dev \
  pkg-config \
  rpm
```

For keyring persistence on Linux desktop sessions, a Secret Service provider (`gnome-keyring` or `kwallet` with Secret Service enabled) must be running. Headless environments automatically fall back to `HeadlessEnvVault` without writing plaintext secrets to disk.

### macOS

1. Install Xcode Command Line Tools:

```bash
xcode-select --install
```

2. Install Rust (`rustup`), Node.js 24, pnpm 12, and Python 3 (for example via Homebrew).
3. macOS uses the native Apple Keychain backend (`apple-native` feature on the `keyring` crate in `Cargo.toml`). Note that GitHub Actions release builds currently target Windows x64 and Linux x86_64/ARM64; macOS builds are compiled locally from source until Apple Developer signing and notarization certificates are configured.

## Repository layout

| Path | Responsibility |
|---|---|
| `crates/sfv-core` | Domain models, `PriceStatus`, `GameDna`, `url_guard`, `AppPaths`, log redaction |
| `crates/sfv-storage` | Bundled SQLite WAL store, migrations, backup/restore, accounts, offers |
| `crates/sfv-providers` | 9-provider registry, `StoreAdapter`, `OfferProvider`, SSRF-hardened HTTP client |
| `crates/sfv-auth` | Steam OpenID 2.0 loopback flow, `OsKeyringVault`, `HeadlessEnvVault` |
| `crates/sfv-claims` | Assisted claim eligibility checks and `DryRunClaimProvider` |
| `crates/sfv-scheduler` | Scan lock coordination and background interval scheduling |
| `apps/cli` | `steamfreevault` headless CLI binary |
| `apps/desktop` | React 19 + Vite 6 + TypeScript frontend and Tauri v2 host (`apps/desktop/src-tauri`) |
| `tools/` | `asset-check.mjs` and `palette-check.mjs` verification scripts |

## Installing frontend and Playwright dependencies

Install desktop frontend packages from the repository root:

```bash
pnpm --dir apps/desktop install --frozen-lockfile
```

To run end-to-end browser tests with Playwright (`apps/desktop/package.json` defines `test:e2e`):

```bash
pnpm --dir apps/desktop exec playwright install chromium
pnpm --dir apps/desktop test:e2e
```

## Running the CLI and desktop app locally

Run the CLI directly via Cargo:

```bash
cargo run --bin steamfreevault -- doctor --json
cargo run --bin steamfreevault -- providers list
cargo run --bin steamfreevault -- scan --json
```

Run the Tauri desktop app in development mode (launches Vite on `http://localhost:1420` and compiles `apps/desktop/src-tauri`):

```bash
pnpm --dir apps/desktop tauri dev
```

To isolate development data from your personal vault, set `SFV_DATA_DIR` to a temporary directory before running the CLI or desktop app:

```bash
# Linux / macOS
SFV_DATA_DIR=/tmp/aurora-dev cargo run --bin steamfreevault -- doctor --json

# Windows PowerShell
$env:SFV_DATA_DIR = "$env:TEMP\aurora-dev"
cargo run --bin steamfreevault -- doctor --json
```

## Running the full verification suite

```bash
# Rust workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace

# Tauri desktop host (excluded from root workspace in Cargo.toml)
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml

# Frontend and asset/contrast gates
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop build
node tools/asset-check.mjs
node tools/palette-check.mjs
```

## Python asset tooling

`scripts/build_assets.py` checks or regenerates brand icons and social cards. On a fresh clone without the external source artwork directory (`SFV_ASSET_SOURCE_DIR`), `--help`, `--report`, and `--social-card` run cleanly:

```bash
python -I scripts/build_assets.py --help
```
