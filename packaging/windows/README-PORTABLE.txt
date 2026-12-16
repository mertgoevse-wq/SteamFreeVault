SteamFreeVault Portable (Windows x64)
=======================================

1. Portable storage (`./data` and `portable.marker`)
---------------------------------------------------
This portable package includes an empty `portable.marker` file in the same
directory as `steamfreevault-desktop.exe` and `steamfreevault.exe`.

When `portable.marker` is present beside the executable, SteamFreeVault stores
all local state inside `./data` in the same folder instead of `%LOCALAPPDATA%`:
  - `./data/steamfreevault.db`   Local SQLite database (WAL mode)
  - `./data/config/`             Local configuration files
  - `./data/logs/`               Redacted diagnostic log files
  - `./data/backups/`            Database backup snapshots
  - `./data/scan.lock`           Cross-process advisory scan lock

To override the data location explicitly, set the `SFV_DATA_DIR` environment
variable before launching the desktop app or CLI.

2. Microsoft Edge WebView2 requirement
-------------------------------------
`steamfreevault-desktop.exe` uses the Microsoft Edge WebView2 Evergreen Runtime
to render the native desktop interface.

Windows 11 includes WebView2 out of the box, and most updated Windows 10
systems already have it installed. If the desktop window fails to start because
WebView2 is missing, install the official Evergreen Bootstrapper or Standalone
Installer from:
  https://developer.microsoft.com/en-us/microsoft-edge/webview2/

The headless CLI (`steamfreevault.exe`) does not require WebView2.

3. Windows SmartScreen notice for unsigned builds
-------------------------------------------------
Community releases of SteamFreeVault are not signed with a paid Authenticode
EV certificate. Windows SmartScreen may show "Windows protected your PC" on the
first launch. Before opening an unfamiliar executable:
  1. Verify the ZIP checksum against `SHA256SUMS.txt` from the GitHub release:
     Get-FileHash .\SteamFreeVault-Windows-x64-Portable.zip -Algorithm SHA256
  2. In the SmartScreen prompt, click "More info", then click "Run anyway".

4. Optional background scanning without installer
-------------------------------------------------
Run `register-task.ps1` from PowerShell to register an unprivileged per-user
Task Scheduler job that runs `steamfreevault.exe scan --notify` every 2 hours:
  powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Register

To remove the scheduled task later:
  powershell -ExecutionPolicy Bypass -File .\register-task.ps1 -Action Unregister

5. Secrets and moving between computers
---------------------------------------
Optional Steam Web API and IsThereAnyDeal API keys are stored in the Windows
Credential Manager under the `SteamFreeVault` target name, not in plaintext
inside `./data`. If you carry the portable folder to another PC, either re-enter
optional keys in Settings or pass `SFV_STEAM_API_KEY` and `SFV_ITAD_API_KEY`
as process environment variables when running the CLI.
