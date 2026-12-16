# CLAUDE.md

Project instructions for SteamFreeVault.

## Architecture invariants

- Shared business logic lives in `crates/sfv-core`, `crates/sfv-storage`, `crates/sfv-providers`, `crates/sfv-auth`, `crates/sfv-claims`, and `crates/sfv-scheduler`.
- Both `apps/desktop/src-tauri` and `apps/cli` link directly to those crates. Never duplicate discovery, classification, validation, or claim eligibility rules inside Tauri commands or CLI handlers.
- Never claim or imply that Valve offers an authorized automatic store license claim API. `ClaimMode::AutoClaim` must stay disabled (`AUTO_CLAIM_UNSUPPORTED`) unless Valve publishes an official OAuth/API scope.
- Never open `steam://install/`, `steam://run/`, or unvalidated URLs. All external links pass `sfv_core::url_guard::validate_external_url`.

## Quality commands

- Rust formatting, lint, and tests:
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Frontend checks:
  - `pnpm --dir apps/desktop lint`
  - `pnpm --dir apps/desktop typecheck`
  - `pnpm --dir apps/desktop test`
  - `pnpm --dir apps/desktop test:e2e`

## Anti-AI-slop policy

Project-local skills under `.claude/skills/` enforce code, UI, documentation, and audit standards:
- `.claude/skills/unslop-ui/SKILL.md`
- `.claude/skills/unslop-code/SKILL.md`
- `.claude/skills/unslop-docs/SKILL.md`
- `.claude/skills/unslop-audit/SKILL.md`

See [docs/ANTI_SLOP.md](docs/ANTI_SLOP.md) and [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md).

## Persistent project tracking

Update `PROJECT_STATUS.md`, `ROADMAP.md`, `OPEN_TASKS.md`, `CHANGELOG.md`, and `docs/UNSLOP_AUDIT.md` at the end of every milestone before committing.
