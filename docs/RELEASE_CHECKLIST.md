# Release checklist (`v2.0.0-beta.1`)

| Gate | Status | Evidence |
| --- | --- | --- |
| Workspace `cargo fmt --all -- --check` | `VERIFIED` | Exit 0 |
| Workspace `cargo clippy --workspace --all-targets -- -D warnings` | `VERIFIED` | Exit 0 |
| Workspace `cargo test --workspace` | `VERIFIED` | 173 passed, 0 failed |
| Tauri `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | `VERIFIED` | 4 passed, 0 failed |
| Desktop `lint`, `typecheck`, `test`, `build` | `VERIFIED` | 62 Vitest tests across 10 files |
| Desktop Playwright E2E + Screenshot Factory | `VERIFIED` | 56 passed (14 app E2E + 42 captures) |
| 3D Showcase Website `typecheck`, `lint`, `test`, `build` | `VERIFIED` | 7 Vitest tests passed |
| Palette WCAG AA contrast (`node tools/palette-check.mjs`) | `VERIFIED` | 8 themes, 96 checks, 0 failures |
| Asset integrity (`node tools/asset-check.mjs`) | `VERIFIED` | 80 manifest assets, 6 checks passed |
| 11-language README validation (`node tools/readme-check.mjs`) | `VERIFIED` | 11 READMEs passed, idempotent |
| Native Windows CLI release build & smoke benchmark | `VERIFIED` | `target/release/aurora.exe` (9.99 MiB, 20 ms warm doctor) |
| BRAG 9-scene product video render | `VERIFIED` | 1350 frames (45 s, 3.23 MB local MP4 + poster + VTT) |
| Windows/macOS code signing & notarization | `BLOCKED` | No certificates provisioned (see `docs/BLOCKERS.md`) |
| Public GitHub Release tag, installers, `SHA256SUMS.txt`, GitHub Pages deploy | `NOT_STARTED` | Pending explicit user confirmation to push to remote and cut pre-release tag |
