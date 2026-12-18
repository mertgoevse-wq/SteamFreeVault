# Frequently asked questions

## Why does Aurora not auto-claim free games for me?

`AuthorizedAutoClaim` is permanently `Unsupported` (`AUTO_CLAIM_UNSUPPORTED`) across Steam, Epic Games Store, GOG, Amazon Prime Gaming, itch.io, and IndieGala (`crates/sfv-providers/src/capabilities.rs`).

None of those storefronts provide an authorized public third-party claiming API. Implementing silent auto-claim would require harvesting browser session cookies (`steamLoginSecure`, `sessionid`), bypassing anti-bot protections, or automating private checkout endpoints, all of which put user accounts at risk and violate storefront terms.

Instead, Aurora provides Assisted Claim: it verifies offer eligibility and zero-price status, screens the destination URL through `sfv_core::url_guard::validate_external_url`, and opens the official storefront page in your own browser so you complete the claim yourself.

## Is Project Aurora free? Is there a paywall or pro tier?

Project Aurora (`SteamFreeVault`) is free and open-source software released under the MIT License (`LICENSE`). There is no paywall, subscription, license key, feature gate, or paid cloud tier.

## Does Aurora require an account or cloud sync?

No. Aurora is local-first. Your database (`steamfreevault.db`), settings, backlog, collections, journal, and claim history stay on your machine. You only connect optional third-party credentials (such as Steam OpenID, a Steam Web API key, or an IsThereAnyDeal API key) if you want those specific integrations.

## Do the "original price" and "savings" figures mean my library has resale value?

No. Original retail prices and verifiable savings displayed in Aurora are informational reference figures derived from storefront pricing at the time an offer was observed. Digital game licenses claimed on Steam, Epic Games Store, GOG, or other PC storefronts are non-transferable under storefront terms and have no cash or resale value.

## Why does owning a game on Epic or GOG not clear a Steam DLC warning?

Digital licenses are store-scoped. In GameDNA (`crates/sfv-core/src/gamedna.rs`), `cross_store_license_compatible` is `true` only when both products belong to the same `StoreId`. A Steam DLC requires the matching base game on Steam, even if you already own the same title on Epic Games Store or GOG.

## Why is the CLI binary named `steamfreevault` while the desktop window says "Project Aurora"?

Project Aurora is the 2.0 multi-store evolution of SteamFreeVault. To preserve backward compatibility for existing users, automation scripts, OS data directories (`com.steamfreevault.app`), and keyring entries (`SteamFreeVault`), the CLI binary remains `steamfreevault` and the desktop binary remains `steamfreevault-desktop`.

## Does Aurora scrape HTML pages or contact SteamDB in the background?

No. Production adapters use only official JSON/RSS APIs and user-configured HTTPS feeds through `build_store_http_client` and `build_feed_client` (`crates/sfv-providers/src/http.rs`). Reference links such as SteamDB (`steamdb.info`) are never polled or scraped in the background and open only when you click them.

## Are my API keys included when I run `steamfreevault backup`?

No. API keys and account tokens are stored in your OS credential vault (`OsKeyringVault`) or process environment (`HeadlessEnvVault`), never in `steamfreevault.db`. Database backups and JSON/CSV exports exclude credentials by design.
