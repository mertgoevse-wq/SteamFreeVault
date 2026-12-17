# Project Aurora — Resume & Context Handoff

> **For agentic workers / model handoff:** This file preserves the complete working context of Project Aurora (SteamFreeVault v2.0.0).

## Current State
- **Project Name**: Project Aurora (SteamFreeVault v2.0.0)
- **Active Waves**: Waves A through U fully completed, integrated, and verified.
- **Repository**: `https://github.com/mertgoevse-wq/SteamFreeVault`
- **Local Workspace**: `C:\Users\Win11 Pro\Desktop\SteamFreeVault`

## Architectural Invariants
1. Shared business logic in `crates/sfv-core`, `crates/sfv-storage`, `crates/sfv-providers`, `crates/sfv-auth`, `crates/sfv-claims`, and `crates/sfv-scheduler`.
2. Steam `AutoClaim` permanently disabled (`ClaimMode::AutoClaim` as `AUTO_CLAIM_UNSUPPORTED`).
3. Strict SSRF and DNS re-binding protection via `GuardedResolver` and `url_guard::validate_external_url`.
4. Zero plaintext secret storage on disk (OS native credential vault or headless in-memory vault).

## Verification Status
- Rust workspace tests: 129+ tests passing (`cargo test --workspace`).
- Frontend tests: 46 Vitest component tests passing (`pnpm --dir apps/desktop test`).
- Typechecking & Linting: Clean.
- Palette & Asset Checks: Verified (`node tools/palette-check.mjs`).
