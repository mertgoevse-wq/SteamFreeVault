## Summary

Describe what changed and why. Reference any related issues (`Closes #123`).

## Scope of changes

- [ ] Rust workspace crates (`crates/`)
- [ ] Headless CLI (`apps/cli`)
- [ ] Tauri desktop host (`apps/desktop/src-tauri`)
- [ ] Desktop frontend (`apps/desktop/src`)
- [ ] Documentation or community files (`docs/`, root `.md`, `.github/`)
- [ ] Packaging or CI (`packaging/`, `scripts/`, `.github/workflows/`)

## Verification

Paste or summarize the checks you ran locally:

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --locked --workspace --all-targets -- -D warnings`
- [ ] `cargo test --locked --workspace`
- [ ] `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml --all -- --check`
- [ ] `cargo clippy --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings`
- [ ] `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml`
- [ ] `pnpm --dir apps/desktop lint && pnpm --dir apps/desktop typecheck && pnpm --dir apps/desktop test && pnpm --dir apps/desktop build`
- [ ] `node tools/asset-check.mjs && node tools/palette-check.mjs`

## Security and policy checklist

- [ ] No storefront passwords, TOTP tokens, or browser cookies are requested, stored, or logged.
- [ ] `AUTO_CLAIM_UNSUPPORTED` remains enforced; no unauthorized auto-claiming was added.
- [ ] All external URLs pass `sfv_core::url_guard::validate_external_url` or `validate_feed_url`, and HTTP calls use `build_store_http_client` / `build_feed_client` with `get_text_bounded`.
- [ ] Secrets are stored only through `OsKeyringVault` or `HeadlessEnvVault`, never in plaintext files or unencrypted backups.
- [ ] No `unsafe` code, `unwrap()`/`expect()` in non-test Rust paths, or TypeScript `any` was introduced.
- [ ] Documentation and capability tables remain accurate to real code behavior.
