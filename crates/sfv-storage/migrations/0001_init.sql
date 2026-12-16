PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS offers (
    id TEXT PRIMARY KEY,
    dedup_key TEXT NOT NULL UNIQUE,
    steam_app_id INTEGER,
    steam_package_id INTEGER,
    steam_bundle_id INTEGER,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    publisher TEXT,
    developer TEXT,
    content_type TEXT NOT NULL,
    category TEXT NOT NULL,
    original_price_cents INTEGER,
    current_price_cents INTEGER,
    currency TEXT,
    discount_percent INTEGER,
    starts_at TEXT,
    expires_at TEXT,
    store_url TEXT NOT NULL,
    image_url TEXT,
    source_provider TEXT NOT NULL,
    regional_availability TEXT NOT NULL,
    ownership_status TEXT NOT NULL,
    required_base_app_id INTEGER,
    status TEXT NOT NULL,
    last_verified_at TEXT,
    verification_status TEXT NOT NULL,
    first_seen_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_offers_category ON offers(category);
CREATE INDEX IF NOT EXISTS idx_offers_status ON offers(status);
CREATE INDEX IF NOT EXISTS idx_offers_app_id ON offers(steam_app_id);
CREATE INDEX IF NOT EXISTS idx_offers_expires_at ON offers(expires_at);

CREATE TABLE IF NOT EXISTS offer_sources (
    offer_id TEXT NOT NULL REFERENCES offers(id) ON DELETE CASCADE,
    source_provider TEXT NOT NULL,
    source_url TEXT NOT NULL,
    first_seen_at TEXT NOT NULL,
    last_seen_at TEXT NOT NULL,
    PRIMARY KEY (offer_id, source_provider)
);

CREATE TABLE IF NOT EXISTS claim_queue (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    offer_id TEXT NOT NULL UNIQUE REFERENCES offers(id) ON DELETE CASCADE,
    status TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    is_paused INTEGER NOT NULL DEFAULT 0,
    is_simulated INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS claim_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    offer_id TEXT NOT NULL,
    title TEXT NOT NULL,
    category TEXT NOT NULL,
    status TEXT NOT NULL,
    source_provider TEXT NOT NULL,
    original_price_cents INTEGER,
    currency TEXT,
    reason TEXT,
    is_simulated INTEGER NOT NULL DEFAULT 0,
    recorded_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_claim_history_recorded_at ON claim_history(recorded_at);

CREATE TABLE IF NOT EXISTS owned_library_cache (
    steam_app_id INTEGER PRIMARY KEY,
    title TEXT,
    synced_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS provider_state (
    provider_id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    enabled INTEGER NOT NULL,
    configured INTEGER NOT NULL,
    requires_api_key INTEGER NOT NULL,
    health TEXT NOT NULL,
    offers_found INTEGER NOT NULL DEFAULT 0,
    error_count INTEGER NOT NULL DEFAULT 0,
    success_count INTEGER NOT NULL DEFAULT 0,
    interval_minutes INTEGER NOT NULL,
    last_success_at TEXT,
    last_error TEXT,
    rate_limit_note TEXT NOT NULL,
    etag TEXT,
    cached_until TEXT
);

CREATE TABLE IF NOT EXISTS notification_log (
    dedup_key TEXT PRIMARY KEY,
    category TEXT NOT NULL,
    sent_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS auth_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    steam_id64 TEXT,
    persona_name TEXT,
    identity_verified INTEGER NOT NULL DEFAULT 0,
    library_sync_available INTEGER NOT NULL DEFAULT 0,
    library_owned_count INTEGER,
    storage_backend TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS scheduler_meta (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    last_scan_at TEXT,
    next_scan_at TEXT,
    last_error TEXT,
    is_paused INTEGER NOT NULL DEFAULT 0
);
