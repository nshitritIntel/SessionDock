use rusqlite::{backup::Backup, params, Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use crate::error::AppError;

const LATEST_SCHEMA_VERSION: i32 = 17;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self, AppError> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.run_migrations(path)?;
        Ok(db)
    }

    pub fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("Database mutex poisoned")
    }

    fn run_migrations(&self, path: &Path) -> Result<(), AppError> {
        let conn = self.conn();

        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            ",
        )?;

        let current_version: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_version",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if current_version > LATEST_SCHEMA_VERSION {
            return Err(AppError::Validation(format!(
                "Database schema version {current_version} is newer than this SessionDock build supports ({LATEST_SCHEMA_VERSION}). Refusing to open it to prevent data corruption"
            )));
        }

        if current_version > 0 && current_version < LATEST_SCHEMA_VERSION {
            let backup_path =
                backup_before_migrations(&conn, path, current_version, LATEST_SCHEMA_VERSION)?;
            log::info!("Created pre-migration database backup: {:?}", backup_path);
        }

        if current_version < 1 {
            conn.execute_batch(include_str!("migrations/001_initial.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![1],
            )?;
        }

        if current_version < 2 {
            conn.execute_batch(include_str!("migrations/002_snippets.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![2],
            )?;
        }

        if current_version < 3 {
            add_bmc_columns(&conn)?;
            conn.execute_batch(include_str!("migrations/003_bmc_sessions.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![3],
            )?;
        }

        if current_version < 4 {
            add_serial_columns(&conn)?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![4],
            )?;
        }

        if current_version < 5 {
            conn.execute_batch(include_str!("migrations/005_jump_hosts.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![5],
            )?;
        }

        if current_version < 6 {
            add_reconnect_columns(&conn)?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![6],
            )?;
        }

        if current_version < 7 {
            conn.execute_batch(include_str!("migrations/007_session_groups.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![7],
            )?;
        }

        if current_version < 8 {
            conn.execute_batch(include_str!("migrations/008_monitoring.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![8],
            )?;
        }

        if current_version < 9 {
            conn.execute_batch(include_str!(
                "migrations/009_monitor_baseline_snapshots.sql"
            ))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![9],
            )?;
        }

        if current_version < 10 {
            conn.execute_batch(include_str!(
                "migrations/010_monitor_notification_dedup.sql"
            ))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![10],
            )?;
        }

        if current_version < 11 {
            conn.execute_batch(include_str!("migrations/011_monitor_interface_scope.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![11],
            )?;
        }

        if current_version < 12 {
            conn.execute_batch(include_str!("migrations/012_monitor_run_leases.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![12],
            )?;
        }

        if current_version < 13 {
            conn.execute_batch(include_str!("migrations/013_monitor_run_requests.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![13],
            )?;
        }

        if current_version < 14 {
            conn.execute_batch(include_str!("migrations/014_device_monitoring.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![14],
            )?;
        }

        if current_version < 15 {
            conn.execute_batch(include_str!("migrations/015_device_notes.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![15],
            )?;
        }

        if current_version < 16 {
            conn.execute_batch(include_str!("migrations/016_inventory_sources.sql"))?;
            conn.execute(
                "INSERT INTO schema_version (version) VALUES (?1)",
                params![16],
            )?;
        }

        if current_version < 17 {
            let transaction = conn.unchecked_transaction()?;
            transaction.execute_batch(include_str!("migrations/017_inventory_targets.sql"))?;
            transaction.execute("INSERT INTO schema_version(version) VALUES (17)", [])?;
            transaction.commit()?;
        }

        log::info!(
            "Database migrations complete. Version: {}",
            std::cmp::max(current_version, LATEST_SCHEMA_VERSION)
        );
        Ok(())
    }
}

fn migration_backup_path(path: &Path, from_version: i32, to_version: i32) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("sessiondock.db");
    path.with_file_name(format!(
        "{file_name}.pre-migration-v{from_version}-to-v{to_version}.bak"
    ))
}

fn backup_before_migrations(
    source: &Connection,
    source_path: &Path,
    from_version: i32,
    to_version: i32,
) -> Result<PathBuf, AppError> {
    let backup_path = migration_backup_path(source_path, from_version, to_version);
    if backup_path.exists() {
        let existing = Connection::open_with_flags(&backup_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let existing_version: i32 = existing.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |row| row.get(0),
        )?;
        if existing_version != from_version {
            return Err(AppError::Validation(format!(
                "Existing pre-migration backup has schema version {existing_version}, expected {from_version}: {}",
                backup_path.display()
            )));
        }
        return Ok(backup_path);
    }

    let mut destination = Connection::open(&backup_path)?;
    let result = Backup::new(source, &mut destination)
        .and_then(|backup| backup.run_to_completion(100, Duration::from_millis(100), None));
    drop(destination);
    if let Err(error) = result {
        let _ = std::fs::remove_file(&backup_path);
        return Err(error.into());
    }
    Ok(backup_path)
}

fn add_reconnect_columns(conn: &Connection) -> Result<(), AppError> {
    let exists = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'reconnect_mode')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if !exists {
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN reconnect_mode TEXT NOT NULL DEFAULT 'disabled';",
        )?;
    }
    Ok(())
}

fn add_serial_columns(conn: &Connection) -> Result<(), AppError> {
    let exists = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'serial_baud_rate')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if !exists {
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN serial_baud_rate INTEGER NOT NULL DEFAULT 9600;",
        )?;
    }
    Ok(())
}

fn add_bmc_columns(conn: &Connection) -> Result<(), AppError> {
    let columns = [
        ("bmc_use_https", "INTEGER NOT NULL DEFAULT 1"),
        ("bmc_web_path", "TEXT"),
        ("bmc_console_url", "TEXT"),
        ("bmc_viewer_mode", "TEXT NOT NULL DEFAULT 'web'"),
        ("bmc_ignore_tls_errors", "INTEGER NOT NULL DEFAULT 0"),
        (
            "bmc_open_console_automatically",
            "INTEGER NOT NULL DEFAULT 0",
        ),
        ("bmc_open_fullscreen", "INTEGER NOT NULL DEFAULT 0"),
        ("bmc_timeout_seconds", "INTEGER NOT NULL DEFAULT 30"),
        ("bmc_server_hostname", "TEXT"),
        ("bmc_server_serial_number", "TEXT"),
        ("bmc_rack", "TEXT"),
        ("bmc_rack_unit", "TEXT"),
        ("bmc_site", "TEXT"),
        ("bmc_redfish_enabled", "INTEGER NOT NULL DEFAULT 1"),
        (
            "bmc_cookie_persistence",
            "TEXT NOT NULL DEFAULT 'application'",
        ),
    ];

    for (name, definition) in columns {
        let exists = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = ?1)",
            params![name],
            |row| row.get::<_, bool>(0),
        )?;
        if !exists {
            conn.execute_batch(&format!(
                "ALTER TABLE sessions ADD COLUMN {name} {definition};"
            ))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{migration_backup_path, Database, LATEST_SCHEMA_VERSION};
    use rusqlite::Connection;

    #[test]
    fn migrates_v15_inventory_sources_without_exposing_tokens() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-inventory-source-migration-{}.db",
            uuid::Uuid::new_v4()
        ));
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(include_str!("migrations/001_initial.sql"))
            .unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')));
             INSERT INTO schema_version(version) VALUES (15);
             INSERT INTO sessions (id, name, host, port, protocol, authentication_method, created_at, updated_at)
             VALUES ('session-1', 'Existing server', '192.0.2.20', 22, 'ssh', 'password', datetime('now'), datetime('now'));",
        )
        .unwrap();
        drop(conn);

        {
            let db = Database::new(&path).unwrap();
            let conn = db.conn();
            assert_eq!(
                conn.query_row(
                    "SELECT name FROM sessions WHERE id = 'session-1'",
                    [],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
                "Existing server"
            );
            conn.execute(
                "INSERT INTO inventory_sources (id, provider_id, name, base_url, vault_reference, created_at, updated_at)
                 VALUES ('source-1', 'netbox', 'Lab NetBox', 'https://netbox.example.test/', 'inventory_source_1', datetime('now'), datetime('now'))",
                [],
            )
            .unwrap();
            assert_eq!(
                conn.query_row("SELECT COUNT(*) FROM inventory_sources", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                1
            );
            assert!(conn.execute(
                "INSERT INTO inventory_sources (id, provider_id, name, base_url, vault_reference, created_at, updated_at)
                 VALUES ('source-2', 'unsupported', 'Other', 'https://example.test/', 'inventory_source_2', datetime('now'), datetime('now'))",
                [],
            ).is_err());
        }

        let reopened = Database::new(&path).unwrap();
        assert_eq!(
            reopened
                .conn()
                .query_row("SELECT MAX(version) FROM schema_version", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            i64::from(LATEST_SCHEMA_VERSION)
        );
        drop(reopened);
        let _ = std::fs::remove_file(migration_backup_path(&path, 15, LATEST_SCHEMA_VERSION));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn migrates_v14_device_notes_with_fts_and_cascade_idempotently() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-device-notes-migration-{}.db",
            uuid::Uuid::new_v4()
        ));
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(include_str!("migrations/001_initial.sql"))
            .unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')));
             INSERT INTO schema_version(version) VALUES (14);
             INSERT INTO sessions (id, name, host, port, protocol, authentication_method, created_at, updated_at)
             VALUES ('session-1', 'Existing switch', '192.0.2.10', 22, 'ssh', 'password', datetime('now'), datetime('now'));",
        )
        .unwrap();
        drop(conn);

        {
            let db = Database::new(&path).unwrap();
            let conn = db.conn();
            assert_eq!(
                conn.query_row(
                    "SELECT name FROM sessions WHERE id = 'session-1'",
                    [],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
                "Existing switch"
            );
            conn.execute(
                "INSERT INTO device_notes (id, session_id, content, created_at, updated_at)
                 VALUES ('note-1', 'session-1', 'Replace failed power supply', datetime('now'), datetime('now'))",
                [],
            )
            .unwrap();
            assert_eq!(
                conn.query_row(
                    "SELECT COUNT(*) FROM device_notes_fts WHERE device_notes_fts MATCH 'power'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                1
            );
            conn.execute(
                "UPDATE device_notes SET content = 'Verify redundant fan' WHERE id = 'note-1'",
                [],
            )
            .unwrap();
            assert_eq!(
                conn.query_row(
                    "SELECT COUNT(*) FROM device_notes_fts WHERE device_notes_fts MATCH 'power'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                0
            );
            conn.execute("DELETE FROM sessions WHERE id = 'session-1'", [])
                .unwrap();
            assert_eq!(
                conn.query_row("SELECT COUNT(*) FROM device_notes", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
            assert_eq!(
                conn.query_row("SELECT COUNT(*) FROM device_notes_fts", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        }

        let reopened = Database::new(&path).unwrap();
        assert_eq!(
            reopened
                .conn()
                .query_row("SELECT MAX(version) FROM schema_version", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            i64::from(LATEST_SCHEMA_VERSION)
        );
        drop(reopened);
        let _ = std::fs::remove_file(migration_backup_path(&path, 14, LATEST_SCHEMA_VERSION));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn migrates_v2_database_without_changing_existing_session() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-bmc-migration-{}.db",
            uuid::Uuid::new_v4()
        ));
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(include_str!("migrations/001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("migrations/002_snippets.sql"))
            .unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')));
             INSERT INTO schema_version(version) VALUES (1), (2);
             INSERT INTO sessions (id, name, host, port, protocol, authentication_method, created_at, updated_at)
             VALUES ('legacy-session', 'Legacy SSH', '192.0.2.10', 22, 'ssh', 'password', datetime('now'), datetime('now'));",
        ).unwrap();
        drop(conn);

        let db = Database::new(&path).unwrap();
        let backup_path = migration_backup_path(&path, 2, LATEST_SCHEMA_VERSION);
        let backup =
            Connection::open_with_flags(&backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(
            backup
                .query_row("SELECT MAX(version) FROM schema_version", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            backup
                .query_row(
                    "SELECT name FROM sessions WHERE id = 'legacy-session'",
                    [],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            "Legacy SSH"
        );
        drop(backup);
        let conn = db.conn();
        let row: (String, String, i64, String) = conn.query_row(
            "SELECT name, protocol, bmc_use_https, bmc_viewer_mode FROM sessions WHERE id = 'legacy-session'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        ).unwrap();
        assert_eq!(row, ("Legacy SSH".into(), "ssh".into(), 1, "web".into()));
        assert_eq!(
            conn.query_row("SELECT MAX(version) FROM schema_version", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            i64::from(LATEST_SCHEMA_VERSION)
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'monitor_run_requests'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            1
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM session_jump_hosts", [], |row| row
                .get::<_, i64>(0),)
                .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row(
                "SELECT serial_baud_rate FROM sessions WHERE id = 'legacy-session'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            9600
        );
        assert_eq!(
            conn.query_row(
                "SELECT reconnect_mode FROM sessions WHERE id = 'legacy-session'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
            "disabled"
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM session_groups", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM session_group_members", [], |row| row
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM monitor_definitions", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM monitor_samples", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        conn.execute(
            "UPDATE sessions SET protocol = 'bmc', bmc_site = 'North Campus', bmc_server_serial_number = 'SN-700' WHERE id = 'legacy-session'",
            [],
        ).unwrap();
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM sessions_fts WHERE sessions_fts MATCH 'North'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            1
        );
        conn.execute(
            "INSERT INTO session_groups (id, name) VALUES ('legacy-group', 'Legacy Group')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session_group_members (group_id, session_id) VALUES ('legacy-group', 'legacy-session')",
            [],
        )
        .unwrap();
        conn.execute("DELETE FROM sessions WHERE id = 'legacy-session'", [])
            .unwrap();
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM session_group_members", [], |row| row
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            0
        );
        drop(conn);
        drop(db);
        let reopened = Database::new(&path).unwrap();
        assert_eq!(
            reopened
                .conn()
                .query_row(
                    "SELECT COUNT(*) FROM schema_version WHERE version = 7",
                    [],
                    |row| { row.get::<_, i64>(0) }
                )
                .unwrap(),
            1
        );
        drop(reopened);
        std::fs::remove_file(backup_path).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn migrates_v8_baseline_to_snapshot_that_survives_sample_retention() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-baseline-migration-{}.db",
            uuid::Uuid::new_v4()
        ));
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(include_str!("migrations/001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("migrations/008_monitoring.sql"))
            .unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')));
             INSERT INTO schema_version(version) VALUES (8);
             INSERT INTO sessions (id, name, host, protocol, authentication_method, created_at, updated_at)
             VALUES ('session-1', 'Leaf', '192.0.2.10', 'ssh', 'agent', datetime('now'), datetime('now'));
             INSERT INTO monitor_definitions (id, session_id, provider_id, monitor_kind, display_name, interval_seconds)
             VALUES ('monitor-1', 'session-1', 'arista-eos', 'interfaces', 'Interfaces', 60);
             INSERT INTO monitor_samples (id, monitor_id, observed_at, status, duration_ms, summary_json)
             VALUES (42, 'monitor-1', '2026-01-01T00:00:00Z', 'healthy', 10, '{\"interfaceCount\":2}');
             INSERT INTO monitor_baselines (id, monitor_id, name, sample_id, captured_at)
             VALUES ('baseline-1', 'monitor-1', 'Known good', 42, '2026-01-01T00:01:00Z');",
        )
        .unwrap();
        drop(conn);

        let db = Database::new(&path).unwrap();
        let backup_path = migration_backup_path(&path, 8, LATEST_SCHEMA_VERSION);
        let conn = db.conn();
        conn.execute("DELETE FROM monitor_samples WHERE id = 42", [])
            .unwrap();
        let baseline: (String, String) = conn
            .query_row(
                "SELECT snapshot_json, source_observed_at FROM monitor_baselines WHERE id = 'baseline-1'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            baseline,
            (
                "{\"interfaceCount\":2}".into(),
                "2026-01-01T00:00:00Z".into()
            )
        );
        assert_eq!(
            conn.query_row("SELECT MAX(version) FROM schema_version", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            i64::from(LATEST_SCHEMA_VERSION)
        );
        assert_eq!(
            conn.query_row(
                "SELECT enabled FROM monitor_definitions WHERE id = 'monitor-1'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            0
        );
        conn.execute_batch(
            "UPDATE monitor_definitions SET interface_name = 'Ethernet1', enabled = 1 WHERE id = 'monitor-1';
             INSERT INTO monitor_definitions
                (id, session_id, provider_id, monitor_kind, interface_name, display_name, interval_seconds)
             VALUES
                ('monitor-2', 'session-1', 'arista-eos', 'interfaces', 'Ethernet2', 'Ethernet2', 60),
                ('monitor-device', 'session-1', 'arista-eos', 'device', NULL, 'Device health', 60);",
        )
        .unwrap();
        assert!(conn
            .execute(
                "INSERT INTO monitor_definitions
             (id, session_id, provider_id, monitor_kind, display_name, interval_seconds)
             VALUES ('duplicate-device', 'session-1', 'arista-eos', 'device', 'Duplicate', 60)",
                [],
            )
            .is_err());
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM monitor_definitions WHERE session_id = 'session-1'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            3
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('device_samples', 'device_sensor_samples')",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            2
        );

        drop(conn);
        drop(db);
        std::fs::remove_file(backup_path).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn refuses_database_from_newer_schema_without_modifying_it() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-newer-schema-{}.db",
            uuid::Uuid::new_v4()
        ));
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')));
             INSERT INTO schema_version(version) VALUES (999);
             CREATE TABLE preserved_data (value TEXT NOT NULL);
             INSERT INTO preserved_data(value) VALUES ('untouched');",
        )
        .unwrap();
        drop(conn);

        let error = match Database::new(&path) {
            Ok(_) => panic!("newer schema must be rejected"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("newer than this SessionDock build supports"));

        let conn = Connection::open(&path).unwrap();
        assert_eq!(
            conn.query_row("SELECT value FROM preserved_data", [], |row| row
                .get::<_, String>(0))
                .unwrap(),
            "untouched"
        );
        assert_eq!(
            conn.query_row("SELECT MAX(version) FROM schema_version", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            999
        );
        drop(conn);
        std::fs::remove_file(path).unwrap();
    }
}
