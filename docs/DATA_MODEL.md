# Data model and storage architecture

Project Aurora stores all local application state in a single bundled SQLite database (`steamfreevault.db`) managed by `crates/sfv-storage`.

## SQLite engine and pragmas

`VaultStore::open` (`crates/sfv-storage/src/store.rs`) links bundled SQLite via `rusqlite` (`0.44`, features `bundled`, `backup`, `chrono`) and applies three pragmas on every file-backed connection:

- `PRAGMA journal_mode = WAL` for crash-safe concurrent reads between desktop UI queries and scan updates
- `PRAGMA foreign_keys = ON` for referential integrity across profiles, accounts, entitlements, and GameDNA edges
- `PRAGMA busy_timeout = 5000` (5 seconds) to handle short lock contention cleanly

All SQL statements use parameterized `rusqlite::params!` bindings. Raw string interpolation of user input is prohibited.

## Migration ledger and pre-migration backups

Migrations are embedded at compile time and applied sequentially inside a single transaction by `apply_migrations` (`crates/sfv-storage/src/migrations.rs`). Applied versions are tracked in `schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL)`.

Before applying pending migrations to an existing non-empty database file, `apply_migrations`:

1. Runs `PRAGMA integrity_check` and `PRAGMA foreign_key_check` on the current database.
2. Creates a verified online backup snapshot next to the database (`<db_path>.pre-migration-<timestamp>-<pid>.bak`) using SQLite's online backup API (`backup_connection`) and validates the backup's integrity and foreign keys.
3. Applies every pending migration inside the transaction, records each version in `schema_migrations`, re-runs `PRAGMA integrity_check` and `PRAGMA foreign_key_check`, and commits.

| Version | Migration file | Scope |
|---|---|---|
| `1` | `0001_init.sql` | Core offers, sources, claim queue/history, Steam owned library cache, provider state, notifications, settings, auth state, scheduler metadata |
| `20261216000001` | `20261216000001_universal_vault.sql` | Multi-store accounts, universal products, universal entitlements, store capability cache, and Steam backfill |
| `20261216000002` | `20261216000002_remove_synthetic_account.sql` | Removes unreferenced synthetic `steam-legacy-account` rows without cascading away independently imported entitlements |
| `20261217000001` | `20261217000001_dlc_guardian.sql` | DLC base-game compatibility checks (`dlc_guardian_status`) |
| `20261218000001` | `20261218000001_aurora_platform.sql` | Profiles, per-profile store accounts, GameDNA graph, claim evidence history, bundles, price observations, hardware profiles, backlog, collections, saved filters, journal, deal preferences, notification center, reversible actions, and media cache index |

## Schema groups

### Core offer and claim tables (`0001_init.sql`, `20261217000001_dlc_guardian.sql`)

- `offers`: discovered promotions keyed by `id` with unique `dedup_key`, optional Steam IDs, pricing in integer cents, verification status, and expiration timestamps. Indexed on `category`, `status`, `steam_app_id`, and `expires_at`.
- `offer_sources`: maps each `offer_id` (foreign key `ON DELETE CASCADE`) to the providers that observed it.
- `claim_queue`: active assisted-claim queue referencing `offers(id) ON DELETE CASCADE`, with `is_simulated` separating dry-run tests from real queue entries.
- `claim_history`: append-only record of claim outcomes indexed by `recorded_at`.
- `dlc_guardian_status`: per-offer DLC compatibility verdict referencing `offers(id) ON DELETE CASCADE`, recording `required_base_product_id` and `base_game_owned`.
- `owned_library_cache`, `provider_state`, `notification_log`, `app_settings`, `auth_state`, `scheduler_meta`: operational state for Steam ownership sync, provider health, notification deduplication, JSON settings, auth snapshot, and scheduler intervals.

### Universal vault and account isolation (`20261216000001_universal_vault.sql`, `20261218000001_aurora_platform.sql`)

Aurora isolates multi-user and multi-account data through explicit foreign-key hierarchies:

- `aurora_profiles`: top-level local user profiles (`id`, `name`, `share_collections_readonly`).
- `universal_accounts`: store-scoped accounts (`store_id`, `account_name`, `is_authenticated`, `is_primary`).
- `store_account_profiles`: links each `account_id` (`REFERENCES universal_accounts(id) ON DELETE CASCADE`) to a single `profile_id` (`REFERENCES aurora_profiles(id) ON DELETE CASCADE`), storing `display_label`, `account_group`, `auth_state`, `last_synced_at`, `import_source`, and `missing_permissions`.
- `universal_entitlements`: binds each owned license to both `account_id` (`REFERENCES universal_accounts(id) ON DELETE CASCADE`) and `product_id` (`REFERENCES universal_products(id) ON DELETE CASCADE`) with `UNIQUE(store_id, account_id, id)`.
- Profile-scoped tables: `backlog_entries`, `collections`, `collection_items`, `saved_filters`, `game_journal_entries`, `deal_agent_preferences`, and `hardware_profiles` all reference `aurora_profiles(id) ON DELETE CASCADE`. Deleting a profile removes its scoped state without leaking across other profiles.

No API keys, passwords, or OAuth/session tokens are stored in any SQLite table. Credentials live exclusively in `OsKeyringVault` or `HeadlessEnvVault` (`crates/sfv-auth/src/vault.rs`).

### GameDNA identity graph (`crates/sfv-core/src/gamedna.rs`, `20261218000001_aurora_platform.sql`)

GameDNA separates store-independent game identity from store-specific licenses:

- `canonical_games`: store-independent game record (`canonical_title`, `normalized_title`, release date, genres, platforms, requirements, `linux_compat`, artwork URLs, `metadata_source`).
- `game_editions`: store-specific edition tiers (`standard`, etc.) referencing `canonical_games(id) ON DELETE CASCADE`.
- `store_products`: maps `(store_id, store_product_id)` to optional `canonical_game_id` (`ON DELETE SET NULL`) and `edition_id` (`ON DELETE SET NULL`), storing `match_confidence`, `matching_signals_json`, and `manual_override`.
- `gamedna_relations`: directed edges (`from_game_id REFERENCES canonical_games(id) ON DELETE CASCADE`, `to_id`, `relation_type`, `confidence`, `source`, `is_manual_override`, `override_note`).

Supported `GameDnaRelationType` values in `crates/sfv-core/src/gamedna.rs`: `same_game`, `alternative_edition`, `remaster`, `remake`, `sequel`, `prequel`, `dlc_of`, `included_in_bundle`, `soundtrack_of`, `demo_of`, `requires_base_game`.

Matching invariants enforced by `evaluate_game_match`:

1. Title matching alone can never reach `Confirmed` or `HighConfidence`; it caps at `PossibleMatch` and is never auto-merged.
2. `Confirmed` requires an authorized `ExternalIdMatch` plus title match with zero metadata conflicts.
3. `HighConfidence` requires title match plus at least two corroborating metadata signals (`DeveloperMatch`, `PublisherMatch`, `ReleaseYearMatch`) with zero conflicts.
4. `cross_store_license_compatible` is `true` only when `left.store_id == right.store_id`. Owning a base game on Epic or GOG never satisfies a Steam DLC requirement.
5. Manual confirm/reject overrides return an `OverrideUndoToken` and can be reversed cleanly (`reversible_actions` table).

### Intelligence, evidence, and operational tables (`20261218000001_aurora_platform.sql`)

- `claim_evidence_history`: immutable audit rows recording `source_provider`, `validated_at`, `verified_price_minor`, `currency`, `price_status`, `user_decision`, `claim_mode`, `action_result`, `ownership_confirmed`, and `error_reason`.
- `bundles` and `bundle_items`: bundle pricing and constituent items referencing `bundles(id) ON DELETE CASCADE` and `canonical_games(id) ON DELETE SET NULL`.
- `price_observations`: time-series price observations indexed on `(product_id, observed_at)` in integer minor units.
- `notification_center`: local inbox entries with read, star, archive, and mute-rule state.
- `reversible_actions`: before/after JSON payloads enabling undo for destructive or override actions.
- `media_cache_index`: local cached artwork metadata (`cache_key`, `source_url`, `local_rel_path`, `mime_type`, `byte_size`, dimensions, `sha256`, `last_accessed_at`).
