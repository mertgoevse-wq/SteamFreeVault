# Release guide

This guide documents version synchronization, bundle identifier continuity, cross-platform builds, checksums, SBOM generation, and signing requirements for Project Aurora (`SteamFreeVault`) releases.

## Version synchronization

Before tagging a release (`vX.Y.Z` or `vX.Y.Z-beta.N`), synchronize the version string across every manifest and update the lockfiles:

1. `Cargo.toml` (`[workspace.package] version`)
2. `apps/desktop/package.json` (`version`)
3. `apps/desktop/src-tauri/Cargo.toml` (`[package] version`)
4. `apps/desktop/src-tauri/tauri.conf.json` (`version`)
5. `crates/sfv-providers/src/http.rs` (`USER_AGENT` version string)
6. `CHANGELOG.md` (add the dated release heading and notes)

Refresh lockfiles after bumping versions so `--locked` CI builds pass:

```bash
cargo check --workspace
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
pnpm --dir apps/desktop install --frozen-lockfile
```

## Preserving `com.steamfreevault.app` continuity

Do not change these compatibility identifiers between releases:

- Tauri bundle identifier in `apps/desktop/src-tauri/tauri.conf.json`: `"identifier": "com.steamfreevault.app"`
- Main desktop binary name: `"mainBinaryName": "steamfreevault-desktop"`
- CLI binary name in `apps/cli/Cargo.toml`: `steamfreevault`
- Linux AppStream metadata ID: `packaging/linux/com.steamfreevault.app.metainfo.xml`
- Data directory namespace in `crates/sfv-core/src/paths.rs`: `ProjectDirs::from("com", "SteamFreeVault", "SteamFreeVault")`
- Keyring service name in `crates/sfv-auth/src/vault.rs`: `"SteamFreeVault"`

Changing any of these values breaks in-place upgrades, hides existing SQLite vaults, and orphans saved OS keyring entries.

## Cross-platform build matrix

`.github/workflows/release.yml` triggers on tags matching `v*` (or manual `workflow_dispatch` with an optional `release_tag` input) and builds these targets:

| Job | Runner | Artifacts |
|---|---|---|
| `build-windows` | `windows-latest` (x64) | `steamfreevault` CLI release binary, Tauri NSIS and MSI installers, portable archive assembled by `scripts/package_windows.ps1` |
| `build-linux-x64` | `ubuntu-22.04` (x86_64) | `steamfreevault` CLI release binary, Tauri `.deb`, `.rpm`, and `.AppImage` bundles assembled by `scripts/package_linux.sh` |
| `build-linux-arm64` | `ubuntu-24.04-arm` (optional, `continue-on-error: true`) | `steamfreevault` CLI ARM64 binary and optional `.deb` bundle |
| `sbom` | `ubuntu-22.04` | CycloneDX JSON SBOM (`SteamFreeVault-SBOM.cdx.json`) via `anchore/sbom-action` |
| `publish-release` | `ubuntu-22.04` | Combines all artifacts, generates `SHA256SUMS.txt`, and publishes the GitHub Release |

### macOS builds

macOS is not yet included in `.github/workflows/release.yml` because Apple Developer ID signing and notarization certificates are not configured in repository secrets. Contributors on macOS can build locally with `pnpm --dir apps/desktop tauri build` after installing Xcode Command Line Tools.

## Checksums (`SHA256SUMS.txt`) and SBOM

`publish-release` generates `SHA256SUMS.txt` over every file in `release-assets/` and attaches both `SHA256SUMS.txt` and `SteamFreeVault-SBOM.cdx.json` to the GitHub Release.

Users can verify downloaded release artifacts before installing:

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

```powershell
# Windows PowerShell
Get-FileHash .\SteamFreeVault-*.exe -Algorithm SHA256
```

Compare the resulting hash against the matching line in `SHA256SUMS.txt`.

## Signing and notarization requirements

### Tauri updater signatures (Ed25519 / minisign)

`apps/desktop/src-tauri/tauri.conf.json` configures the Tauri updater plugin with a public key (`plugins.updater.pubkey`) and GitHub Releases endpoint (`releases/latest/download/latest.json`).

- Set repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` so `pnpm --dir apps/desktop tauri build` emits signed updater artifacts.
- When `TAURI_SIGNING_PRIVATE_KEY` is unset, `.github/workflows/release.yml` overrides `bundle.createUpdaterArtifacts` to `false` and builds unsigned installers cleanly without failing the workflow.

### Platform code signing and notarization

- Windows Authenticode: unsigned `.exe` and `.msi` installers trigger Windows SmartScreen warnings. To ship signed Windows installers, provision an EV or trusted code-signing certificate (or Azure Trusted Signing) in CI secrets and configure Tauri's Windows signing hook.
- macOS Developer ID and notarization: Gatekeeper blocks unsigned macOS `.dmg` and `.app` bundles downloaded from the internet. Before adding a `build-macos` job to `release.yml`, configure `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific password), and `APPLE_TEAM_ID` for Developer ID Application signing and `notarytool` submission.

## Pre-release checklist

1. Confirm `.github/workflows/ci.yml` is green on `main` (Rust workspace, Tauri host, desktop frontend, `asset-check.mjs`, `palette-check.mjs`, `cargo audit`, `cargo deny`, `gitleaks`).
2. Verify all version fields and `CHANGELOG.md` are updated and committed.
3. Push an annotated tag (`git tag -a v2.0.0-beta.1 -m "Release v2.0.0-beta.1" && git push origin v2.0.0-beta.1`).
4. Wait for `.github/workflows/release.yml` to finish, then verify `SHA256SUMS.txt`, `SteamFreeVault-SBOM.cdx.json`, and installer downloads on the published GitHub Release page.
