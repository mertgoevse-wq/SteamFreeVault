# Open tasks

## Milestone 2
- Configure root `Cargo.toml` workspace with strict clippy lints (`unsafe_code = "forbid"`).
- Implement `crates/sfv-core` (domain structs, 12 offer categories, 16 lifecycle statuses, classification priority, URL allowlist guard, portable/XDG path resolution, secret-redacting tracing logs).
- Implement `crates/sfv-storage` (bundled rusqlite migrations, deduplication, monthly/yearly statistics, CSV/JSON export, atomic online backup, restore, integrity checks).
- Write `docs/ARCHITECTURE.md` and pass `cargo fmt`, `cargo clippy`, and `cargo test`.
