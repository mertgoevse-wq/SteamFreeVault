# AGENTS.md

Coding agent conventions for SteamFreeVault.

## Non-negotiable workflow

1. Write failing tests first before implementing features or fixes.
2. Read the design tokens in `docs/DESIGN_SYSTEM.md` and `unslop.palette.json` before modifying UI files.
3. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and frontend lint/typecheck/test checks before every commit.
4. Keep documentation strictly synchronized with real code behavior and real measured test/benchmark outputs.

## Banned patterns

- UI: purple gradients, glow halos, decorative glassmorphism, emoji icons in app chrome, tracked uppercase eyebrows, `transition-all`, animations on layout properties (`width`, `height`, `top`, `left`, `margin`), placeholder metrics, dead buttons.
- Code: `any` in TypeScript, `unwrap()`/`expect()` in non-test Rust paths, silent exception swallowing, speculative single-implementation factories, `utils`/`helpers`/`misc` dumping files, TODO placeholders.
- Prose and commits: em-dashes used as clause punctuation, curly quotes, bold-label bullet lists, hype words (`seamless`, `robust`, `comprehensive`, `leverage`, `supercharge`, `revolutionary`), and template prefixes (`This commit...`).

## Local skills

Load `.claude/skills/unslop-ui/SKILL.md`, `.claude/skills/unslop-code/SKILL.md`, `.claude/skills/unslop-docs/SKILL.md`, and `.claude/skills/unslop-audit/SKILL.md` during planning, coding, and quality gates.
