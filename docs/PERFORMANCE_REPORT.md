# Performance report

Measured on real host hardware matching the target laptop envelope on `2026-12-18`.

## Test environment

- CPU: `12th Gen Intel(R) Core(TM) i5-1245U` (Dell Latitude 5530 target class)
- RAM: `15.7 GB` usable (16 GB installed)
- OS: Windows 11 Pro x86-64
- Build: Rust `--release` (`target/release/aurora.exe`) and Vite production builds (`apps/desktop`, `apps/website`)

## Measured CLI and SQLite metrics

| Metric | Measured value | Notes |
| --- | ---: | --- |
| Release binary size (`aurora.exe`) | 10,473,984 bytes (9.99 MiB) | Includes SQLite WAL, Rustls TLS, Keyring, and full Aurora CLI |
| Cold start (`aurora doctor --json`) | 486 ms | Fresh temp data directory, runs all 4 SQLite migrations + PRAGMA integrity check |
| Warm start (`aurora doctor --json`) | 20 ms | Existing migrated SQLite WAL database + integrity check |
| Hardware probe (`aurora hardware --json`) | 20 ms | Host detection + Dell Latitude 5530 preset output |
| Claim Sentinel dry run (`aurora claim --dry-run --json`) | 23 ms | Evaluates 13 safety checks + SQLite lookup |
| Fresh migrated SQLite DB size | 339,968 bytes (332 KiB) | Schema version `20261218000001` (all Aurora platform tables created) |

## Measured frontend and virtualization metrics

| Metric | Measured value | Notes |
| --- | ---: | --- |
| Desktop JS bundle (`apps/desktop/dist`) | 602.24 kB raw / 166.24 kB gzip | React 19 + 22 Aurora views + Lucide icons |
| Desktop CSS bundle (`apps/desktop/dist`) | 33.26 kB raw / 6.17 kB gzip | 8 WCAG AA themes + responsive layout |
| Website initial JS bundle (`apps/website/dist`) | 287.80 kB + 12.35 kB raw / 92.34 kB gzip | Three.js excluded from initial load |
| Website lazy 3D chunk (`three-vendor`) | 691.29 kB raw / 177.03 kB gzip | Loaded only when WebGL is available and 3D mode is active; pauses off-screen via `IntersectionObserver` |
| Game Wall 2.0 DOM nodes at 100 / 1,000 / 5,000 / 10,000 / 50,000 entries | Strictly < 120 DOM items | Verified deterministically in `apps/desktop/src/views/GameWallView.test.tsx` (1,285 ms across all 5 scales in jsdom) |
| Playwright E2E + 42 Screenshot Factory captures | 56 passed in 40.8 s | 14 responsive/app checks + 14 views across `1280x800`, `1920x1080`, `2560x1440` |

## Performance modes

Project Aurora defaults to resource-conscious settings (`Eco` / `Low` ambient) so laptops with integrated graphics such as the Dell Latitude 5530 stay responsive on battery and honor `prefers-reduced-motion`.
