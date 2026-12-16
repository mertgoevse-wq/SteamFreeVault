# Phase 2 Baseline Audit — SteamFreeVault

Datum: 2026-12-16
Status: Bestanden (Alle Workspace-Tests erfolgreich)

## 1. Ausgangssituation
SteamFreeVault wird von einer Steam-zentrierten Utility zu einer universellen Multi-Store Gaming Vault & Claim Engine (Epic Games, GOG, Amazon Gaming, itch.io, IndieGala u.a.) weiterentwickelt. 
Der lokale Git-Stand befindet sich auf dem Feature-Branch `feature/universal-gaming-vault` basierend auf Commit `a5a09aef003dd2719f14a619b8a477e3c365fa47`.

## 2. Workspace-Integrität & Test-Ergebnisse
- **Rust Workspace**: Alle 6 Crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`) sowie CLI und Tauri Desktop App wurden validiert.
- **Test-Suiten**:
  - `auth_tests`: 5/5 bestanden (In-Memory Secrets, Loopback OAuth, Steam OpenID, Vault-Isolation).
  - `claim_safety_tests`: 15/15 bestanden (Idempotenz, Preisverifikation, DLC-Abhängigkeiten, URL Guard).
  - `provider_tests`: 6/6 bestanden (Steam, ITAD, RSS, GamerPower, Rate Limiting, Registry).
  - `scheduler_tests`: 5/5 bestanden (Backups, Quiet Hours, Notification Dedup, Scan Lock).
  - `storage_tests`: 4/4 bestanden (Migrationen, Backups, Simulationen).
  - `cli_tests`: 5/5 bestanden (Doctor, Scan Lock, CLI Config, Dry-Run).

## 3. Sicherheits- und Architektur-Invarianzen
- **Keine Klartext-Geheimnisse**: Credentials und Tokens werden ausschließlich im OS Credential Vault / DPAPI / Secret Service gespeichert.
- **Auto-Claim-Sicherheit**: `ClaimMode::AutoClaim` bleibt für Plattformen ohne offiziell autorisierte API standardmäßig deaktiviert (`AUTO_CLAIM_UNSUPPORTED`).
- **URL Validation**: Alle externen URLs passieren strikt `sfv_core::url_guard::validate_external_url`.
- **Isolation**: Epic-DLCs und Steam-Lizenzen werden strikt getrennt gehalten, um Plattformverwechslungen auszuschließen.
