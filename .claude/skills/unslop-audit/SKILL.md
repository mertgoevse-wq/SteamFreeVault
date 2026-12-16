---
name: unslop-audit
description: Execute deterministic anti-slop quality gates with static scanners, contrast checks, and rendered UI checks.
license: MIT
metadata:
  upstream:
    - 0design/unslop-skill@12a35cc5f003ec08dcb6dd828ed0d059904902cd
    - SalvatoreCampagnese/unslop-skill@d16fe29e08bd285d611f7a40138e36bdbe809b68 (MIT)
---

# SteamFreeVault quality gate audit protocol

Adapted from `0design/unslop-skill` and `SalvatoreCampagnese/unslop-skill` (MIT).

## Mandatory gate workflow

Every milestone quality gate in `docs/UNSLOP_AUDIT.md` must combine:
1. Automated toolchain verification (`cargo fmt`, `cargo clippy`, `cargo test`, `eslint`, `tsc`, `vitest`).
2. Deterministic scanner outputs (`detect.mjs`, `detect-ui.mjs`, `detect-text.mjs`, `slop_scan.py`, `check_slop.py`, `contrast-check.py`).
3. Rendered visual verification (Playwright screenshots at 1280x720, 1366x768, 1920x1080, 2560x1440 in dark and light themes).
4. Concrete finding log listing file paths, checks applied, fixes made, and any verified remaining limitations.

No gate passes on subjective judgment alone.
