# Installationsanleitung (Deutsch)

SteamFreeVault bietet native Desktop-Pakete, ein portables Windows-Archiv sowie das Headless-CLI `steamfreevault` für Windows x64, Linux x86_64 und optionale Linux-ARM64-Systeme. Alle Release-Dateien stehen auf der Seite [GitHub Releases](https://github.com/mertgoevse-wq/SteamFreeVault/releases) bereit.

## SHA-256-Prüfsumme verifizieren

Prüfe vor dem Start einer heruntergeladenen Datei die SHA-256-Prüfsumme gegen die Datei `SHA256SUMS.txt` des jeweiligen Releases.

Unter Windows (PowerShell):

```powershell
Get-FileHash .\SteamFreeVault-1.0.0-Windows-x64-Setup.exe -Algorithm SHA256
```

Vergleiche den ausgegebenen Hash mit der passenden Zeile in `SHA256SUMS.txt`.

Unter Linux:

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```

Der geprüfte Eintrag muss mit `OK` enden.

## Installation unter Windows

Die Windows-Desktop-App (`steamfreevault-desktop.exe`) nutzt die Microsoft Edge WebView2 Evergreen Runtime für die Oberfläche. Windows 11 enthält WebView2 ab Werk; fehlt die Laufzeitumgebung auf älteren Windows-10-Systemen, installiere sie von [Microsoft Edge WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). Das CLI (`steamfreevault.exe`) benötigt kein WebView2.

### Windows-Installer (`Setup.exe`)

Nutze `SteamFreeVault-<version>-Windows-x64-Setup.exe` für die normale Benutzerinstallation:

1. Lade die Datei `SteamFreeVault-<version>-Windows-x64-Setup.exe` herunter und vergleiche ihre SHA-256-Prüfsumme mit `SHA256SUMS.txt`.
2. Starte den NSIS-Installationsassistenten per Doppelklick auf die ausführbare Datei.
3. Da Community-Builds kein kostenpflichtiges Authenticode-EV-Zertifikat besitzen, zeigt Windows SmartScreen beim ersten Start möglicherweise "Der Computer wurde durch Windows geschützt". Wähle nach der Prüfsummen-Kontrolle **Weitere Informationen** und danach **Trotzdem ausführen**.
4. Folge den Schritten des Assistenten bis zum Abschluss und starte SteamFreeVault anschließend über das Startmenü.

### Windows MSI-Paket (`.msi`)

Für MSI-Installationen oder skriptgesteuerte Verteilung steht `SteamFreeVault-<version>-Windows-x64.msi` bereit:

```powershell
msiexec /i .\SteamFreeVault-1.0.0-Windows-x64.msi
```

Die Deinstallation erfolgt über **Installierte Apps** in den Windows-Einstellungen oder mit `msiexec /x`.

### Windows Portable ZIP

Das Archiv `SteamFreeVault-Windows-x64-Portable.zip` speichert alle Daten im selben Verzeichnis ohne Registry-Einträge:

1. Entpacke das Archiv `SteamFreeVault-Windows-x64-Portable.zip` in ein beschreibbares Verzeichnis wie `C:\Tools\SteamFreeVault\`, sodass alle Programmdateien direkt dort liegen.
2. Belasse die Datei `portable.marker` neben den Programmen `steamfreevault-desktop.exe` und `steamfreevault.exe`, weil SteamFreeVault dadurch Datenbank, Logs, Konfiguration und Backups in `./data` ablegt.
3. Starte `steamfreevault-desktop.exe` und wähle bei einer SmartScreen-Meldung nach der Prüfsummen-Kontrolle **Weitere Informationen** sowie **Trotzdem ausführen**.
4. Weitere Hinweise zur Nutzung von `SFV_STEAM_API_KEY` und `SFV_ITAD_API_KEY` beim Rechnerwechsel finden sich in der Datei `README-PORTABLE.txt`.

### Windows-CLI und Aufgabenplanung

Entpacke `SteamFreeVault-CLI-Windows-x64.zip` (oder nutze `steamfreevault.exe` aus dem Portable-ZIP) für Abfragen und automatische Scans in PowerShell oder Windows Terminal:

```powershell
.\steamfreevault.exe version --json
.\steamfreevault.exe doctor --json
.\steamfreevault.exe scan --notify
```

Registriere eine unprivilegierte Aufgabenplanung pro Benutzer, die alle 2 Stunden `steamfreevault.exe scan --notify` ausführt:

```powershell
powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Register
```

Status prüfen oder Aufgabe wieder entfernen:

```powershell
powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Status
powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Unregister
```

## Installation unter Linux

Die Linux-Desktop-Pakete benötigen GTK und WebKitGTK 4.1 (`libwebkit2gtk-4.1-0` bzw. `webkit2gtk4.1`) sowie einen D-Bus-Secret-Service (`gnome-keyring` oder `kwallet`) zur sicheren Schlüsselablage.

### AppImage

Nutze `SteamFreeVault-<version>-Linux-x86_64.AppImage` auf x86_64-Distributionen ohne Root-Rechte:

```bash
chmod +x ./SteamFreeVault-1.0.0-Linux-x86_64.AppImage
./SteamFreeVault-1.0.0-Linux-x86_64.AppImage
```

Auf Systemen ohne `libfuse2` lässt sich das Paket direkt mit `--appimage-extract-and-run` ausführen.

### Debian und Ubuntu (`.deb`)

Installiere das `.deb`-Paket (`amd64` oder optional `arm64`) über `apt`:

```bash
sudo apt update
sudo apt install ./SteamFreeVault-1.0.0-Linux-amd64.deb
```

Starte die Anwendung anschließend über das Anwendungsmenü (`steamfreevault.desktop`) oder im Terminal über `steamfreevault-desktop`.

### Fedora und openSUSE (`.rpm`)

Installiere das `.rpm`-Paket auf RPM-basierten Systemen:

```bash
sudo dnf install ./SteamFreeVault-1.0.0-Linux-x86_64.rpm
```

Unter openSUSE erfolgt die Installation über `sudo zypper install ./SteamFreeVault-1.0.0-Linux-x86_64.rpm`.

### Linux-CLI und `systemd`-User-Timer

Nutze `SteamFreeVault-CLI-Linux-x86_64.tar.gz` (oder `arm64`) für Headless-Server, Raspberry Pi oder Desktop-Umgebungen:

```bash
tar -xzf SteamFreeVault-CLI-Linux-x86_64.tar.gz
sudo install -m 0755 steamfreevault /usr/bin/steamfreevault
steamfreevault doctor --json
```

Richte den unprivilegierten `systemd`-User-Timer aus `packaging/systemd/` (oder `systemd/` im Archiv) ein, damit `steamfreevault scan --notify` 5 Minuten nach Systemstart und danach alle 2 Stunden läuft:

```bash
mkdir -p ~/.config/systemd/user
cp systemd/steamfreevault.service ~/.config/systemd/user/
cp systemd/steamfreevault.timer ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now steamfreevault.timer
systemctl --user list-timers steamfreevault.timer
```

Auf Servern ohne aktive grafische Sitzung aktiviere Linger einmalig und übergib optionale Keys (`SFV_STEAM_API_KEY`, `SFV_ITAD_API_KEY`) über ein `systemd --user`-Drop-in (`systemctl --user edit steamfreevault.service`), ohne Klartext-Dateien abzulegen:

```bash
loginctl enable-linger "$USER"
```

## Aus dem Quellcode bauen

Voraussetzungen: Rust 1.80+, Node.js 22+, `pnpm`, MSVC BuildTools 2022 unter Windows oder `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libsecret-1-dev rpm` unter Debian/Ubuntu.

```bash
# Nur Headless-CLI
cargo build --release --bin steamfreevault

# Desktop-Anwendung und Plattform-Installer
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop tauri build
```

Die Hilfsskripte `scripts/package_windows.ps1` (Windows) und `scripts/package_linux.sh` (Linux) erzeugen anschließend die fertigen Installationspakete, portablen Archive und CLI-Bundles im Verzeichnis `dist/`.
