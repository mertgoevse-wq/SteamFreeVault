# Wave E: Real Multi-Store Discovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement real multi-store discovery adapters (Epic Games, GOG, Amazon, itch.io, IndieGala) in `crates/sfv-providers` and wire them into the Vault Radar and Tauri desktop UI.

**Architecture:** Each store adapter implements `StoreAdapter` from `sfv-providers::traits`, fetching live public promotional/giveaway endpoints via authenticated or rate-limited HTTP clients with strict URL and SSRF guards, mapping raw items to `UniversalOffer` and `Offer` models.

**Tech Stack:** Rust (Tokio, Reqwest, Serde), Tauri v2, TypeScript/React frontend.

**Spec:** Project Aurora Phase II Mission Briefing (Wave E).

## Global Constraints
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` must pass cleanly.
- Frontend checks: `pnpm --dir apps/desktop lint`, `typecheck`, `test`.
- No automatic store license claim API for Steam (`ClaimMode::AutoClaim` stays disabled).
- Strict URL validation via `sfv_core::url_guard::validate_external_url`.

## Review Focus
1. **SSRF / DNS Rebinding protection:** All external store endpoints must pass `sfv_core::url_guard` feed screening.
2. **Robust Payload Parsing:** Malformed JSON or changed API schemas from third-party stores must not panic the scanner.
3. **Rate Limiting & Retries:** Store discovery requests must respect retry headers and backoff policies.
4. **Platform Scope Filtering:** Adapters must correctly respect user-configured platform scopes.
5. **UI Resiliency:** Loading skeletons and error toasts must handle offline store adapter states gracefully.

---

### Task 1: Epic Games Store Live Discovery Adapter

**Files:**
- Create/Modify: `crates/sfv-providers/src/epic.rs`
- Test: `crates/sfv-providers/tests/provider_tests.rs`

**Interfaces:**
- Consumes: `sfv_core::url_guard::validate_external_url`, `crate::http::get_with_retry`
- Produces: `EpicStoreAdapter::discover_offers(&self, region: &str) -> Result<Vec<UniversalOffer>, ProviderError>`

- [ ] **Step 1: Write the failing test for Epic Store discovery parsing**
```rust
#[test]
fn parses_epic_free_games_payload() {
    let adapter = EpicStoreAdapter::new();
    // Test parsing sample Epic free games JSON payload into UniversalOffer
}
```
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement `discover_offers` in `crates/sfv-providers/src/epic.rs` fetching `https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions`**
- [ ] **Step 4: Run test to verify it passes**
- [ ] **Step 5: Commit**

### Task 2: GOG Live Discovery Adapter

**Files:**
- Create/Modify: `crates/sfv-providers/src/gog.rs`
- Test: `crates/sfv-providers/tests/provider_tests.rs`

**Interfaces:**
- Consumes: `crate::http::get_with_retry`
- Produces: `GogStoreAdapter::discover_offers(&self, region: &str) -> Result<Vec<UniversalOffer>, ProviderError>`

- [ ] **Step 1: Write failing test for GOG discovery**
- [ ] **Step 2: Implement GOG store feed/API parsing in `crates/sfv-providers/src/gog.rs`**
- [ ] **Step 3: Run test and verify pass**
- [ ] **Step 4: Commit**

### Task 3: Itch.io, Amazon, and IndieGala Discovery Adapters

**Files:**
- Modify: `crates/sfv-providers/src/itch.rs`, `crates/sfv-providers/src/amazon.rs`, `crates/sfv-providers/src/indiegala.rs`
- Test: `crates/sfv-providers/tests/provider_tests.rs`

**Interfaces:**
- Produces: Live discovery for Itch, Amazon, IndieGala via feeds/RSS/API.

- [ ] **Step 1: Implement discovery for Itch, Amazon, and IndieGala**
- [ ] **Step 2: Add integration tests in `provider_tests.rs`**
- [ ] **Step 3: Run cargo test --workspace**
- [ ] **Step 4: Commit**

### Task 4: Tauri Integration and Frontend Vault Radar Updates

**Files:**
- Modify: `apps/desktop/src/` (Vault Radar components and stores)
- Test: `pnpm --dir apps/desktop test`

**Interfaces:**
- Consumes: Backend provider discovery commands via Tauri IPC.

- [ ] **Step 1: Update frontend store radar to display live multi-store offers**
- [ ] **Step 2: Run frontend tests, typecheck, and lint**
- [ ] **Step 3: Commit**
