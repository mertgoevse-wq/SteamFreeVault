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

## Licensing

### `CDLA-Permissive-2.0` in the allow-list

- **Status:** allowed.
- **Reason:** `webpki-roots 1.0.12` (pulled in by `reqwest` with `rustls-tls`) ships the Mozilla
  root certificate bundle under the Community Data License Agreement Permissive 2.0. The
  license is permissive and redistribution-safe, so it is explicitly allowed in `deny.toml`
  rather than suppressed per crate.
