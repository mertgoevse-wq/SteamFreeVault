# Open tasks

Status legend: `[x]` verified locally, `[!]` externally blocked, `[ ]` pending user release action.

## Completed local milestones (Phases A through F)

- [x] Phase A: Tauri 9-provider compilation fix, `PriceStatus` and `OfferEvidence`, SSRF HTTP hardening, 11-capability matrix, `GameDna`, SQLite migration `20261218000001_aurora_platform.sql`, keyring `apple-native`, version alignment `2.0.0-beta.1`, idempotent README updater.
- [x] Phase B and C: Claim Sentinel 13-check gate, Duplicate Intelligence, DLC Guardian 2.0, Bundle Intelligence, Deal Agent (`GameFit`), Hardware Lab (Dell Latitude 5530 preset), Backlog Studio & PlayNext, Vault Doctor (11 checks + undo), Time Machine, Value Tracker, Concierge (with prompt-injection guard), 1 GiB LRU media cache, `aurora_intelligence.rs` storage CRUD, `aurora` CLI alias, and 12 Aurora Tauri IPC commands.
- [x] Phase D: 22-view Aurora desktop UI, 7-mode virtualized Game Wall 2.0 (< 120 DOM nodes at 50k entries), Game Cinema Theater Mode, 10-step Onboarding, Ambient/Eco modes, Aurora Studio themes (96 WCAG AA checks), EN/DE i18n, and 56/56 Playwright E2E + Screenshot Factory captures.
- [x] Phase E: 6 visually verified Nano Banana 3 brand masters, `apps/website/` 3D Digital Vault showcase + GitHub Pages workflow, BRAG 9-scene product video (45 s MP4 + poster + VTT), 11-language README Suite 3.0 + `tools/readme-check.mjs`, and 16 community/technical docs.
- [x] Phase F (local): Native Windows release `aurora.exe` benchmark on `i5-1245U`, `cargo deny check` exit 0, security/unslop/visual audits, and 3-OS CI workflow update.

## Remaining external / publication tasks

- [!] Provision Windows Authenticode signing certificate, Apple Developer ID notarization secrets, and `TAURI_SIGNING_PRIVATE_KEY` (`docs/BLOCKERS.md`).
- [ ] Push local `main` commits to GitHub, verify `.github/workflows/ci.yml` and `.github/workflows/pages.yml` on GitHub Actions, and cut pre-release tag `v2.0.0-beta.1` with installer bundles, `SHA256SUMS.txt`, and `brag-video.mp4` attached once approved by the repository owner.
