# Store adapter development guide

Project Aurora compiles all storefront adapters statically inside `crates/sfv-providers`. The application does not load runtime plugins, external scripts, or dynamic shared libraries. Adding a new storefront integration means implementing `StoreAdapter`, `OfferProvider`, and `StoreCapabilityRegistry` entries in Rust with full unit and wiremock test coverage.

## Core architectural rules

Before writing any adapter code, verify that the target storefront meets these non-negotiable rules:

1. Use only official public JSON/RSS APIs or user-authorized feeds. HTML scraping, headless browser automation, and CAPTCHA bypassing are prohibited.
2. Never ask for, read, or store storefront passwords, TOTP tokens, or browser session cookies (`steamLoginSecure`, `sessionid`, or equivalents).
3. Keep `Capability::AuthorizedAutoClaim` set to `CapabilityStatus::Unsupported` (`AUTO_CLAIM_UNSUPPORTED`) unless the storefront publishes an official, documented third-party claiming API.
4. Never fabricate prices or savings. Parse monetary values with `PriceStatus` in exact integer minor units (`crates/sfv-core/src/price.rs`).

## Step 1: Register the store and capabilities

1. Add or verify the `StoreId` variant in `crates/sfv-core/src/universal_ids.rs`.
2. Register every applicable `Capability` status in `StoreCapabilityRegistry` (`crates/sfv-providers/src/capabilities.rs`). Any capability not explicitly registered defaults to `CapabilityStatus::Unsupported` via `StoreCapabilityRegistry::get_capability`.
3. Keep capability notes truthful and specific. If a storefront has no public unauthenticated catalog (like `StoreId::AmazonGaming`), mark `OfferDiscovery` as `CapabilityStatus::RequiresAuthorization` rather than `Supported`.

## Step 2: Allowlist outbound hosts

If the adapter contacts a new official storefront API host, add that exact hostname to `ALLOWED_HTTPS_HOSTS` in `crates/sfv-core/src/url_guard.rs` and add unit tests in `url_guard::tests` proving that both valid URLs pass and spoofed subdomains, `http://`, embedded credentials, and path traversal segments are rejected.

## Step 3: Build an SSRF-hardened HTTP client

Production requests must never use a raw `reqwest::Client`. Use the helpers in `crates/sfv-providers/src/http.rs`:

- `build_store_http_client(timeout_secs)` configures `GuardedResolver` (blocking private, loopback, link-local, CGNAT, and non-global IPv6 addresses after DNS resolution), `https_only(true)`, `no_proxy()`, and a 5-hop redirect policy that re-validates every hop against `validate_external_url`.
- `build_client_for_endpoint(base_url, timeout_secs)` selects `build_store_http_client` in production and permits `http://127.0.0.1` / `http://localhost` only when a test explicitly injects a mock `base_url` via `with_base_url(...)`.
- `get_text_bounded(&client, &url, api_key_header, max_retries)` enforces exponential backoff on 5xx/connect/timeout errors, respects `429 Retry-After`, and caps the response body at `MAX_HTTP_BODY_BYTES` (4 MiB).

See `crates/sfv-providers/src/epic.rs` (`EpicStoreAdapter`) and `crates/sfv-providers/src/gog.rs` (`GogStoreAdapter`) for reference implementations.

## Step 4: Parse prices safely with PriceStatus

Never convert prices through `f32` or `f64`, and never default a missing price to `0`.

Use `sfv_core::price::parse_price_minor_units` or `PriceStatus::known_minor`:

```rust
use sfv_core::price::{parse_price_minor_units, PriceStatus};

let current = parse_price_minor_units(Some("0.00"), "USD", 2, true);
assert!(current.is_verified_free());

let missing = parse_price_minor_units(None, "USD", 2, true);
assert_eq!(missing, PriceStatus::Unknown);
assert!(!missing.is_verified_free());
```

`PriceStatus::is_verified_free()` returns `true` only when `amount_minor == 0`, `currency` is non-empty, and `verified == true`. Compute savings exclusively through `verifiable_savings_minor(&original, &current)`, which returns `None` if currencies differ, either price is unknown/invalid, or the current price is unverified.

## Step 5: Implement StoreAdapter and OfferProvider

Implement both traits from `crates/sfv-providers/src/traits.rs`:

```rust
#[async_trait]
pub trait StoreAdapter: Send + Sync {
    fn store_id(&self) -> StoreId;
    fn display_name(&self) -> &'static str;
    fn capability_status(&self, capability: Capability) -> CapabilityStatus;

    async fn discover_offers(&self, region: &str) -> Result<Vec<UniversalOffer>, ProviderError>;
    async fn import_library(
        &self,
        account_id: &AccountId,
    ) -> Result<Vec<UniversalEntitlement>, ProviderError>;
    async fn execute_claim(
        &self,
        offer_id: &OfferId,
        mode: ClaimMode,
    ) -> Result<ClaimResult, ProviderError>;
}
```

- For unsupported methods (such as `import_library` when no authorized library API exists), return `Err(ProviderError::Unsupported { store_id, capability })`.
- In `execute_claim`, reject `ClaimMode::AutoClaim` unless `AuthorizedAutoClaim` is officially supported. For `ClaimMode::AssistedClaim`, validate the claim URL through `validate_external_url` before returning a result.
- Implement `OfferProvider` (`id`, `display_name`, `requires_api_key`, `is_configured`, `rate_limit_note`, `fetch_offers`, `health_check`) so the adapter plugs cleanly into `ProviderRegistry`.

## Step 6: Wire into ProviderRegistry and Store Doctor

1. Instantiate the adapter in `ProviderRegistry::build_shared` (`crates/sfv-providers/src/registry.rs`) so the desktop app, headless CLI, and scheduler share the exact same provider list.
2. Map the provider ID to its `StoreId` in `map_provider_store_id` (`crates/sfv-providers/src/registry.rs`) so `store_doctor_report` attaches the adapter's 11-capability matrix automatically.

## Step 7: Write tests first

Follow TDD and add deterministic tests using `wiremock` (never live network calls in unit tests):

- Valid payload parsing (free-to-keep vs paid vs unknown price)
- Malformed JSON and missing currency handling (`PriceStatus::Unknown` / `PriceStatus::Invalid`)
- Oversized payload rejection (`ProviderError::ResponseTooLarge`)
- HTTP 429 rate-limit handling (`ProviderError::RateLimited`)
- `ClaimMode::AutoClaim` rejection (`AUTO_CLAIM_UNSUPPORTED`)
- `validate_external_url` screening of generated store links

Run `cargo test --locked -p sfv-providers` and `cargo clippy --locked --workspace --all-targets -- -D warnings` before opening a pull request.
