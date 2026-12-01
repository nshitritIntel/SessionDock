PRAGMA foreign_keys=OFF;
BEGIN IMMEDIATE;

CREATE TABLE monitor_definitions_v14 (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL,
    provider_id TEXT NOT NULL,
    monitor_kind TEXT NOT NULL,
    display_name TEXT NOT NULL,
    interval_seconds INTEGER NOT NULL CHECK(interval_seconds BETWEEN 30 AND 86400),
    retention_hours INTEGER NOT NULL DEFAULT 168 CHECK(retention_hours BETWEEN 24 AND 8760),
    enabled INTEGER NOT NULL DEFAULT 1 CHECK(enabled IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    interface_name TEXT,
    thresholds_json TEXT NOT NULL DEFAULT '{}',
    last_started_at TEXT,
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
);

INSERT INTO monitor_definitions_v14
    (id, session_id, provider_id, monitor_kind, display_name, interval_seconds,
         retention_hours, enabled, created_at, updated_at, interface_name, thresholds_json, last_started_at)
SELECT id, session_id, provider_id, monitor_kind, display_name, interval_seconds,
             retention_hours, enabled, created_at, updated_at, interface_name, '{}', last_started_at
FROM monitor_definitions;

DROP TABLE monitor_definitions;
ALTER TABLE monitor_definitions_v14 RENAME TO monitor_definitions;

CREATE INDEX idx_monitor_definitions_enabled ON monitor_definitions(enabled, session_id);
CREATE UNIQUE INDEX idx_monitor_definitions_device
    ON monitor_definitions(session_id, provider_id, monitor_kind)
    WHERE monitor_kind = 'device';
CREATE UNIQUE INDEX idx_monitor_definitions_interface
    ON monitor_definitions(session_id, provider_id, monitor_kind, interface_name)
    WHERE monitor_kind = 'interfaces';

CREATE TABLE device_samples (
    sample_id INTEGER PRIMARY KEY NOT NULL,
    reachability_status TEXT NOT NULL CHECK(reachability_status IN ('reachable', 'unreachable', 'authentication_failed', 'negotiation_failed', 'command_failed')),
    cpu_percent REAL,
    memory_percent REAL,
    memory_used_bytes INTEGER,
    memory_available_bytes INTEGER,
    uptime_seconds INTEGER,
    environment_status TEXT NOT NULL DEFAULT 'unknown' CHECK(environment_status IN ('healthy', 'warning', 'critical', 'unknown')),
    reboot_detected INTEGER NOT NULL DEFAULT 0 CHECK(reboot_detected IN (0, 1)),
    unavailable_metrics_json TEXT NOT NULL DEFAULT '[]',
    FOREIGN KEY (sample_id) REFERENCES monitor_samples(id) ON DELETE CASCADE
);

CREATE TABLE device_sensor_samples (
    sample_id INTEGER NOT NULL,
    sensor_type TEXT NOT NULL CHECK(sensor_type IN ('temperature', 'fan', 'power_supply')),
    sensor_name TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('healthy', 'warning', 'critical', 'unknown')),
    current_value REAL,
    unit TEXT,
    warning_threshold REAL,
    critical_threshold REAL,
    details_json TEXT NOT NULL DEFAULT '{}',
    PRIMARY KEY (sample_id, sensor_type, sensor_name),
    FOREIGN KEY (sample_id) REFERENCES monitor_samples(id) ON DELETE CASCADE
);

CREATE INDEX idx_device_sensor_samples_type ON device_sensor_samples(sensor_type, sample_id DESC);

COMMIT;
PRAGMA foreign_keys=ON;
