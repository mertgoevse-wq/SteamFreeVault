# Universal Gaming Vault (Milestones 14 & 15) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the universal data model (`StoreId`, identifiers, universal offer & entitlement model), execute robust SQLite migrations preserving all historical Steam data, build the modular trait-based Store Adapter System with individual capability checks, and refactor the Claim Engine to enforce strict security invariants across multiple stores (Steam, Epic, GOG, Amazon Gaming, itch.io, IndieGala).

**Architecture:** Extend existing workspace crates (`sfv-core`, `sfv-storage`, `sfv-providers`, `sfv-claims`) cleanly using modular traits and static adapter registries without code duplication or breaking architectural invariants.

**Tech Stack:** Rust 2021, SQLx / SQLite, Tauri v2 IPC, React 19 / TypeScript strict.

**Spec:** `docs/UNIVERSAL_VAULT_PLAN.md` and user architectural directives (Ansatz A).

## Global Constraints

- No automatic store license claim API exists for Valve; `ClaimMode::AutoClaim` must stay disabled (`AUTO_CLAIM_UNSUPPORTED`) unless Valve publishes an official OAuth/API scope.
- All external links must pass `sfv_core::url_guard::validate_external_url`.
- Tokens and secrets must be stored in the OS Credential Vault (Windows Credential Manager / Linux Secret Service).
- Shared business logic stays strictly in crates; never duplicate discovery, classification, validation, or claim eligibility rules inside Tauri commands or CLI handlers.
- No paid purchases, no unknown final price claims, no 2FA/CAPTCHA bypass, no rate-limit evasion, no unauthorized Steam auto-claims.

## Review Focus

1. **Database Migration Safety & Backfill:** Ensuring historical Steam offers, claims, and library items are preserved 100% without data loss or foreign key violations during versioned SQLite migrations. Tested via `sfv-storage` integration tests.
2. **Cross-Store Deduplication:** Distinguishing product deduplication (visual grouping of the same game across stores) from license deduplication (per store, account, and actual entitlement). Tested via unit tests in `sfv-core`.
3. **Capability-Driven Claim Engine:** Ensuring platforms without authorized auto-claim support correctly fall back to assisted claim or block unverified claims while preserving strict Steam restrictions. Tested via unit/integration tests in `sfv-claims`.
4. **Credential Isolation:** Ensuring discovery and metadata providers never receive store credentials. Tested via mock adapter audits in `sfv-providers`.
5. **Error Isolation:** Ensuring a failure in one store adapter (e.g. Epic timeout) never blocks other store syncs or claims. Tested via concurrent provider execution tests in `sfv-providers`.

---

### Task 1: Universal Identifiers and StoreId Enum in `sfv-core`

**Files:**
- Create: `crates/sfv-core/src/universal_ids.rs`
- Modify: `crates/sfv-core/src/lib.rs`, `crates/sfv-core/src/domain.rs`
- Test: `crates/sfv-core/tests/universal_ids_test.rs`

**Interfaces:**
- Produces: `StoreId`, `DiscoverySourceId`, `MetadataProviderId`, `RedemptionPlatformId`, `AccountId`, `ProductId`, `ExternalProductId`, `OfferId`, `EntitlementId`, `PromotionId` with robust `serde` serialization, stable string representations, and `Hash`/`Eq`/`Clone` traits.

- [ ] **Step 1: Write the failing test for `StoreId` serialization and stability**

```rust
#[test]
fn test_store_id_serialization() {
    let steam = StoreId::Steam;
    let json = serde_json::to_string(&steam).unwrap();
    assert_eq!(json, "\"steam\"");
    let deserialized: StoreId = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, StoreId::Steam);
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p sfv-core --test universal_ids_test`
Expected: FAIL (types not defined)

- [ ] **Step 3: Implement universal IDs and `StoreId` in `crates/sfv-core/src/universal_ids.rs`**

Define `StoreId` enum with all required variants (`Steam`, `Epic`, `Gog`, `AmazonGaming`, `ItchIo`, `IndieGala`, `Fanatical`, `HumbleBundle`, `Ubisoft`, `Ea`, `BattleNet`, `MicrosoftStore`, `Xbox`, `LegacyGames`, `ZoomPlatform`, `Other(String)`) and strongly-typed ID newtypes.

- [ ] **Step 4: Run test to verify success**

Run: `cargo test -p sfv-core --test universal_ids_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-core/src/universal_ids.rs crates/sfv-core/src/lib.rs crates/sfv-core/tests/universal_ids_test.rs
git commit -m "feat(sfv-core): add universal identifiers and StoreId enum"
```

---

### Task 2: Universal Offer and Entitlement Model in `sfv-core`

**Files:**
- Create: `crates/sfv-core/src/universal_offer.rs`
- Modify: `crates/sfv-core/src/lib.rs`, `crates/sfv-core/src/domain.rs`
- Test: `crates/sfv-core/tests/universal_offer_test.rs`

**Interfaces:**
- Consumes: `StoreId`, `AccountId`, `ProductId`, `OfferId`, `EntitlementId` from Task 1.
- Produces: `UniversalOffer`, `UniversalEntitlement`, `LicenseType` (Permanent, Temporary, FreeToPlay, FreeToKeep, Dlc, Expansion, Soundtrack, Bundle, ExternalKey, Subscription, CloudGaming, DrmFreeDownload, InGameItem), and price/region validation structs.

- [ ] **Step 1: Write the failing test for license types and offer validation**

```rust
#[test]
fn test_universal_offer_pricing() {
    let offer = UniversalOffer {
        id: OfferId::new("epic-free-game-1"),
        store_id: StoreId::Epic,
        license_type: LicenseType::FreeToKeep,
        original_price_cents: 1999,
        current_price_cents: 0,
        currency: "USD".to_string(),
        verified: true,
        ..Default::default()
    };
    assert!(offer.is_free_claimable());
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p sfv-core --test universal_offer_test`
Expected: FAIL

- [ ] **Step 3: Implement universal offer model in `crates/sfv-core/src/universal_offer.rs`**

Implement structs, validation helpers, and helper methods.

- [ ] **Step 4: Run test to verify success**

Run: `cargo test -p sfv-core --test universal_offer_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-core/src/universal_offer.rs crates/sfv-core/src/lib.rs crates/sfv-core/tests/universal_offer_test.rs
git commit -m "feat(sfv-core): add universal offer and entitlement model"
```

---

### Task 3: SQLite Versioned Migration and Backfill in `sfv-storage`

**Files:**
- Create: `crates/sfv-storage/migrations/20261216000001_universal_vault.sql`
- Modify: `crates/sfv-storage/src/db.rs`, `crates/sfv-storage/src/repository.rs`
- Test: `crates/sfv-storage/tests/migration_test.rs`

**Interfaces:**
- Consumes: Universal domain models from `sfv-core`.
- Produces: Versioned migration running successfully over existing SQLite DBs, backfilling legacy Steam data into the unified schema with account-specific ownership tracking.

- [ ] **Step 1: Write migration test verifying legacy Steam data retention**

```rust
#[tokio::test]
async fn test_migration_preserves_steam_data() {
    // Setup v1 DB with legacy Steam offers, run migration, verify counts
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p sfv-storage --test migration_test`
Expected: FAIL

- [ ] **Step 3: Implement SQL migration and repository updates**

Create `crates/sfv-storage/migrations/20261216000001_universal_vault.sql` and update storage repositories.

- [ ] **Step 4: Run test to verify success**

Run: `cargo test -p sfv-storage --test migration_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-storage/migrations/20261216000001_universal_vault.sql crates/sfv-storage/src/
git commit -m "feat(sfv-storage): add universal multi-store SQLite migration and backfill"
```

---

### Task 4: Store Adapter Traits and Capability Registry in `sfv-providers`

**Files:**
- Create: `crates/sfv-providers/src/traits.rs`, `crates/sfv-providers/src/capabilities.rs`, `crates/sfv-providers/src/registry.rs`
- Modify: `crates/sfv-providers/src/lib.rs`
- Test: `crates/sfv-providers/tests/registry_test.rs`

**Interfaces:**
- Consumes: `StoreId`, `UniversalOffer`, etc. from `sfv-core`.
- Produces: `StoreAdapter` trait, `CapabilityRegistry`, store capability status enum (`Supported`, `Unsupported`, `NotConfigured`, `AuthRequired`, `UserActionRequired`, `SubscriptionRequired`, `TemporarilyUnavailable`, `VerificationRequired`, `Experimental`).

- [ ] **Step 1: Write test for capability registry and status check**

```rust
#[test]
fn test_store_capabilities() {
    let registry = StoreCapabilityRegistry::new();
    assert_eq!(registry.get_capability(StoreId::Steam, Capability::AutoClaim), CapabilityStatus::Unsupported);
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p sfv-providers --test registry_test`
Expected: FAIL

- [ ] **Step 3: Implement traits and capability registry in `crates/sfv-providers/`**

Implement `StoreAdapter` trait, capabilities, and static registry.

- [ ] **Step 4: Run test to verify success**

Run: `cargo test -p sfv-providers --test registry_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-providers/src/ crates/sfv-providers/tests/registry_test.rs
git commit -m "crates/sfv-providers: implement store adapter traits and capability registry"
```

---

### Task 5: Claim Engine Refactoring and Capability-Driven Enforcement in `sfv-claims`

**Files:**
- Create: `crates/sfv-claims/src/engine.rs`
- Modify: `crates/sfv-claims/src/lib.rs`, existing claim handlers.
- Test: `crates/sfv-claims/tests/claim_engine_test.rs`

**Interfaces:**
- Consumes: `StoreAdapter`, `CapabilityRegistry` from `sfv-providers`.
- Produces: Refactored claim decision pipeline enforcing capability checks, price verification, dependency checks, and strict Steam auto-claim restrictions (`AUTO_CLAIM_UNSUPPORTED`).

- [ ] **Step 1: Write failing test for blocked unauthorized Steam auto-claim**

```rust
#[tokio::test]
async fn test_steam_autoclaim_blocked() {
    let engine = UniversalClaimEngine::new();
    let result = engine.evaluate_and_claim(StoreId::Steam, OfferId::new("steam-offer-1")).await;
    assert!(result.is_err());
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p sfv-claims --test claim_engine_test`
Expected: FAIL

- [ ] **Step 3: Implement claim engine logic in `crates/sfv-claims/src/engine.rs`**

Implement pipeline adhering strictly to security invariants.

- [ ] **Step 4: Run test to verify success**

Run: `cargo test -p sfv-claims --test claim_engine_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-claims/src/ crates/sfv-claims/tests/claim_engine_test.rs
git commit -m "feat(sfv-claims): refactor claim engine with capability-driven security checks"
```

---

### Task 6: Existing Steam Adapter Migration and Workspace Integration

**Files:**
- Modify: `crates/sfv-providers/src/stores/steam/`, `apps/desktop/src-tauri/`, `apps/cli/`
- Test: Workspace-wide test suite (`cargo test --workspace`)

**Interfaces:**
- Consumes: New traits and universal data model across CLI and Tauri desktop app.
- Produces: Fully migrated Steam integration acting as the reference store adapter, with all workspace tests passing.

- [ ] **Step 1: Migrate Steam adapter to new `StoreAdapter` trait**

Update Steam provider implementation to fit `StoreAdapter` and register in `StoreCapabilityRegistry`.

- [ ] **Step 2: Run full workspace test suite**

Run: `cargo test --workspace`
Expected: All tests pass (including existing and new universal tests).

- [ ] **Step 3: Run linter and typecheck checks**

Run:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
pnpm --dir apps/desktop lint
pnpm --dir apps/desktop typecheck
```
Expected: Zero warnings or errors.

- [ ] **Step 4: Commit**

```bash
git add .
git commit -m "feat: migrate Steam adapter to universal architecture and pass workspace tests"
```
