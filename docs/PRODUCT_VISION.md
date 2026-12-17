# Product Vision: Project Aurora

## What SteamFreeVault is

SteamFreeVault is a desktop vault that helps a player find, track, and claim free game
offers across multiple stores, and then keeps the resulting library visible in one
place. It runs on Windows, Linux, and macOS through Tauri v2 with a shared Rust core.

The product is honest about its limits. Every capability it shows to a user is backed
by a code path that actually performs the action, or it is labelled `Unsupported`. A
store that is not integrated never appears as "Active".

## The problem it solves

Free game offers are scattered across Steam, Epic, GOG, Amazon Prime Gaming, itch.io,
IndieGala, and third-party aggregators. Users miss offers, lose track of what they
already own, and distrust tools that ask for store passwords. SteamFreeVault addresses
that with local discovery, a single library view, and a claim model that never
performs an unauthenticated purchase on the user's behalf.

## Principles

1. **Truthful capability reporting.** The `StoreCapabilityRegistry` reports what is
   implemented. Missing capability resolves to `Unsupported`, never to a silent fake.
2. **No unverified purchases.** Only an exactly-zero end price is claimable.
   `ClaimMode::AutoClaim` stays disabled (`AUTO_CLAIM_UNSUPPORTED`) until Valve and the
   other stores publish an authorized API. A browser opening is not an acquisition.
3. **Local first.** Library data, claim history, and settings live in a local SQLite
   database. Credentials live in the OS credential vault, never in logs or backups.
4. **Safe links.** Every external URL passes `sfv_core::url_guard::validate_external_url`.
   No `steam://install/`, no `steam://run/`, no unvalidated redirect.
5. **One core, many surfaces.** Desktop and CLI link the same crates. Discovery,
   classification, validation, and claim eligibility are never duplicated in a handler.
6. **Calm, legible interface.** The Aurora redesign targets a usable, professional
   desktop app across eight palettes (dark, light, midnight, forest, ember, slate,
   sand, nightshade) plus a system-following preference, with reduced-motion support.

## Audience

- Players who collect free games and want one trustworthy place to see them.
- Users who will not hand store passwords to a third-party tool.
- Developers who want a documented, testable reference for multi-store offer discovery
  without pretending to have integrations they lack.

## What "done" means for Aurora

- Every store row in the UI maps to a real adapter and a real capability status.
- The claim engine never reports an acquisition it did not perform.
- The design system is applied consistently across all screens.
- Quality gates (fmt, clippy, tests, frontend lint/typecheck/test) are green on the
  actual working tree, not only in a report.
- Documentation states evidence and open blockers separately.
