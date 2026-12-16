# SteamFreeVault anti-slop policy

SteamFreeVault applies a strict anti-AI-slop policy across code, user interface, documentation, and commit history.

## Local skill bindings

Project-local rules live in `.claude/skills/`:

- [unslop-ui](.claude/skills/unslop-ui/SKILL.md): spacing scale, neutral ramp, single accent rule, icon hygiene, CSS motion constraints, and contrast gates.
- [unslop-code](.claude/skills/unslop-code/SKILL.md): test-first workflow, zero `any` in TypeScript, zero `unwrap()`/`expect()` in non-test Rust paths, no single-implementation factories, and explicit typed error boundaries.
- [unslop-docs](.claude/skills/unslop-docs/SKILL.md): straight quotes, zero em-dashes in clause punctuation, sentence-case headings, and evidence-backed claims only.
- [unslop-audit](.claude/skills/unslop-audit/SKILL.md): deterministic scanner suite, contrast calculation, and Playwright viewport verification.

## Mandatory quality gates

Every milestone gate recorded in [UNSLOP_AUDIT.md](UNSLOP_AUDIT.md) requires:

1. Passing formatter, linter, typechecker, and test suites.
2. Deterministic scanner checks (`detect.mjs`, `detect-ui.mjs`, `detect-text.mjs`, `slop_scan.py`, `check_slop.py`, `contrast-check.py`).
3. Rendered visual verification at 1280x720, 1366x768, 1920x1080, and 2560x1440 in dark and light modes for UI milestones.

## Banned patterns

- UI: purple gradients, glow halos, decorative glassmorphism, emoji chrome, tracked uppercase eyebrows, `transition: all`, layout-property animation (`width`, `height`, `top`, `left`), placeholder metrics, dead controls.
- Code: `any` casts, silent exception catching, unused dependencies, speculative abstractions, `utils`/`helpers` dumping grounds, TODO placeholders.
- Prose: em-dashes used as clause punctuation, curly quotes, bold-label bullet lists, marketing hype words, and unmeasured claims.
