---
name: unslop-code
description: Prevent and remove structural AI coding slop in Rust and TypeScript across SteamFreeVault.
license: MIT
metadata:
  upstream:
    - boudra/unslop@662ece848dcadf94c4dd0b7d59bbab4ad1fb3950 (MIT)
    - nattergabriel/unslop@d3af98136e7d48dbaf0e14b69bd966f06c8f07c1 (MIT)
    - LeonardNJU/code-humanizer@8ffe07b2f1301f4285c9ccaed387bd203ff6ef4c (MIT)
---

# SteamFreeVault code quality rules

Adapted from `boudra/unslop` (MIT), `nattergabriel/unslop` (MIT), and `LeonardNJU/code-humanizer` (MIT).

## Rules applied before and after writing code

1. Write tests against the specification first before writing production implementations.
2. Search existing workspace crates before adding any helper or module; reuse instead of duplicating.
3. No speculative single-implementation traits, factories, or `_v2` parallel copies. Define a trait only where multiple concrete implementations exist (`OfferProvider`, `ClaimProvider`, `SecretStore`).
4. In Rust: forbid `unsafe`, avoid `unwrap()`/`expect()` in production paths, model domain errors with typed `thiserror` enums, and never discard errors with `let _ =` unless explicitly documented (for example closing a dropped channel).
5. In TypeScript: enforce `strict: true`, zero `any`, zero `as unknown as` escapes, and zero `ts-ignore`.
6. Never use catch-all `utils.rs` or `helpers.ts` modules. Name modules for what they own (`url_guard.rs`, `classify.rs`, `vault.rs`).
7. Keep comments brief (1 to 2 lines) stating invariants, constraints, or protocol details the code cannot express. Never add decorative banners or line-by-line narration.
8. Never log session cookies, API keys, OpenID signatures, or secrets.
