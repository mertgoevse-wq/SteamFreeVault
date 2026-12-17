# PROJECT AURORA — PRODUCTION TASKS

**Last Updated**: 2026-12-17T21:31:19Z  
**Execution Model**: Autonomous, systematic, evidence-based

## Task States

- `NOT_STARTED`: No implementation exists
- `SCAFFOLDED`: Module structure exists, no logic
- `IMPLEMENTED`: Logic complete, not integrated
- `INTEGRATED`: Connected to production call path
- `FIXTURE_TESTED`: Unit tests pass with mock data
- `LIVE_TESTED`: Integration test with real API (where allowed)
- `NATIVE_TESTED`: Verified in compiled Tauri app
- `BLOCKED`: External dependency prevents progress
- `RELEASE_VERIFIED`: Shipped and verified in release artifact

## R01 — Security and Price Safety

**Priority**: P0 (Blocks all other work)  
**Owner**: Autonomous execution  
**Dependencies**: None

### R01.1: Audit Price Fallbacks
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-providers/src/{epic,gog,amazon,itch,indiegala}.rs`
- **Action**: Find all `.unwrap_or(0)`, `.unwrap_or_default()` on price fields
- **Test**: Create test cases with missing/null/invalid price data
- **Exit**: No price field defaults to 0 without explicit "price unknown" state

### R01.2: Audit HTTP Client Security
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-providers/src/{epic,gog,amazon,itch,indiegala}.rs`
- **Action**: Verify all clients use `GuardedResolver`, HTTPS-only, host allowlist
- **Action**: Remove all `Client::new()` fallbacks
- **Test**: Unit tests for SSRF protection, DNS rebinding, redirect validation
- **Exit**: All HTTP clients use hardened, purpose-built client factory

### R01.3: Type-Safe Price Model
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-core/src/price.rs` (new)
- **Design**: 
  ```rust
  enum PriceStatus {
      Known { amount: u32, currency: String, verified: bool },
      Unknown,
      NotApplicable, // F2P, demo, etc.
  }
  ```
- **Test**: Exhaustive tests for all price states and transitions
- **Exit**: Type system prevents treating unknown prices as free

### R01.4: Offer Classification Model
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-core/src/offer_type.rs` (new)
- **Design**:
  ```rust
  enum OfferType {
      PermanentFree,
      FreeToKeepPromotion { ends_at: DateTime<Utc> },
      FreeToPlay,
      FreeWeekend { ends_at: DateTime<Utc> },
      Demo,
      DLC,
      Expansion,
      SubscriptionBenefit,
      ExternalKey,
      CloudGaming,
      Upcoming,
  }
  ```
- **Test**: Classification rules for each store with edge cases
- **Exit**: No offer misclassified as FreeToKeep without explicit promotion evidence

---

## R02 — Actual Multi-Store Discovery

**Priority**: P0  
**Owner**: Autonomous execution  
**Dependencies**: R01 complete

### R02.1: Verify Live Endpoints
- **Status**: NOT_STARTED
- **Action**: Test each adapter's HTTP endpoints for status 200, correct Content-Type
- **Files**: Document actual working endpoints in `docs/STORE_ENDPOINTS.md`
- **Exit**: Only use documented, verified, authorized endpoints

### R02.2: Integrate New Adapters into Registry
- **Status**: NOT_STARTED
- **Files**: 
  - `apps/desktop/src-tauri/src/state.rs:46`
  - `apps/cli/src/main.rs` (verify same pattern)
- **Action**: Instantiate and register Epic, GOG, Amazon, itch.io, IndieGala adapters
- **Test**: Integration test verifying all 9 providers return offers
- **Exit**: Desktop scan includes all stores, CLI `scan` sees all stores

### R02.3: Provider Health Monitoring
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-providers/src/health.rs` (new)
- **Action**: Track per-provider success/fail rates, last successful scan
- **UI**: Show provider health in settings/diagnostics
- **Exit**: Users can see which stores are working

---

## R03 — Universal Storage

**Priority**: P1  
**Dependencies**: R02 complete

### R03.1: Multi-Store Offer Schema
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-storage/migrations/*.sql`
- **Action**: Extend offers table with store_id, store-specific metadata
- **Test**: Migration from existing Steam-only data

### R03.2: Account Linking
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-storage/src/account_storage.rs` (new)
- **Action**: Store multiple accounts per store, link to licenses
- **Exit**: Can track "I own this on Steam AND Epic"

---

## R04 — Vault Radar

**Priority**: P1  
**Dependencies**: R03 complete

### R04.1: Multi-Store Offer Feed
- **Status**: NOT_STARTED
- **Files**: `apps/desktop/src/features/radar/*.tsx` (new)
- **Action**: Build cinematic grid view with store badges, countdown, confidence
- **Exit**: Native screenshot shows offers from multiple stores

---

## R05 — DLC Guardian

**Priority**: P2  
**Dependencies**: R03 complete

[Detailed tasks TBD after R01-R04]

---

## R06 — Universal Game Wall

**Priority**: P2  
**Dependencies**: R03 complete

[Detailed tasks TBD]

---

## R07 — Vault Passport

**Priority**: P2  
**Dependencies**: R06 complete

[Detailed tasks TBD]

---

## R08 — Game Cinema

**Priority**: P2  
**Dependencies**: R07 complete

[Detailed tasks TBD]

---

## R09 — Claim Sentinel

**Priority**: P2  
**Dependencies**: R02 complete

[Detailed tasks TBD]

---

## R10 — Smart Features

**Priority**: P3  
**Dependencies**: R09 complete

[Detailed tasks TBD]

---

## R11 — Cross Platform

**Priority**: P1 (Parallel with R04-R10)

### R11.1: macOS CI
- **Status**: NOT_STARTED
- **Files**: `.github/workflows/*.yml`
- **Action**: Add `macos-latest` runner, DMG/APP bundle targets
- **Exit**: CI builds macOS artifacts

### R11.2: macOS Keychain
- **Status**: NOT_STARTED
- **Files**: `crates/sfv-auth/Cargo.toml`, `crates/sfv-auth/src/vault.rs`
- **Action**: Verify `keyring` crate Apple Keychain feature is enabled
- **Test**: Manual test on macOS

---

## R12 — Branding

**Priority**: P2  
**Dependencies**: R04 complete (need screenshots first)

### R12.1: Version Synchronization
- **Status**: NOT_STARTED
- **Action**: Decide actual version (2.0.0-rc.1 or 0.9.0 based on completion)
- **Files**: `Cargo.toml`, `apps/desktop/src-tauri/Cargo.toml`, `tauri.conf.json`
- **Exit**: All version fields match

### R12.2: Product Name Update
- **Status**: NOT_STARTED
- **Files**: `tauri.conf.json:3`
- **Action**: Change `productName` to "Project Aurora"
- **Decision**: Keep `identifier: "com.steamfreevault.app"` for data migration
- **Exit**: Window title shows "Project Aurora"

---

## R13 — Native Screenshots

**Priority**: P2  
**Dependencies**: R04, R06, R08 complete

### R13.1: Build and Launch
- **Status**: NOT_STARTED
- **Command**: `pnpm --dir apps/desktop tauri build`
- **Action**: Install, launch, navigate to each major view
- **Tools**: Windows Snipping Tool, Playwright
- **Exit**: 8+ screenshots of actual running application

---

## R14 — BRAG Product Video

**Priority**: P3  
**Dependencies**: R13 complete

[Detailed tasks TBD]

---

## R15 — Professional README Suite

**Priority**: P3  
**Dependencies**: R13, R14 complete

[Detailed tasks TBD]

---

## R16 — GitHub Pages & Community

**Priority**: P3  
**Dependencies**: R15 complete

[Detailed tasks TBD]

---

## R17 — Performance and Unslop

**Priority**: P2 (Continuous)  
**Dependencies**: R06 complete

[Detailed tasks TBD]

---

## R18 — Release Verification

**Priority**: P0 (Final gate)  
**Dependencies**: R01-R17 complete

### R18.1: Pre-Release Checklist
- **Status**: NOT_STARTED
- All quality gates pass
- Native app starts without errors
- Multi-store discovery works
- No security regressions
- Cross-platform builds succeed

### R18.2: GitHub Release
- **Status**: NOT_STARTED
- **Action**: Tag version, create release, upload artifacts
- **Files**: SHA256SUMS, SBOM, build report
- **Exit**: Release URL with downloadable installers

---

## Current Focus

**Active**: R01.1 (Price Fallback Audit)  
**Next**: R01.2 → R01.3 → R01.4 → R02.1

**Blocking Issues**: None identified yet

**External Blockers**: 
- GitHub MCP plugin: HTTP 400 (documented, does not block core work)
