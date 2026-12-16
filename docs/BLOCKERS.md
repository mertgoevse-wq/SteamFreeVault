# Blockers

Tracked external constraints and accepted temporary risks. Every entry states what is
blocked, why, and what unblocks it. Do not remove an entry without recording the evidence.

## Accepted advisories

### RUSTSEC-2026-0543 — `chrono` is unmaintained

- **Status:** accepted, ignored in `deny.toml`.
- **Severity:** informational. The advisory reports maintenance status only; it carries no
  known vulnerability and no patched version.
- **Reach:** `chrono 0.4.46` arrives transitively through `rusqlite`'s `chrono` feature and is
  used directly for timestamps in `sfv-core` and `sfv-storage`.
- **Unblocks:** replacing `chrono` with `jiff` or `time` across the workspace, and dropping the
  `chrono` feature from the `rusqlite` dependency in `Cargo.toml`.
- **Review:** revisit at the next dependency milestone. The ignore entry must be deleted as
  soon as `cargo deny check` passes without it.

## Product blockers verified at `c8e76be`

### Non-Steam store adapters are unimplemented

- **Status:** open. Epic, GOG, Amazon Gaming, itch.io, and IndieGala return
  `ProviderError::Unsupported` from all three `StoreAdapter` methods
  (`crates/sfv-providers/src/{epic,gog,amazon,itch,indiegala}.rs`). They are honest
  skeletons.
- **Reach:** no productive call path references them. Desktop, CLI, and Scheduler
  register only GamerPower, Steam Store, ITAD, and an unconfigured
  `AuthorizedFeedProvider`.
- **Unblocks:** official, authorized public offer APIs for each store. Until then the
  capability stays `Unsupported` and the UI must not show the store as active.

### GamerPower is Steam-scoped

- **Status:** open. `crates/sfv-providers/src/gamerpower.rs:89,215,226` filters and
  requests `platform=steam`.
- **Unblocks:** a deliberate decision to widen the query and map non-Steam results to
  the universal model, with tests. Not a silent change.

### `AuthorizedFeedProvider` is unconfigured

- **Status:** open. `AuthorizedFeedProvider::new(Vec::new())` at
  `apps/desktop/src-tauri/src/state.rs:56` and the CLI equivalent means the provider is
  skipped in practice.
- **Unblocks:** a user-facing feed URL configuration path with validation.

### `cargo-audit` is not installed

- **Status:** open. `cargo-audit` is absent locally, so an independent RustSec audit
  must run through `cargo deny check advisories`.

## Product blockers verified at `c8e76be`

### Non-Steam store adapters are unimplemented

- **Status:** open. Epic, GOG, Amazon Gaming, itch.io, and IndieGala return
  `ProviderError::Unsupported` from all three `StoreAdapter` methods
  (`crates/sfv-providers/src/{epic,gog,amazon,itch,indiegala}.rs`). They are honest
  skeletons.
- **Reach:** no productive call path references them. Desktop, CLI, and Scheduler
  register only GamerPower, Steam Store, ITAD, and an unconfigured
  `AuthorizedFeedProvider`.
- **Unblocks:** official, authorized public offer APIs for each store. Until then the
  capability stays `Unsupported` and the UI must not show the store as active.

### GamerPower is Steam-scoped

- **Status:** open. `crates/sfv-providers/src/gamerpower.rs:89,215,226` filters and
  requests `platform=steam`.
- **Unblocks:** a deliberate decision to widen the query and map non-Steam results to
  the universal model, with tests. Not a silent change.

### `AuthorizedFeedProvider` is unconfigured

- **Status:** open. `AuthorizedFeedProvider::new(Vec::new())` at
  `apps/desktop/src-tauri/src/state.rs:56` and the CLI equivalent means the provider is
  skipped in practice.
- **Unblocks:** a user-facing feed URL configuration path with validation.

### `cargo-audit` is not installed

- **Status:** open. `cargo-audit` is absent locally, so an independent RustSec audit
  must run through `cargo deny check advisories`.

## Licensing

### `CDLA-Permissive-2.0` in the allow-list

- **Status:** allowed.
- **Reason:** `webpki-roots 1.0.12` (pulled in by `reqwest` with `rustls-tls`) ships the Mozilla
  root certificate bundle under the Community Data License Agreement Permissive 2.0. The
  license is permissive and redistribution-safe, so it is explicitly allowed in `deny.toml`
  rather than suppressed per crate.
