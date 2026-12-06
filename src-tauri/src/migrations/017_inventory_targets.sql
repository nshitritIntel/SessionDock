ALTER TABLE sessions ADD COLUMN inventory_source_id TEXT REFERENCES inventory_sources(id) ON DELETE CASCADE;
ALTER TABLE sessions ADD COLUMN inventory_external_id TEXT;
CREATE UNIQUE INDEX sessions_inventory_identity ON sessions(inventory_source_id, inventory_external_id);