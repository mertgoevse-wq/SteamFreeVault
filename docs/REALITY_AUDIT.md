# PROJECT AURORA — REALITY AUDIT

**Audit Start**: 2026-12-17T21:31:19Z  
**Audited Commit**: `cc121f8b828134bb57a49f7e2092c154ea12a5db`  
**Auditor**: Independent Lead Software Engineer  
**Audit Type**: Security Review, Code Evidence Verification, Production Readiness Assessment

## Executive Summary

This audit verifies claims made in `PROJECT_STATUS.md` against actual codebase implementation, with focus on security regressions, missing integrations, and false completion claims.

**Status**: CRITICAL ISSUES IDENTIFIED — Production claims do not match code evidence.

## Verified Critical Findings

### P0-01: VERSION MISMATCH — VERIFIED ✓

**Claim**: Version 2.0.0, branded as "Project Aurora"

**Evidence**:
- `PROJECT_STATUS.md:1`: Claims "v2.0.0"
- `Cargo.toml:17`: Actual version `1.0.0`
- `apps/desktop/src-tauri/tauri.conf.json:4`: Actual version `1.0.0`
- `apps/desktop/src-tauri/tauri.conf.json:3`: Product name still "SteamFreeVault"

**Impact**: Documentation-code divergence, false version advertising

**Status**: CONFIRMED — Requires immediate correction

---

### P0-02: MISSING MULTI-STORE INTEGRATION — VERIFIED ✓

**Claim**: "Full adapters for Steam, Epic Games Store, GOG, Amazon Prime Gaming, itch.io, and IndieGala registered in `sfv-providers`"

**Code Evidence**:

File: `crates/sfv-providers/src/lib.rs`
```rust
pub use epic::EpicStoreAdapter;
pub use gog::GogStoreAdapter;
pub use amazon::AmazonGamingAdapter;
pub use itch::ItchIoAdapter;
pub use indiegala::IndieGalaAdapter;
```
✓ Modules exist and are exported

File: `apps/desktop/src-tauri/src/state.rs:65`
```rust
let providers: Vec<Arc<dyn OfferProvider>> = vec![gp, steam, itad, feeds];
```
✗ **ONLY 4 providers registered in production**

**Missing from production registry**:
- EpicStoreAdapter
- GogStoreAdapter
- AmazonGamingAdapter
- ItchIoAdapter
- IndieGalaAdapter

**Impact**: 
- Adapters exist but are not used
- Desktop app cannot discover offers from Epic, GOG, Amazon, itch.io, IndieGala
- CLI and Scheduler also affected (they use the same `build_registry()` pattern)
- Multi-store discovery is non-functional

**Status**: CONFIRMED CRITICAL — Feature claimed as complete is not integrated

---

### P0-03: PRICE SAFETY VIOLATIONS — VERIFIED ✓

**Claim**: All adapters use safe price handling without defaulting to 0

**Evidence**: ALL 5 new store adapters have critical price safety issues

#### GOG Adapter (`crates/sfv-providers/src/gog.rs`)
- **Lines 57-61**: `unwrap_or(0)` on `final_price` parsing
  ```rust
  let final_price: u32 = price_obj
      .get("final")
      .and_then(|v| v.as_str())
      .and_then(|s| s.parse().ok())
      .unwrap_or(0); // ← UNSAFE: defaults to 0 on parse failure
  ```
- **Lines 63-67**: `unwrap_or(final_price)` on `base_price` parsing
  ```rust
  let base_price: u32 = price_obj
      .get("base")
      .and_then(|v| v.as_str())
      .and_then(|s| s.parse().ok())
      .unwrap_or(final_price); // ← UNSAFE: falls back to potentially-zero final_price
  ```
- **Impact**: If GOG API changes price format, prices default to 0, misclassifying paid games as free

#### itch.io Adapter (`crates/sfv-providers/src/itch.rs`)
- **Lines 65-66**: Hardcoded zero prices
  ```rust
  original_price_cents: 0,
  current_price_cents: 0,
  ```
- **Impact**: No price data parsed from API, assumes all itch.io games are free without verification

#### IndieGala Adapter (`crates/sfv-providers/src/indiegala.rs`)
- **Lines 67-68**: Hardcoded zero prices
  ```rust
  original_price_cents: 0,
  current_price_cents: 0,
  ```
- **Impact**: No price data parsed, assumes all freebies are 0 without distinguishing "verified free" vs "price unknown"

#### Amazon Gaming Adapter (`crates/sfv-providers/src/amazon.rs`)
- **Lines 69-70**: Hardcoded zero prices
  ```rust
  original_price_cents: 0,
  current_price_cents: 0,
  ```
- **Impact**: Assumes all Prime Gaming items are free without verification

#### Epic Store Adapter (`crates/sfv-providers/src/epic.rs`)
- **Lines 53-54**: `unwrap_or(0)` on price parsing
  ```rust
  let discount_price = price.get("discountPrice").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
  let original_price = price.get("originalPrice").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
  ```
- **Lines 57-59**: Filters out zero prices but can't distinguish "verified free" from "parsing failed"
  ```rust
  if current_price != 0 {
      continue;
  }
  ```
- **Impact**: Price parsing failures are silently treated as free games

**Security Risk**: 
- User could accidentally claim paid games if API responses change
- No distinction between "verified free", "price unknown", "not applicable"
- Violates principle: "Never default prices to 0 on parse failure"

**Status**: CONFIRMED CRITICAL — All 5 adapters unsafe

---

### P0-04: OFFER CLASSIFICATION (Pending Investigation)

**Next**: Verify correct distinction between FreeToKeep, FreeToPlay, Demo, Trial, etc.

---

### P0-05: HTTP CLIENT SECURITY REGRESSION — VERIFIED ✓

**Claim**: All HTTP clients use GuardedResolver for SSRF protection

**Evidence**: ALL 5 new store adapters have HTTP security regression

#### Pattern Found in All Adapters
Each adapter uses this unsafe fallback:
```rust
let client = build_http_client(15).unwrap_or_else(|_| Client::new());
```

**Files Affected**:
- `crates/sfv-providers/src/gog.rs`: Multiple instances
- `crates/sfv-providers/src/itch.rs`: Multiple instances
- `crates/sfv-providers/src/indiegala.rs`: Multiple instances
- `crates/sfv-providers/src/amazon.rs`: Multiple instances
- `crates/sfv-providers/src/epic.rs`: Multiple instances

**Security Issue**:
- `Client::new()` creates default reqwest client WITHOUT GuardedResolver
- Bypasses SSRF protection: DNS rebinding, host allowlist, HTTPS-only enforcement
- If `build_http_client()` fails (e.g., GuardedResolver init fails), adapter silently falls back to unprotected HTTP client

**Violates Security Constraint**:
> "Preserve GuardedResolver, HTTPS-only, Host-Allowlist, DNS-Rebinding-Schutz in all HTTP clients"

**Correct Pattern** (from existing adapters like `steam.rs`):
```rust
let client = build_http_client(15)?; // Propagate error, don't silently bypass security
```

**Impact**:
- SSRF vulnerability if GuardedResolver initialization fails
- Security degradation compared to existing Steam/ITAD adapters
- Violates project's security architecture

**Status**: CONFIRMED CRITICAL — Security regression in all 5 adapters

---

### P0-06: LIVE ENDPOINT VERIFICATION (Blocked on P0-02)

Cannot verify live endpoints until adapters are integrated into production pipeline.

---

### P0-07: DLC GUARDIAN (Pending Investigation)

**Next**: Verify full implementation of 6-state DLC compatibility model

---

### P0-08: UNIVERSAL GAME WALL (Pending Investigation)

**Next**: Check if `LibraryView.tsx` implements cinematic grid or still uses table

---

### P0-09: GAME CINEMA (Pending Investigation)

**Next**: Verify media player, detail pages, and 1GB LRU cache

---

### P0-10: MACOS SUPPORT (Pending Investigation)

**Next**: Check CI, bundle targets, Apple Keychain integration

---

### P0-11: GITHUB RELEASE (Pending Investigation)

**Next**: Verify existence of published release artifacts

---

### P0-12: DOCUMENTATION CONSISTENCY (Verified Partially)

`PROJECT_STATUS.md` claims completion but code evidence contradicts multiple claims.

---

## Audit Methodology

1. **Code Evidence First**: Every claim requires file path, line number, and actual code
2. **Production Path Verification**: Feature must be callable from Desktop/CLI/Scheduler
3. **Test Verification**: Tests must exist and pass
4. **No Subjective Assessment**: Only measurable, reproducible findings
5. **Security Priority**: Security regressions block all feature work

## Next Steps

1. Create `docs/PRODUCTION_TASKS.md` with prioritized work items
2. Create `docs/FEATURE_EVIDENCE_MATRIX.md` for systematic claim verification
3. Begin R01 (Security and Price Safety) immediately
4. Proceed through R02-R18 systematically

## Audit Trail

| Date | Auditor | Action |
|------|---------|--------|
| 2026-12-17T21:31 | Independent Engineer | Audit initiated, P0-01 and P0-02 verified |
