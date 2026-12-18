# Unslop audit

Audit date: `2026-12-18`
Version: `2.0.0-beta.1`

## Automated gate results

| Check | Command / scope | Measured result |
| --- | --- | --- |
| TypeScript strictness (`any`, `@ts-ignore`) | `apps/desktop/src`, `apps/website/src` (non-test) | `0` occurrences (`tsc --noEmit` exit 0, ESLint 0 warnings) |
| CSS layout-animation hygiene (`transition: all`) | `apps/desktop/src`, `apps/website/src` | `0` occurrences |
| WCAG AA contrast across all themes | `node tools/palette-check.mjs` | `8` themes, `96` contrast checks, `0` failures |
| Shipped asset manifest & local links | `node tools/asset-check.mjs` | `80` manifest assets, `6` checks passed, `0` failures |
| 11-language README prose, badges, idempotency | `node tools/readme-check.mjs` | `11` READMEs passed, `0` em-dashes, `0` banned hype terms |
| Rust clippy pedantic + panic/unwrap denial | `cargo clippy --workspace` and Tauri clippy | Exit `0` with `-D warnings` |
| Dead navigation audit | `apps/desktop/src/AuroraViews.test.tsx` | All `22` sidebar views mount interactive content with zero dead links |
| Demo data honesty | `apps/desktop/e2e/screenshot-factory.spec.ts` | Explicit `"Demo dataset (not live ownership)"` banner verified on all `42` captures |
