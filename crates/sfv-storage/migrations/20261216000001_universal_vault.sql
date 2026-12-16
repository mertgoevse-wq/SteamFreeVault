-- Migration: Universal Gaming Vault Schema Expansion (Milestone 14)
PRAGMA foreign_keys = ON;

-- Universal store accounts table
CREATE TABLE IF NOT EXISTS universal_accounts (
    id TEXT PRIMARY KEY,
    store_id TEXT NOT NULL,
    account_name TEXT NOT NULL,
    is_authenticated INTEGER NOT NULL DEFAULT 0,
    is_primary INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

-- Universal products table (cross-store canonical product identity)
CREATE TABLE IF NOT EXISTS universal_products (
    id TEXT PRIMARY KEY,
    canonical_title TEXT NOT NULL,
    developer TEXT,
    publisher TEXT,
    created_at TEXT NOT NULL
);

-- Universal store entitlements (per store, account, and actual license identity)
CREATE TABLE IF NOT EXISTS universal_entitlements (
    id TEXT PRIMARY KEY,
    store_id TEXT NOT NULL,
    account_id TEXT NOT NULL REFERENCES universal_accounts(id) ON DELETE CASCADE,
    product_id TEXT NOT NULL REFERENCES universal_products(id) ON DELETE CASCADE,
    license_type TEXT NOT NULL,
    acquired_at TEXT NOT NULL,
    expires_at TEXT,
    verified INTEGER NOT NULL DEFAULT 1,
    UNIQUE(store_id, account_id, id)
);

CREATE INDEX IF NOT EXISTS idx_universal_entitlements_store ON universal_entitlements(store_id);
CREATE INDEX IF NOT EXISTS idx_universal_entitlements_product ON universal_entitlements(product_id);

-- Universal store capability cache
CREATE TABLE IF NOT EXISTS store_capabilities (
    store_id TEXT NOT NULL,
    account_id TEXT,
    capability TEXT NOT NULL,
    status TEXT NOT NULL,
    reason TEXT,
    verified_at TEXT NOT NULL,
    PRIMARY KEY (store_id, account_id, capability)
);

-- Backfill legacy Steam offers into universal format where applicable
INSERT OR IGNORE INTO universal_products (id, canonical_title, developer, publisher, created_at)
SELECT
    'steam-app-' || steam_app_id,
    title,
    developer,
    publisher,
    first_seen_at
FROM offers
WHERE steam_app_id IS NOT NULL;

INSERT OR IGNORE INTO universal_accounts (id, store_id, account_name, is_authenticated, is_primary, updated_at)
SELECT
    'steam-legacy-account',
    'steam',
    COALESCE((SELECT persona_name FROM auth_state WHERE id = 1), 'Legacy Steam User'),
    COALESCE((SELECT identity_verified FROM auth_state WHERE id = 1), 0),
    1,
    datetime('now')
WHERE EXISTS (SELECT 1 FROM auth_state);
