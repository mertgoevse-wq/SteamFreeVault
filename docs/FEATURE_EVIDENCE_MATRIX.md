# Feature Evidence Matrix

Derived from the working tree at commit `c8e76be` (branch `main`). Each row cites the
file and line that prove the current state. A row marked "Report" is quoted from an
earlier status document and is not backed by the code path below it.

## Store adapters (universal discovery / library / claim)

| Store | Discovery | Library import | Claim | Wired into registry | Evidence |
| --- | --- | --- | --- | --- | --- |
| Steam | Yes (Steam Store API) | No | Assisted + Key redemption; AutoClaim disabled | Yes | `crates/sfv-providers/src/capabilities.rs:51-92`, `apps/desktop/src-tauri/src/state.rs:54` |
| Epic Games Store | **No** — `Unsupported` | No | No | No | `crates/sfv-providers/src/epic.rs:43,53,68` |
| GOG | **No** — `Unsupported` | No | No | No | `crates/sfv-providers/src/gog.rs:43,53,68` |
| Amazon Gaming | **No** — `Unsupported` | No | No | No | `crates/sfv-providers/src/amazon.rs:45,55,70` |
| itch.io | **No** — `Unsupported` | No | No | No | `crates/sfv-providers/src/itch.rs:43,53,68` |
| IndieGala | **No** — `Unsupported` | No | No | No | `crates/sfv-providers/src/indiegala.rs:45,55,70` |

Each adapter returns `ProviderError::Unsupported { store_id, capability }` from all
three trait methods (`discover_offers`, `import_library`, `execute_claim`). No network
call, no parse logic, no state.

## Offer providers (discovery only)

| Provider | Status | Coverage | Evidence |
| --- | --- | --- | --- |
| GamerPower | Live, **Steam-only** | Filters non-Steam items and requests `platform=steam` | `crates/sfv-providers/src/gamerpower.rs:89,215,226` |
| IsThereAnyDeal (ITAD v2) | Live, requires API key | Price history / deals | `apps/desktop/src-tauri/src/state.rs:55` |
| Authorized feeds (RSS/Atom) | Live but **unconfigured** | `AuthorizedFeedProvider::new(Vec::new())` → skipped | `apps/desktop/src-tauri/src/state.rs:56` |
| Steam Store | Live | Store API discovery + verifier | `apps/desktop/src-tauri/src/state.rs:54,59` |

## Productive call paths

| Surface | Providers wired | Evidence |
| --- | --- | --- |
| Desktop (`state.rs::build_registry`) | GamerPower, Steam, ITAD, AuthorizedFeeds | `apps/desktop/src-tauri/src/state.rs:53-59` |
| CLI (`commands.rs::build_registry`, allow-list) | Same four; allow-list `["gamerpower","steam_store","isthereanydeal","authorized_feeds"]` | `apps/cli/src/commands.rs:146-159,183-186` |
| Scheduler (`runner.rs`) | Same four | `crates/sfv-scheduler/src/runner.rs` |

No call path consumes the Epic/GOG/Amazon/itch/IndieGala `StoreAdapter`s. The only
consumer is `crates/sfv-providers/tests/multistore_adapters_test.rs`, which asserts the
`Unsupported` return values.

## Claims

| Claim mode | Status | Evidence |
| --- | --- | --- |
| `AutoClaim` (Steam) | Disabled — `AUTO_CLAIM_UNSUPPORTED` | `apps/cli/src/commands.rs` version output, `sfv-claims` engine |
| `AssistedClaim` | Implemented for Steam; opens validated external URL, requires post-hoc verification | `crates/sfv-claims/src/engine.rs` |
| `DryRun` | Implemented as simulation, produces no library entry | `crates/sfv-claims/src/engine.rs` |

## What prior status documents claimed vs. code

- `PROJECT_STATUS.md` and `ROADMAP.md` mark Milestone 16–20 "completed" and describe
  "Epic Games Store, GOG, Amazon Prime Gaming, itch.io, and IndieGala freebie adapters
  fully implemented". The adapters are honest `Unsupported` stubs. The milestone
  labels should be read as "adapter skeleton + capability reporting", not live
  integration.
- `brag-output/brag-plan.md` and `brag-output/composition/Root.tsx` showed Epic/GOG/Amazon
  as "Active" with automatic sync, which the code does not support. Corrected in Wave M:
  both files now list those adapters as registered but `Unsupported`, and the video was
  rendered only after that correction.

## Test coverage honesty

| Test file | Kind | Network |
| --- | --- | --- |
| `crates/sfv-providers/tests/provider_tests.rs` | `include_str!` fixtures + wiremock | No live network |
| `crates/sfv-providers/tests/registry_test.rs` | Assertions on registry composition | No |
| `crates/sfv-providers/tests/multistore_adapters_test.rs` | Asserts `Unsupported` for each adapter | No |
| `crates/sfv-storage/tests/migration_test.rs` | Real migration runner | No |
| `apps/desktop` vitest | React component tests | No |
| `apps/desktop` Playwright | Browser E2E | Mocked back end |
