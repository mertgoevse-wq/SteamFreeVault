# DLC Guardian Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the DLC Guardian system for monitoring free DLCs, expansions, season passes, and bundle contents with robust compatibility states, base game ownership verification, store/account isolation, prioritization rules, SQLite persistence, CLI commands, Tauri IPC, and the DLC Guardian UI.

**Architecture:** Shared business logic in `crates/sfv-core` (DLC compatibility evaluation, states, models), `crates/sfv-storage` (SQLite storage for DLC status and cache), `crates/sfv-claims` (claim prioritization and dependency validation), Tauri commands, CLI commands, and React UI in `apps/desktop`.

**Tech Stack:** Rust, SQLite, Tauri 2, React, TypeScript, Tailwind/CSS.

**Spec:** Prompt instructions for Wave F (DLC Guardian) in Project Aurora.

## Global Constraints

- Never duplicate classification, validation, or claim eligibility rules across Tauri or CLI.
- `ClaimMode::AutoClaim` stays disabled (`AUTO_CLAIM_UNSUPPORTED`).
- All external URLs pass `sfv_core::url_guard::validate_external_url`.
- TDD required: write failing test first, watch it fail, implement minimal code to pass, verify green.

## Review Focus

1. Base game missing: DLC claims must be blocked or marked `BaseGameRequired` when required base game is unowned.
2. Simultaneous free offer prioritization: When main game and DLC are both free, main game is prioritized first; DLC is processed only after ownership verification.
3. Cross-store confusion: Store boundaries must be strictly validated so DLCs are never matched to wrong-store base games.
4. Region & edition matching: Regional availability and bundle contents correctly evaluated.
5. Storage persistence: DLC compatibility states persisted and correctly surfaced in Tauri IPC and CLI.

---

### Task 1: Core DLC Compatibility Models & Evaluation Logic in `sfv-core`

**Files:**
- Create: `crates/sfv-core/src/dlc.rs`
- Modify: `crates/sfv-core/src/lib.rs`
- Test: `crates/sfv-core/tests/dlc_compatibility_test.rs`

**Interfaces:**
- Consumes: `Offer`, `OwnershipStatus`, `StoreId`
- Produces: `DlcCompatibilityState` enum (`Compatible`, `AlreadyOwned`, `BaseGameRequired`, `FreeDLCAvailable`, `UnknownCompatibility`, `VerificationRequired`), `evaluate_dlc_compatibility` function.

- [ ] **Step 1: Write the failing test for DLC compatibility evaluation**

```rust
use sfv_core::{StoreId, Offer, OfferCategory, LicenseType};
use sfv_core::dlc::{DlcCompatibilityState, evaluate_dlc_compatibility};
use std::collections::HashSet;

#[test]
fn evaluates_base_game_required_when_base_unowned() {
    let mut offer = Offer::default();
    offer.category = OfferCategory::FreeDlc;
    offer.required_base_app_id = Some(730);
    offer.store_id = StoreId::Steam;

    let owned_games = HashSet::new();
    let state = evaluate_dlc_compatibility(&offer, &owned_games);
    assert_eq!(state, DlcCompatibilityState::BaseGameRequired);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test dlc_compatibility_test`
Expected: FAIL with `evaluate_dlc_compatibility` not found or unresolved.

- [ ] **Step 3: Implement `DlcCompatibilityState` and `evaluate_dlc_compatibility` in `crates/sfv-core/src/dlc.rs` and export in `crates/sfv-core/src/lib.rs`**

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --test dlc_compatibility_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-core/src/dlc.rs crates/sfv-core/src/lib.rs crates/sfv-core/tests/dlc_compatibility_test.rs
git commit -m "feat(core): add dlc compatibility evaluation and states"
```

---

### Task 2: Storage & Migration Support for DLC Guardian in `sfv-storage`

**Files:**
- Modify: `crates/sfv-storage/src/migrations.rs`
- Modify: `crates/sfv-storage/src/lib.rs`
- Test: `crates/sfv-storage/tests/storage_tests.rs`

**Interfaces:**
- Consumes: `DlcCompatibilityState` from `sfv-core`
- Produces: SQLite table / persistence methods for DLC status and compatibility cache.

- [ ] **Step 1: Write the failing test for DLC state persistence**

```rust
#[test]
fn persists_and_retrieves_dlc_guardian_states() {
    // test database operations for storing DLC compatibility state
}
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement migration and storage support in `crates/sfv-storage`**

- [ ] **Step 4: Run test to verify it passes**

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-storage/src/migrations.rs crates/sfv-storage/src/lib.rs crates/sfv-storage/tests/storage_tests.rs
git commit -m "crates/sfv-storage: add dlc guardian persistence and migration"
```

---

### Task 3: Claim Safety & Prioritization Integration in `sfv-claims`

**Files:**
- Modify: `crates/sfv-claims/src/safety.rs`
- Modify: `crates/sfv-claims/src/engine.rs`
- Test: `crates/sfv-claims/tests/claim_safety_tests.rs`

**Interfaces:**
- Consumes: `evaluate_dlc_compatibility` from `sfv-core`
- Produces: Claim prioritization ensuring base game is claimed/verified before DLC when both are free, preventing cross-store confusion.

- [ ] **Step 1: Write the failing test for DLC claim prioritization and base game dependency**

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement claim safety rule integration in `sfv-claims`**

- [ ] **Step 4: Run test to verify it passes**

- [ ] **Step 5: Commit**

```bash
git add crates/sfv-claims/src/safety.rs crates/sfv-claims/src/engine.rs crates/sfv-claims/tests/claim_safety_tests.rs
git commit -m "feat(claims): enforce dlc base game requirements and prioritization"
```

---

### Task 4: CLI Commands & Tauri IPC for DLC Guardian

**Files:**
- Modify: `crates/cli/src/commands.rs`
- Modify: `apps/desktop/src-tauri/src/lib.rs` (or equivalent Tauri commands file)
- Test: `crates/cli/tests/cli_tests.rs`

**Interfaces:**
- Consumes: DLC storage and compatibility evaluation
- Produces: `sfv dlc guardian` CLI command and Tauri IPC commands (`get_dlc_guardian_status`, `check_dlc_compatibility`).

- [ ] **Step 1: Write failing CLI and IPC test**
- [ ] **Step 2: Verify failure**
- [ ] **Step 3: Implement CLI and Tauri IPC commands**
- [ ] **Step 4: Verify pass**
- [ ] **Step 5: Commit**

```bash
git add crates/cli/src/commands.rs apps/desktop/src-tauri/src/lib.rs crates/cli/tests/cli_tests.rs
git commit -m "feat(cli, tauri): add dlc guardian commands and IPC endpoints"
```

---

### Task 5: DLC Guardian UI View in Desktop App

**Files:**
- Modify: `apps/desktop/src/views/DlcsView.tsx`
- Modify: `apps/desktop/src/types/vault.ts`
- Test: `apps/desktop/test/dlcs.test.ts` (or equivalent Vitest file)

**Interfaces:**
- Consumes: Tauri IPC commands for DLC Guardian status
- Produces: Interactive DLC Guardian UI with state badges (Compatible, Already Owned, BaseGameRequired, etc.), base game linkage, and filters.

- [ ] **Step 1: Write failing frontend test for DLC Guardian UI**
- [ ] **Step 2: Verify failure**
- [ ] **Step 3: Implement DLC Guardian View enhancements**
- [ ] **Step 4: Verify pass and run all tests**
- [ ] **Step 5: Commit**

```bash
git add apps/desktop/src/views/DlcsView.tsx apps/desktop/src/types/vault.ts
git commit -m "feat(ui): implement dlc guardian view with compatibility states and filters"
```
