CREATE TABLE IF NOT EXISTS inventory_sources (
    id TEXT PRIMARY KEY NOT NULL,
    provider_id TEXT NOT NULL CHECK(provider_id IN ('netbox')),
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 120),
    base_url TEXT NOT NULL CHECK(length(base_url) BETWEEN 1 AND 2048),
    vault_reference TEXT NOT NULL UNIQUE,
    last_verified_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_inventory_sources_provider
    ON inventory_sources(provider_id, name COLLATE NOCASE);
