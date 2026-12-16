# Universal Multi-Store Gaming Vault & Claim Engine — Architektur & Plan

Datum: 2026-12-16
Status: In Umsetzung (Phase 2)

## 1. Zielsetzung
SteamFreeVault wird von einer reinen Steam-Utility zu einer universellen Gaming-Vault erweitert, die neben Steam auch **Epic Games Store**, **GOG**, **Amazon Gaming**, **itch.io** und **IndieGala** unterstützt.

## 2. Kernkomponenten & Invarizen
- **Shared Business Logic**: Alle Store-Provider, Klassifizierungs- und Claim-Regeln verbleiben in den Rust-Crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-auth`, `sfv-claims`, `sfv-scheduler`).
- **Sicherheit & URLs**: Alle Store-URLs werden strikt über `sfv_core::url_guard::validate_external_url` geprüft.
- **Auto-Claim-Schutz**: `ClaimMode::AutoClaim` bleibt für Stores ohne offizielle API strikt deaktiviert (`AUTO_CLAIM_UNSUPPORTED`).
- **Credential Storage**: Plattform-Tokens und Session-Cookies werden ausschließlich im OS Keyring / Credential Vault gespeichert.

## 3. Store-Adapter Mapping
- `steam`: Steam Store & Web API (Assisted Claim via Browser Protocol)
- `epic`: Epic Games Store Free Weekly Games (GraphQL / Public API)
- `gog`: GOG Catalog & Giveaway Feed
- `amazon`: Amazon Gaming (Prime Gaming) Giveaway & Claim Guidance
- `itchio`: itch.io Free & Pay-What-You-Want Catalog
- `indiegala`: IndieGala Freebies Feed
