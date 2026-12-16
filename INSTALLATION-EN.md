# Installation guide (English)

SteamFreeVault ships native desktop packages, a portable Windows bundle, and a headless `steamfreevault` CLI for Windows x64, Linux x86_64, and optional Linux ARM64 targets. Download release artifacts from the [GitHub Releases](https://github.com/mertgoevse-wq/SteamFreeVault/releases) page.

## Verify release checksums

Before running any downloaded installer or archive, verify its SHA-256 hash against `SHA256SUMS.txt` attached to the same release.

On Windows (PowerShell):

```powershell
Get-FileHash .\SteamFreeVault-1.0.0-Windows-x64-Setup.exe -Algorithm SHA256
```

Compare the output hash with the matching line in `SHA256SUMS.txt`.

On Linux:

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```

Confirm the printed status ends with `OK`.

## Windows installation

The Windows desktop build (`steamfreevault-desktop.exe`) renders its interface with the Microsoft Edge WebView2 Evergreen Runtime. Windows 11 includes WebView2 by default; if an older Windows 10 system lacks it, install the runtime from [Microsoft Edge WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). The headless CLI (`steamfreevault.exe`) has no WebView2 dependency.

### Windows Installer (`Setup.exe`)

Use `SteamFreeVault-<version>-Windows-x64-Setup.exe` for standard per-user desktop installation:

1. Download `SteamFreeVault-<version>-Windows-x64-Setup.exe` and verify its SHA-256 checksum.
2. Double-click the installer to launch the NSIS setup wizard.
3. Because community builds do not use a paid Authenticode EV certificate, Windows SmartScreen may display "Windows protected your PC". Click **More info**, then click **Run anyway** after checking `SHA256SUMS.txt`.
4. Follow the prompts to finish installation and launch SteamFreeVault from the Start menu.

### Windows MSI package (`.msi`)

Use `SteamFreeVault-<version>-Windows-x64.msi` for MSI-based or scripted enterprise deployment:

```powershell
msiexec /i .\SteamFreeVault-1.0.0-Windows-x64.msi
```

Uninstall cleanly at any time from Windows **Installed apps** or with `msiexec /x`.

### Windows Portable ZIP

Use `SteamFreeVault-Windows-x64-Portable.zip` when you want zero registry entries or folder-contained storage:

1. Extract `SteamFreeVault-Windows-x64-Portable.zip` into a writable directory such as `C:\Tools\SteamFreeVault\`.
2. Keep `portable.marker` next to `steamfreevault-desktop.exe` and `steamfreevault.exe`. Presence of `portable.marker` directs all SQLite databases, logs, config files, and backups into `./data` inside the extracted folder.
3. Launch `steamfreevault-desktop.exe`. If SmartScreen warns about an unsigned binary, click **More info** and **Run anyway** after checksum verification.
4. Read `README-PORTABLE.txt` in the archive for notes on `SFV_STEAM_API_KEY` and `SFV_ITAD_API_KEY` when moving between machines.

### Windows CLI and background Task Scheduler

Extract `SteamFreeVault-CLI-Windows-x64.zip` (or use `steamfreevault.exe` from the Portable ZIP) to run headless scans and exports from PowerShell or Windows Terminal:

```powershell
.\steamfreevault.exe version --json
.\steamfreevault.exe doctor --json
.\steamfreevault.exe scan --notify
```

Register an unprivileged per-user Task Scheduler job that runs `steamfreevault.exe scan --notify` every 2 hours:

```powershell
powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Register
```

Check status or remove the scheduled task later:

```powershell
powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Status
powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Unregister
```

## Linux installation

Linux desktop packages require GTK and WebKitGTK 4.1 (`libwebkit2gtk-4.1-0` / `webkit2gtk4.1` depending on distribution) plus a D-Bus Secret Service daemon (`gnome-keyring` or `kwallet`) for persistent credential storage.

### AppImage

Use `SteamFreeVault-<version>-Linux-x86_64.AppImage` on any x86_64 distribution without root access:

```bash
chmod +x ./SteamFreeVault-1.0.0-Linux-x86_64.AppImage
./SteamFreeVault-1.0.0-Linux-x86_64.AppImage
```

On distributions without `libfuse2`, extract and run directly with `--appimage-extract-and-run`.

### Debian and Ubuntu (`.deb`)

Install the `.deb` package (`amd64` or optional `arm64`) with `apt`:

```bash
sudo apt update
sudo apt install ./SteamFreeVault-1.0.0-Linux-amd64.deb
```

Launch from your desktop menu (`steamfreevault.desktop`) or run `steamfreevault-desktop` from a terminal.

### Fedora and openSUSE (`.rpm`)

Install the `.rpm` package on RPM-based systems:

```bash
sudo dnf install ./SteamFreeVault-1.0.0-Linux-x86_64.rpm
```

On openSUSE, install with `sudo zypper install ./SteamFreeVault-1.0.0-Linux-x86_64.rpm`.

### Linux CLI and `systemd` user timer

Use `SteamFreeVault-CLI-Linux-x86_64.tar.gz` (or `arm64`) on headless servers, Raspberry Pi hosts, or desktops:

```bash
tar -xzf SteamFreeVault-CLI-Linux-x86_64.tar.gz
sudo install -m 0755 steamfreevault /usr/bin/steamfreevault
steamfreevault doctor --json
```

Install and turn on the unprivileged `systemd` user timer (`packaging/systemd/` or `systemd/` inside the tarball) to run `steamfreevault scan --notify` 5 minutes after startup and every 2 hours thereafter:

```bash
mkdir -p ~/.config/systemd/user
cp systemd/steamfreevault.service ~/.config/systemd/user/
cp systemd/steamfreevault.timer ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now steamfreevault.timer
systemctl --user list-timers steamfreevault.timer
```

On headless servers where scans should continue while you are signed out, enable lingering once and export `SFV_STEAM_API_KEY` or `SFV_ITAD_API_KEY` through a `systemd --user` drop-in (`systemctl --user edit steamfreevault.service`) without writing plaintext credential files inside the repository:

```bash
loginctl enable-linger "$USER"
```

## Build from source

Requirements: Rust 1.80+, Node.js 22+, `pnpm`, MSVC BuildTools 2022 on Windows, or `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libsecret-1-dev rpm` on Debian/Ubuntu.

```bash
# Headless CLI only
cargo build --release --bin steamfreevault

# Desktop app and platform installers
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop tauri build
```

To assemble distributable installers, portable archives, and CLI tarballs under `dist/`, run `scripts/package_windows.ps1` on Windows or `scripts/package_linux.sh` on Linux.
