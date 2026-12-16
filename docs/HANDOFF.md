# Übergabe an freebuff

Stand: 2026-12-16. Die Arbeit wurde beendet, weil das Modellkontingent aufgebraucht war. Dieses Dokument beschreibt den realen Zustand. Es gibt noch keine Installer, keine Linux-Pakete, kein GitHub-Release und keine gemessenen Benchmark-Werte.

Repository: https://github.com/mertgoevse-wq/SteamFreeVault (öffentlich, Branch `main`, MIT-Lizenz)

## Was fertig und geprüft ist

- Rust-Workspace mit den Crates `sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler` und der CLI `apps/cli` (Binary `steamfreevault`).
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` und `cargo test --workspace` liefen sauber durch: 49 von 49 Tests bestanden, darunter 15 Claim-Sicherheitstests.
- Desktop-Frontend unter `apps/desktop` (React 19, TypeScript strict): 16 Vitest-Tests und 8 Playwright-Tests bestanden. Lint, Typecheck und Build waren grün. Das UI hat 11 Ansichten, einen 12-Schritte-Assistenten und EN/DE-Texte.
- CI-Workflows (`.github/workflows/ci.yml`, `release.yml`), Packaging-Skripte, systemd-Units, `SECURITY.md`, `PRIVACY.md`, `docs/THREAT_MODEL.md` und die Installationsanleitungen. Die Skripte wurden nur syntaktisch geprüft, nicht ausgeführt.
- README auf Englisch und sieben Übersetzungen unter `docs/i18n/`. Vier Screenshots liegen in `assets/screenshots/`.
- Gepushte Commits: `fee3565` (Milestone 0 und 1) und `60eae6f` (Wave 1).

## Was unfertig ist

### 1. `apps/desktop/src-tauri` ist noch nicht clippy-sauber

Der Code ist geschrieben, wurde aber nie erfolgreich gebaut oder getestet. `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` meldet 37 Fehler:

- `needless_pass_by_value` bei `State` und `AppHandle`. Tauri-Commands brauchen diese Parameter als Wert. Lösung: im Modul `commands.rs` `#![allow(clippy::needless_pass_by_value)]` setzen.
- `unused_self` bei `AppState::apply_autostart`. Lösung: zur assoziierten Funktion umbauen.
- `format_collect` in `updater.rs` (zwei Stellen). Lösung: mit `write!` oder `fold` bauen.
- `map_unwrap_or` in `lib.rs`. Lösung: `map_or(true, ...)`.

Danach `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml` ausführen. Das ist noch nie gelaufen. Das Crate liegt bewusst nicht im Workspace (`exclude` in der Root-`Cargo.toml`) und hat ein eigenes `target/`.

Ob `sfv_auth::openid::await_loopback_callback` mit der Signatur aus `commands.rs` zusammenpasst, ist ungeprüft. Der Worker hat eine Variante `await_loopback_callback_with_endpoint` ergänzt. Beim ersten Build kann es hier Fehler geben.

### 2. Vier UI-Befunde aus dem Render-Audit

`audit-render.mjs` meldete 0 P0 und 8 P1. Ohne `--chrome` bricht das Tool unter Windows ab. Aufruf: `--chrome="C:\Program Files\Google\Chrome\Application\chrome.exe"`.

- Der Menü-Button (`.mobile-menu-button`) erscheint auch auf dem Desktop. Ursache ist die Import-Reihenfolge von `components.css` und `layout.css` in `src/main.tsx`.
- Die geschlossene mobile Sidebar braucht zusätzlich `visibility: hidden`.
- In "Provider health" sind die Karten 30 px unterschiedlich hoch, und "Not configured" steht doppelt.
- Die KPI-Reihe bricht bei 1440 px als 5+1 um, der Sidebar-Slogan wird abgeschnitten.

Nach den Fixes `pnpm --dir apps/desktop test:e2e` wiederholen und die vier Screenshots in `assets/screenshots/` neu aufnehmen.

### 3. Build, Messung, Release

Noch nicht ausgeführt:

- `pnpm --dir apps/desktop tauri build` und danach `scripts/package_windows.ps1`. Erwartet werden Setup.exe, MSI, Portable-ZIP und CLI-ZIP.
- Smoke-Tests der Release-CLI: `steamfreevault.exe doctor --json`, `scan --json`, `claim --dry-run --json`.
- `scripts/benchmark.ps1`. Die Werte für CPU, RAM und Startzeit gehören in `docs/BUILD_REPORT.md` und `docs/TEST_REPORT.md`. Ohne Messung darf keines der Ziele (unter 1 % CPU, unter 150 MB RAM Desktop, unter 50 MB RAM Headless) als erreicht gelten.
- Lokal fehlen `cargo-audit`, `cargo-deny`, `gitleaks` und `syft`. Die CI installiert sie selbst.
- CI-Lauf prüfen, dann Tag `v1.0.0` setzen. `release.yml` baut Windows, Linux x86_64 und optional ARM64. Wenn ein Pflicht-Gate fehlschlägt, nur als Pre-Release veröffentlichen.
- Linux wurde nie getestet. Lokal gibt es nur WSL2 Ubuntu 26.04 ohne Rust. AppImage, DEB und RPM entstehen erst in der CI, und die Installation darf erst dann als geprüft gelten, wenn sie wirklich ausgeführt wurde.
- Danach die Artefakte nach `dist/` und `%USERPROFILE%\Downloads\SteamFreeVault\` kopieren und `SHA256SUMS.txt` erzeugen.

### 4. Dokumentation

Fehlt oder ist nur als Gerüst vorhanden:

- `docs/UNSLOP_AUDIT.md`: Nur Gate 1 ist eingetragen. Gates 2 bis 8 fehlen, auch wenn die Scanner schon einmal liefen (`detect.mjs`: 0 Befunde, `detect-ui.mjs`: 13 von 100).
- `docs/TEST_REPORT.md`, `docs/BUILD_REPORT.md`, `RELEASE_NOTES.md`.
- `PROJECT_STATUS.md`, `ROADMAP.md`, `OPEN_TASKS.md` und `CHANGELOG.md` auf den echten Stand bringen.

## Schlüssel und Secrets

- Der Updater-Schlüssel liegt unter `C:\Users\Win11 Pro\.steamfreevault\tauri-updater.key` (ohne Passwort). Er gehört nie ins Repository.
- Der öffentliche Schlüssel steht in `apps/desktop/src-tauri/tauri.conf.json`.
- Das GitHub-Secret `TAURI_SIGNING_PRIVATE_KEY` ist gesetzt.
- Es gibt kein Authenticode-Zertifikat. Die Windows-Builds sind unsigniert, SmartScreen warnt davor. Das ist in der Installationsanleitung vermerkt.

## Bekannter Blocker

Auto-Claim ist nicht verfügbar (`AUTO_CLAIM_UNSUPPORTED`). Valve bietet keine autorisierte API, um kostenlose Lizenzen automatisch hinzuzufügen. Umgesetzt sind Monitoring und der geführte Assisted Claim mit Warteschlange. Die Begründung steht in `docs/RESEARCH.md` und `docs/DECISIONS.md` (ADR-003). Die Oberfläche zeigt Auto-Claim ehrlich als nicht verfügbar an.

## Regeln im Projekt

- Tests zuerst, dann Code. Vor jedem Commit laufen `cargo fmt`, `cargo clippy -D warnings`, `cargo test` und die Frontend-Prüfungen.
- Anti-Slop-Regeln stehen in `AGENTS.md`, `CLAUDE.md` und `.claude/skills/`. Dazu gehören keine Em-Dashes als Satzzeichen, keine `any`, kein `unwrap()` im Produktivcode, keine Mock-Daten im Produktivbetrieb.
- Mock- und Dry-Run-Claims sind mit `is_simulated = true` markiert und dürfen nie als echter Erwerb erscheinen.
