# Project Aurora roadmap

Status legend: `VERIFIED`, `BLOCKED`, `UNSUPPORTED`.

## Phase A: Foundation (`VERIFIED`)

- Reality audit, truthful tracking, and synchronized pre-release version `2.0.0-beta.1` preserving `com.steamfreevault.app`.
- Typed `PriceStatus`, integer minor units, `OfferKind`, `OfferEvidence`, and SSRF/redirect/4 MiB hardened store HTTP clients.
- Shared 9-provider `ProviderRegistry::build_shared`, 11-capability `StoreCapabilityRegistry`, `StoreDoctorReport`, `GameDna`, and migration `20261218000001_aurora_platform.sql`.

## Phase B: Core product (`VERIFIED`)

- Claim Sentinel 13-check gate and `claim_evidence_history` (AutoClaim remains `UNSUPPORTED`).
- Vault Passport multi-account profiles, Duplicate Intelligence (7 warning states), DLC Guardian 2.0 + Edition Comparison, Bundle Intelligence, Opportunity Radar (10 lenses), and Notification Center.

## Phase C: Intelligence and CLI (`VERIFIED`)

- Deal Agent (`GameFit`), Hardware Lab (host detector + Dell Latitude 5530 preset), Backlog Studio and PlayNext, Collection Atlas, Vault Doctor (11 checks + undo), Time Machine, Value Tracker, Game Journal + Year in Gaming, local Concierge with prompt-injection guard, 1 GiB LRU media cache, shared `aurora` CLI alias, and 12 Aurora Tauri IPC commands.

## Phase D: Desktop experience (`VERIFIED`)

- 22-view Aurora navigation, Command Palette, personalizable Home dashboard, 7-mode virtualized Universal Game Wall 2.0 (tested up to 50,000 synthetic entries), Game Cinema Theater Mode, 10-step Onboarding, Ambient and Eco/Balanced/Immersive modes, Aurora Studio themes (96 WCAG AA checks), and EN/DE localization.

## Phase E: Brand, website, video, and docs (`VERIFIED`)

- Six Nano Banana 3 brand master images compiled via `scripts/build_assets.py` (80 manifest entries).
- Playwright Screenshot Factory (42 captures across 14 views x 3 resolutions).
- Interactive 3D Digital Vault website (`apps/website/`) and GitHub Pages workflow.
- BRAG 9-scene product video (45 s local MP4, poster, VTT captions), 11-language README Suite 3.0, and 16 open-source community/technical docs.

## Phase F: Release engineering (`VERIFIED` locally; remote publication `BLOCKED`)

- Real host benchmarks (`docs/PERFORMANCE_REPORT.md`), `cargo deny check`, security/unslop/visual audits, and 3-OS CI matrix.
- Remaining external blockers: Windows Authenticode certificate, Apple Developer ID notarization, `TAURI_SIGNING_PRIVATE_KEY`, and explicit user confirmation to push commits, cut tag `v2.0.0-beta.1`, upload release installers/video, and enable GitHub Pages (`docs/BLOCKERS.md`).
