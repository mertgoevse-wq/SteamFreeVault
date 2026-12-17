CREATE TABLE IF NOT EXISTS dlc_guardian_status (
    offer_id TEXT PRIMARY KEY,
    store_id TEXT NOT NULL,
    product_id TEXT NOT NULL,
    compatibility_state TEXT NOT NULL,
    required_base_product_id TEXT,
    base_game_owned INTEGER NOT NULL,
    last_checked_at TEXT NOT NULL,
    FOREIGN KEY (offer_id) REFERENCES offers(id) ON DELETE CASCADE
);
