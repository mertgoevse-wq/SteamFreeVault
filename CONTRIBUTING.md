# Contributing to Project Aurora (SteamFreeVault)

Thank you for contributing to Project Aurora (`SteamFreeVault`). Every pull request is reviewed against the same testing, security, accessibility, and prose standards enforced by CI.

## Development workflow

1. Fork the repository and create a topic branch from `main`.
2. Write failing tests first for any new feature, adapter, storage migration, or bug fix.
3. Implement the smallest change needed to pass the new tests and keep all existing tests green.
4. Keep documentation synchronized with actual code behavior and measured test outputs. Do not claim capabilities or integrations that are not wired in the codebase.
5. Run all local quality gates before opening a pull request.

## Local quality gates

Run these checks from the repository root before every commit. They mirror `.github/workflows/ci.yml`:

```bash
# Rust workspace formatting, lints, and tests
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace

# Tauri desktop host formatting, lints, and tests
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml

# Desktop frontend lint, typecheck, unit tests, and production build
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
pnpm --dir apps/desktop test
pnpm --dir apps/desktop build

# Shipped asset integrity and theme contrast checks
node tools/asset-check.mjs
node tools/palette-check.mjs
```

When touching website files under `apps/website` (if present in your branch), run the corresponding `pnpm --dir apps/website` lint, typecheck, and build commands as well.

When touching Rust dependencies or lockfiles, also run:

```bash
cargo deny check
cargo audit --file Cargo.lock
cargo audit --file apps/desktop/src-tauri/Cargo.lock
```

## Coding and UI rules

- Rust code enforces `unsafe_code = "forbid"` and denies `unwrap_used`, `expect_used`, `panic`, `todo`, and `unimplemented` in non-test paths (`Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`).
- TypeScript code must avoid `any`, silent exception swallowing, dead buttons, and placeholder metrics.
- Read `docs/DESIGN_SYSTEM.md` and `unslop.palette.json` before modifying UI files. Do not add purple gradients, glow halos, decorative glassmorphism, emoji icons in application chrome, tracked uppercase eyebrows, `transition-all`, or animations on layout properties (`width`, `height`, `top`, `left`, `margin`).
- Avoid speculative single-implementation factories and generic `utils`, `helpers`, or `misc` dumping files.

## Security boundaries

Contributions must preserve every security invariant documented in `SECURITY.md` and `docs/THREAT_MODEL.md`:

- Never request, store, or process storefront passwords, Steam Guard TOTP codes, or browser session cookies (`steamLoginSecure`, `sessionid`).
- Never implement unauthorized auto-claiming. `AuthorizedAutoClaim` remains `Unsupported` (`AUTO_CLAIM_UNSUPPORTED`) unless a storefront publishes an authorized third-party claiming API.
- Validate all outbound storefront and reference URLs through `sfv_core::url_guard::validate_external_url` and all user-configured feed URLs through `sfv_core::url_guard::validate_feed_url`.
- Use `sfv_providers::http::build_store_http_client` or `build_feed_client` with `get_text_bounded` for all production HTTP calls so DNS-rebinding protection (`GuardedResolver`), `https_only(true)`, `no_proxy()`, redirect screening, and the 4 MiB body cap remain active.
- Store secrets only in `OsKeyringVault` or `HeadlessEnvVault` (`crates/sfv-auth/src/vault.rs`). Never write plaintext secrets to SQLite, JSON config files, or unencrypted backups.
- Never load or execute untrusted runtime plugins, scripts, or dynamic libraries.

## Conventional Commits

Use [Conventional Commits](https://www.conventionalcommits.org/) with an imperative subject line targeting 50 characters (72 characters maximum), no trailing period, and no template prefixes such as `This commit...`:

```text
<type>(<scope>): <imperative summary>
```

Common types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`, `perf`, `security`.

Examples:

- `feat(providers): add decimal price parser for gog catalog`
- `fix(storage): validate foreign keys before migration commit`
- `docs(community): add adapter development guide`

## Documentation and prose rules

- Use sentence case for headings, labels, and table columns.
- Use straight quotes (`"` and `'`) only.
- Avoid em-dashes as clause punctuation, bold-label bullet lists, and promotional filler banned by `.claude/skills/unslop-docs/SKILL.md` and `AGENTS.md`.

## License compatibility

Project Aurora is licensed under the MIT License (`LICENSE`). By submitting a pull request, you confirm that your contribution is original work or comes from a compatible permissive license (such as MIT, Apache-2.0, BSD, or ISC) allowed by `deny.toml`, and that you have the right to license it under MIT.
