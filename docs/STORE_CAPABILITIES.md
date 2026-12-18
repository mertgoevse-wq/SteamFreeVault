# Store capabilities matrix

This matrix reflects the exact capability declarations enforced in `crates/sfv-providers/src/capabilities.rs` (`StoreCapabilityRegistry`). Any capability not explicitly registered for a store resolves to `unsupported`.

## Status definitions

| Status | Meaning |
|---|---|
| `supported` | Implemented using an official public API or validated workflow and active in the shipped build |
| `partial` | Works with documented scope limits (for example local tracking, manual JSON import, or user-configured feed endpoints) |
| `experimental` | Early implementation subject to change (none currently declared) |
| `requires_authorization` | Requires user sign-in, an API key, or a user-supplied authorized endpoint |
| `temporarily_unavailable` | Upstream service or integration currently unavailable (none currently declared) |
| `unsupported` | Not implemented or prohibited by storefront policy (for example `AUTO_CLAIM_UNSUPPORTED`) |

## Primary storefronts (11-capability matrix)

| Capability | Steam | Epic Games Store | GOG | Amazon Prime Gaming | itch.io | IndieGala |
|---|---|---|---|---|---|---|
| `offer_discovery` | `supported` | `supported` | `supported` | `requires_authorization` | `partial` | `partial` |
| `library_import` | `requires_authorization` | `partial` | `partial` | `unsupported` | `unsupported` | `unsupported` |
| `account_authentication` | `supported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `metadata` | `supported` | `partial` | `partial` | `unsupported` | `unsupported` | `unsupported` |
| `price_history` | `partial` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `wishlist` | `partial` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `assisted_claim` | `supported` | `supported` | `supported` | `unsupported` | `unsupported` | `unsupported` |
| `authorized_auto_claim` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `dlc_information` | `supported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `bundle_information` | `partial` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |
| `ownership_verification` | `requires_authorization` | `unsupported` | `unsupported` | `unsupported` | `unsupported` | `unsupported` |

## Per-store implementation notes

### Steam (`StoreId::Steam`)

- `offer_discovery` (`supported`): Steam store featured specials and `appdetails` verification.
- `library_import` (`requires_authorization`): Requires Steam OpenID plus user Steam Web API key (`GetOwnedGames`).
- `account_authentication` (`supported`): Official Steam OpenID 2.0 loopback verification (`127.0.0.1`).
- `metadata` (`supported`): Steam store `appdetails` JSON metadata.
- `price_history` (`partial`): Local price observations plus optional user IsThereAnyDeal API key.
- `wishlist` (`partial`): Local Aurora wishlist tracking; direct Steam wishlist sync requires a public profile.
- `assisted_claim` (`supported`): Guided browser claim with `sfv_core::url_guard` validation.
- `authorized_auto_claim` (`unsupported`): `AUTO_CLAIM_UNSUPPORTED`: Valve provides no authorized public claim API.
- `dlc_information` (`supported`): `fullgame` base-app extraction via Steam `appdetails`.
- `bundle_information` (`partial`): Manual or authorized bundle analysis in Aurora Bundle Intelligence.
- `ownership_verification` (`requires_authorization`): Verified via `GetOwnedGames` when a Steam Web API key is configured.

### Epic Games Store (`StoreId::Epic`)

- `offer_discovery` (`supported`): Official Epic `freeGamesPromotions` static JSON catalog.
- `metadata` (`partial`): Title, `keyImages`, price breakdown, and active promotion window.
- `assisted_claim` (`supported`): Validated HTTPS `store.epicgames.com` page open for manual user claim.
- `authorized_auto_claim` (`unsupported`): `AUTO_CLAIM_UNSUPPORTED`: Epic provides no authorized third-party auto-claim API.
- `library_import` (`partial`): Manual or exported JSON library import via Vault Passport.

### GOG (`StoreId::Gog`)

- `offer_discovery` (`supported`): Official `catalog.gog.com` v1 catalog query with decimal price parsing.
- `metadata` (`partial`): Catalog title, cover, base/final decimal pricing, and OS tags.
- `assisted_claim` (`supported`): Validated HTTPS `gog.com` page open for manual user claim.
- `authorized_auto_claim` (`unsupported`): `AUTO_CLAIM_UNSUPPORTED`: GOG provides no authorized third-party auto-claim API.
- `library_import` (`partial`): Manual or exported JSON library import via Vault Passport.

### Amazon Prime Gaming (`StoreId::AmazonGaming`)

- `offer_discovery` (`requires_authorization`): No public unauthenticated JSON catalog; configure an authorized feed or GamerPower PC scope.
- `authorized_auto_claim` (`unsupported`): `AUTO_CLAIM_UNSUPPORTED`: no authorized third-party claim API.

### itch.io (`StoreId::ItchIo`)

- `offer_discovery` (`partial`): Requires a configured authorized JSON/RSS endpoint or GamerPower `itch` platform scope.
- `authorized_auto_claim` (`unsupported`): `AUTO_CLAIM_UNSUPPORTED`: no authorized third-party claim API.

### IndieGala (`StoreId::IndieGala`)

- `offer_discovery` (`partial`): Requires a configured authorized JSON/RSS endpoint or GamerPower PC platform scope.
- `authorized_auto_claim` (`unsupported`): `AUTO_CLAIM_UNSUPPORTED`: no authorized third-party claim API.

## Documented future extension targets

The following storefronts are defined in `StoreId` and registered in `StoreCapabilityRegistry::register_extension_targets` as `unsupported` across all 11 capabilities (`"Extension target: no direct connector shipped yet"`):

- Humble Bundle (`StoreId::HumbleBundle`)
- Fanatical (`StoreId::Fanatical`)
- Xbox (`StoreId::Xbox`)
- Microsoft Store (`StoreId::MicrosoftStore`)
- Ubisoft (`StoreId::Ubisoft`)
- EA (`StoreId::Ea`)
- Battle.net (`StoreId::BattleNet`)

No direct connectors are shipped for these targets. To propose or build one using an official public API, see [docs/ADAPTER_DEVELOPMENT.md](ADAPTER_DEVELOPMENT.md).
