PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS aurora_profiles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    share_collections_readonly INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS store_account_profiles (
    account_id TEXT PRIMARY KEY REFERENCES universal_accounts(id) ON DELETE CASCADE,
    profile_id TEXT NOT NULL REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    display_label TEXT,
    avatar_path TEXT,
    account_group TEXT,
    auth_state TEXT NOT NULL DEFAULT 'unknown',
    last_synced_at TEXT,
    import_source TEXT,
    missing_permissions TEXT
);

CREATE INDEX IF NOT EXISTS idx_store_account_profiles_profile ON store_account_profiles(profile_id);

CREATE TABLE IF NOT EXISTS canonical_games (
    id TEXT PRIMARY KEY,
    canonical_title TEXT NOT NULL,
    normalized_title TEXT NOT NULL,
    release_date TEXT,
    developer_id TEXT,
    publisher_id TEXT,
    franchise_id TEXT,
    genres_json TEXT NOT NULL DEFAULT '[]',
    platforms_json TEXT NOT NULL DEFAULT '[]',
    min_reqs_json TEXT,
    rec_reqs_json TEXT,
    linux_compat TEXT NOT NULL DEFAULT 'unknown',
    cover_url TEXT,
    hero_url TEXT,
    description TEXT NOT NULL DEFAULT '',
    metadata_source TEXT NOT NULL DEFAULT 'local',
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_canonical_games_norm_title ON canonical_games(normalized_title);

CREATE TABLE IF NOT EXISTS game_editions (
    id TEXT PRIMARY KEY,
    canonical_game_id TEXT NOT NULL REFERENCES canonical_games(id) ON DELETE CASCADE,
    store_id TEXT NOT NULL,
    edition_name TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'standard',
    included_items_json TEXT NOT NULL DEFAULT '[]',
    verified INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS store_products (
    id TEXT PRIMARY KEY,
    store_id TEXT NOT NULL,
    store_product_id TEXT NOT NULL,
    canonical_game_id TEXT REFERENCES canonical_games(id) ON DELETE SET NULL,
    edition_id TEXT REFERENCES game_editions(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    match_confidence TEXT NOT NULL DEFAULT 'unknown',
    matching_signals_json TEXT NOT NULL DEFAULT '[]',
    manual_override INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL,
    UNIQUE(store_id, store_product_id)
);

CREATE TABLE IF NOT EXISTS gamedna_relations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    from_game_id TEXT NOT NULL REFERENCES canonical_games(id) ON DELETE CASCADE,
    to_id TEXT NOT NULL,
    relation_type TEXT NOT NULL,
    confidence TEXT NOT NULL,
    source TEXT NOT NULL,
    is_manual_override INTEGER NOT NULL DEFAULT 0,
    override_note TEXT,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS claim_evidence_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    offer_id TEXT NOT NULL,
    store_id TEXT NOT NULL,
    account_id TEXT,
    source_provider TEXT NOT NULL,
    validated_at TEXT NOT NULL,
    verified_price_minor INTEGER,
    currency TEXT,
    price_status TEXT NOT NULL,
    user_decision TEXT NOT NULL,
    claim_mode TEXT NOT NULL,
    action_result TEXT NOT NULL,
    ownership_confirmed INTEGER NOT NULL DEFAULT 0,
    error_reason TEXT,
    next_check_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_claim_evidence_offer ON claim_evidence_history(offer_id);

CREATE TABLE IF NOT EXISTS bundles (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    store_id TEXT NOT NULL,
    bundle_price_minor INTEGER,
    currency TEXT,
    source TEXT NOT NULL,
    url TEXT,
    expires_at TEXT,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS bundle_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    bundle_id TEXT NOT NULL REFERENCES bundles(id) ON DELETE CASCADE,
    canonical_game_id TEXT REFERENCES canonical_games(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    item_kind TEXT NOT NULL DEFAULT 'game',
    individual_price_minor INTEGER,
    currency TEXT
);

CREATE TABLE IF NOT EXISTS price_observations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    product_id TEXT NOT NULL,
    store_id TEXT NOT NULL,
    observed_at TEXT NOT NULL,
    current_price_minor INTEGER,
    base_price_minor INTEGER,
    currency TEXT,
    discount_pct INTEGER,
    offer_kind TEXT NOT NULL,
    source TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_price_observations_prod ON price_observations(product_id, observed_at);

CREATE TABLE IF NOT EXISTS hardware_profiles (
    id TEXT PRIMARY KEY,
    profile_id TEXT REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    is_detected_host INTEGER NOT NULL DEFAULT 0,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    cpu_model TEXT NOT NULL,
    cpu_cores INTEGER NOT NULL,
    gpu_model TEXT NOT NULL,
    dedicated_vram_mb INTEGER NOT NULL,
    shared_memory_mb INTEGER NOT NULL,
    ram_mb INTEGER NOT NULL,
    graphics_apis_json TEXT NOT NULL DEFAULT '[]',
    free_storage_gb INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS backlog_entries (
    canonical_game_id TEXT NOT NULL REFERENCES canonical_games(id) ON DELETE CASCADE,
    profile_id TEXT NOT NULL REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    play_status TEXT NOT NULL DEFAULT 'unplayed',
    priority INTEGER NOT NULL DEFAULT 0,
    personal_rating INTEGER,
    estimated_remaining_mins INTEGER,
    preferred_session_mins INTEGER,
    progress_pct INTEGER NOT NULL DEFAULT 0,
    tags_json TEXT NOT NULL DEFAULT '[]',
    notes TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL,
    PRIMARY KEY (canonical_game_id, profile_id)
);

CREATE TABLE IF NOT EXISTS collections (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    is_smart_filter INTEGER NOT NULL DEFAULT 0,
    filter_json TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS collection_items (
    collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    canonical_game_id TEXT NOT NULL REFERENCES canonical_games(id) ON DELETE CASCADE,
    added_at TEXT NOT NULL,
    PRIMARY KEY (collection_id, canonical_game_id)
);

CREATE TABLE IF NOT EXISTS saved_filters (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    filter_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS game_journal_entries (
    id TEXT PRIMARY KEY,
    canonical_game_id TEXT NOT NULL REFERENCES canonical_games(id) ON DELETE CASCADE,
    profile_id TEXT NOT NULL REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    entry_type TEXT NOT NULL DEFAULT 'note',
    title TEXT NOT NULL,
    notes_md TEXT NOT NULL DEFAULT '',
    started_on TEXT,
    completed_on TEXT,
    rating INTEGER,
    screenshot_path TEXT,
    highlights_json TEXT NOT NULL DEFAULT '[]',
    favorite_characters_json TEXT NOT NULL DEFAULT '[]',
    goals_json TEXT NOT NULL DEFAULT '[]',
    tags_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS deal_agent_preferences (
    profile_id TEXT PRIMARY KEY REFERENCES aurora_profiles(id) ON DELETE CASCADE,
    favorite_genres_json TEXT NOT NULL DEFAULT '[]',
    preferred_stores_json TEXT NOT NULL DEFAULT '[]',
    hidden_publishers_json TEXT NOT NULL DEFAULT '[]',
    max_budget_minor INTEGER,
    budget_currency TEXT,
    permanent_free_only INTEGER NOT NULL DEFAULT 0,
    allowed_license_types_json TEXT NOT NULL DEFAULT '[]',
    weights_json TEXT NOT NULL DEFAULT '{}',
    feedback_history_json TEXT NOT NULL DEFAULT '[]',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS notification_center (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category TEXT NOT NULL,
    priority INTEGER NOT NULL DEFAULT 0,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    offer_id TEXT,
    is_read INTEGER NOT NULL DEFAULT 0,
    is_starred INTEGER NOT NULL DEFAULT 0,
    is_archived INTEGER NOT NULL DEFAULT 0,
    muted_rule TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS reversible_actions (
    id TEXT PRIMARY KEY,
    action_kind TEXT NOT NULL,
    payload_before_json TEXT NOT NULL,
    payload_after_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    undone_at TEXT
);

CREATE TABLE IF NOT EXISTS media_cache_index (
    cache_key TEXT PRIMARY KEY,
    source_url TEXT NOT NULL,
    local_rel_path TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    byte_size INTEGER NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    sha256 TEXT NOT NULL,
    last_accessed_at TEXT NOT NULL
);
