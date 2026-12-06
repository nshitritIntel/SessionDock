CREATE TABLE IF NOT EXISTS device_notes (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL,
    content TEXT NOT NULL CHECK(length(content) BETWEEN 1 AND 10000),
    completed INTEGER NOT NULL DEFAULT 0 CHECK(completed IN (0, 1)),
    pinned INTEGER NOT NULL DEFAULT 0 CHECK(pinned IN (0, 1)),
    priority TEXT NOT NULL DEFAULT 'normal' CHECK(priority IN ('low', 'normal', 'high', 'critical')),
    due_date TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_device_notes_session
    ON device_notes(session_id, pinned DESC, completed ASC, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_device_notes_due_date
    ON device_notes(due_date) WHERE due_date IS NOT NULL AND completed = 0;

CREATE VIRTUAL TABLE IF NOT EXISTS device_notes_fts USING fts5(
    note_id UNINDEXED,
    content,
    tokenize = 'unicode61'
);

CREATE TRIGGER IF NOT EXISTS device_notes_fts_insert
AFTER INSERT ON device_notes
BEGIN
    INSERT INTO device_notes_fts(note_id, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS device_notes_fts_update
AFTER UPDATE OF content ON device_notes
BEGIN
    DELETE FROM device_notes_fts WHERE note_id = old.id;
    INSERT INTO device_notes_fts(note_id, content) VALUES (new.id, new.content);
END;

CREATE TRIGGER IF NOT EXISTS device_notes_fts_delete
AFTER DELETE ON device_notes
BEGIN
    DELETE FROM device_notes_fts WHERE note_id = old.id;
END;
