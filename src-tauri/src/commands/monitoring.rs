use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use tauri::State;

use crate::db::Database;
use crate::error::AppError;
use crate::providers::device_monitor::{DeviceObservation, DeviceSensorObservation};
use crate::providers::network_monitor::{self, InterfaceObservation};

const MIN_INTERVAL_SECONDS: u32 = 30;
const MAX_INTERVAL_SECONDS: u32 = 86_400;
const MIN_RETENTION_HOURS: u32 = 24;
const MAX_RETENTION_HOURS: u32 = 8_760;
const MAX_DISPLAY_NAME_LENGTH: usize = 100;
const MONITOR_LEASE_TIMEOUT_MINUTES: i64 = 5;
const MAX_SSH_ATTEMPTS: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceThresholds {
    pub cpu_warning_percent: f64,
    pub cpu_critical_percent: f64,
    pub memory_warning_percent: f64,
    pub memory_critical_percent: f64,
}

impl Default for DeviceThresholds {
    fn default() -> Self {
        Self {
            cpu_warning_percent: 80.0,
            cpu_critical_percent: 90.0,
            memory_warning_percent: 80.0,
            memory_critical_percent: 90.0,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMonitorRequest {
    session_id: String,
    provider_id: String,
    monitor_kind: String,
    interface_name: Option<String>,
    display_name: String,
    interval_seconds: u32,
    retention_hours: u32,
    #[serde(default)]
    thresholds: Option<DeviceThresholds>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDefinition {
    id: String,
    session_id: String,
    session_name: String,
    host: String,
    provider_id: String,
    monitor_kind: String,
    interface_name: Option<String>,
    display_name: String,
    interval_seconds: u32,
    retention_hours: u32,
    enabled: bool,
    execution_status: String,
    latest_status: Option<String>,
    latest_observed_at: Option<String>,
    is_stale: bool,
    open_incident_count: u32,
    created_at: String,
    updated_at: String,
    thresholds: DeviceThresholds,
}

struct MonitorRunConfig {
    monitor_id: String,
    session_id: String,
    provider_id: String,
    monitor_kind: String,
    host: String,
    port: u16,
    username: String,
    authentication_method: String,
    credential_profile_id: Option<String>,
    private_key_reference: Option<String>,
    jump_host_ids: Vec<String>,
    interface_name: Option<String>,
    retention_hours: u32,
    thresholds: DeviceThresholds,
}

struct MonitorRunLease<'a> {
    db: &'a Database,
    session_id: String,
    monitor_id: String,
}

impl Drop for MonitorRunLease<'_> {
    fn drop(&mut self) {
        if let Err(error) = self.db.conn().execute(
            "DELETE FROM monitor_run_leases WHERE session_id = ?1 AND monitor_id = ?2",
            params![self.session_id, self.monitor_id],
        ) {
            log::warn!("Could not release monitor execution lease: {error}");
        }
    }
}

fn monitor_commands(
    provider_id: &str,
    interface_name: Option<&str>,
) -> Result<network_monitor::MonitorCommands, AppError> {
    let interface_name = interface_name.ok_or_else(|| {
        AppError::Validation(
            "This legacy monitor has no interface scope; delete it and create a scoped monitor"
                .into(),
        )
    })?;
    network_monitor::commands(provider_id, interface_name)
}

fn validate_thresholds(thresholds: &DeviceThresholds) -> Result<(), AppError> {
    for (label, warning, critical) in [
        (
            "CPU",
            thresholds.cpu_warning_percent,
            thresholds.cpu_critical_percent,
        ),
        (
            "memory",
            thresholds.memory_warning_percent,
            thresholds.memory_critical_percent,
        ),
    ] {
        if !warning.is_finite()
            || !critical.is_finite()
            || !(0.0..=100.0).contains(&warning)
            || !(0.0..=100.0).contains(&critical)
            || warning >= critical
        {
            return Err(AppError::Validation(format!(
                "{label} warning threshold must be lower than its critical threshold, and both must be between 0 and 100"
            )));
        }
    }
    Ok(())
}

fn validate_monitor_request(
    request: &CreateMonitorRequest,
) -> Result<(&str, Option<&str>, DeviceThresholds), AppError> {
    uuid::Uuid::parse_str(&request.session_id)
        .map_err(|_| AppError::Validation("Invalid monitoring session identifier".into()))?;
    if !network_monitor::is_supported(&request.provider_id) {
        return Err(AppError::Validation(
            "Unsupported provider monitor; select Arista EOS or Cisco IOS/IOS-XE".into(),
        ));
    }
    let display_name = request.display_name.trim();
    if display_name.is_empty() || display_name.chars().count() > MAX_DISPLAY_NAME_LENGTH {
        return Err(AppError::Validation(format!(
            "Monitor name must contain 1 to {MAX_DISPLAY_NAME_LENGTH} characters"
        )));
    }
    if !(MIN_INTERVAL_SECONDS..=MAX_INTERVAL_SECONDS).contains(&request.interval_seconds) {
        return Err(AppError::Validation(format!(
            "Monitor interval must be between {MIN_INTERVAL_SECONDS} and {MAX_INTERVAL_SECONDS} seconds"
        )));
    }
    if !(MIN_RETENTION_HOURS..=MAX_RETENTION_HOURS).contains(&request.retention_hours) {
        return Err(AppError::Validation(format!(
            "Monitor retention must be between {MIN_RETENTION_HOURS} and {MAX_RETENTION_HOURS} hours"
        )));
    }
    let interface_name = match request.monitor_kind.as_str() {
        "interfaces" => Some(network_monitor::validate_interface_name(
            request.interface_name.as_deref().ok_or_else(|| {
                AppError::Validation("Interface monitoring requires an interface name".into())
            })?,
        )?),
        "device" => {
            if request
                .interface_name
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
            {
                return Err(AppError::Validation(
                    "Entire-device monitoring cannot target an interface".into(),
                ));
            }
            crate::providers::device_monitor::commands(&request.provider_id)?;
            None
        }
        _ => {
            return Err(AppError::Validation(
                "Monitoring scope must be interfaces or device".into(),
            ));
        }
    };
    let thresholds = request.thresholds.clone().unwrap_or_default();
    validate_thresholds(&thresholds)?;
    Ok((display_name, interface_name, thresholds))
}

fn monitor_by_id(conn: &Connection, id: &str) -> Result<MonitorDefinition, AppError> {
    conn.query_row(
        "SELECT m.id, m.session_id, s.name, s.host, m.provider_id, m.monitor_kind,
            m.interface_name, m.display_name, m.interval_seconds, m.retention_hours, m.enabled,
                CASE
                    WHEN EXISTS (
                        SELECT 1 FROM monitor_run_leases lease
                        WHERE lease.monitor_id = m.id
                          AND julianday(lease.started_at) > julianday('now', '-5 minutes')
                    ) THEN 'running'
                    WHEN EXISTS (
                        SELECT 1 FROM monitor_run_requests request WHERE request.monitor_id = m.id
                    ) THEN 'queued'
                    ELSE 'idle'
                END,
                CASE
                    WHEN latest.id IS NULL THEN NULL
                    WHEN julianday(latest.observed_at) < julianday('now', '-' || MAX(m.interval_seconds * 2, 120) || ' seconds') THEN 'unknown'
                    ELSE latest.status
                END,
                latest.observed_at,
                CASE
                    WHEN latest.id IS NOT NULL
                     AND julianday(latest.observed_at) < julianday('now', '-' || MAX(m.interval_seconds * 2, 120) || ' seconds')
                    THEN 1 ELSE 0
                END,
                (SELECT COUNT(*) FROM monitor_incidents i WHERE i.monitor_id = m.id AND i.state != 'resolved'),
                m.created_at, m.updated_at, m.thresholds_json
         FROM monitor_definitions m
         JOIN sessions s ON s.id = m.session_id
         LEFT JOIN monitor_samples latest ON latest.id = (
             SELECT id FROM monitor_samples WHERE monitor_id = m.id ORDER BY observed_at DESC, id DESC LIMIT 1
         )
         WHERE m.id = ?1",
        params![id],
        |row| {
            Ok(MonitorDefinition {
                id: row.get(0)?,
                session_id: row.get(1)?,
                session_name: row.get(2)?,
                host: row.get(3)?,
                provider_id: row.get(4)?,
                monitor_kind: row.get(5)?,
                interface_name: row.get(6)?,
                display_name: row.get(7)?,
                interval_seconds: row.get(8)?,
                retention_hours: row.get(9)?,
                enabled: row.get::<_, i64>(10)? != 0,
                execution_status: row.get(11)?,
                latest_status: row.get(12)?,
                latest_observed_at: row.get(13)?,
                is_stale: row.get::<_, i64>(14)? != 0,
                open_incident_count: row.get(15)?,
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
                thresholds: serde_json::from_str(&row.get::<_, String>(18)?)
                    .unwrap_or_default(),
            })
        },
    )
    .map_err(|error| match error {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Monitor definition not found: {id}"))
        }
        other => AppError::Database(other),
    })
}

fn create_monitor(
    conn: &Connection,
    request: &CreateMonitorRequest,
) -> Result<MonitorDefinition, AppError> {
    let (display_name, interface_name, thresholds) = validate_monitor_request(request)?;
    let protocol: String = conn
        .query_row(
            "SELECT protocol FROM sessions WHERE id = ?1",
            params![request.session_id],
            |row| row.get(0),
        )
        .map_err(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound("Monitoring session not found".into())
            }
            other => AppError::Database(other),
        })?;
    if protocol != "ssh" {
        return Err(AppError::Validation(
            "Monitoring requires a saved SSH session".into(),
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let thresholds_json = serde_json::to_string(&thresholds)
        .map_err(|error| AppError::Validation(format!("Invalid monitoring thresholds: {error}")))?;
    conn.execute(
        "INSERT INTO monitor_definitions
         (id, session_id, provider_id, monitor_kind, interface_name, display_name, interval_seconds, retention_hours, enabled, created_at, updated_at, thresholds_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9, ?9, ?10)",
        params![
            id,
            request.session_id,
            request.provider_id,
            request.monitor_kind,
            interface_name,
            display_name,
            request.interval_seconds,
            request.retention_hours,
            now,
            thresholds_json,
        ],
    )
    .map_err(|error| match error {
        rusqlite::Error::SqliteFailure(ref failure, _)
            if failure.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            AppError::Validation("This session already has that monitor".into())
        }
        other => AppError::Database(other),
    })?;
    monitor_by_id(conn, &id)
}

#[tauri::command]
pub fn create_monitor_definition(
    db: State<'_, Database>,
    request: CreateMonitorRequest,
) -> Result<MonitorDefinition, AppError> {
    create_monitor(&db.conn(), &request)
}

#[tauri::command]
pub fn get_monitor_definitions(
    db: State<'_, Database>,
) -> Result<Vec<MonitorDefinition>, AppError> {
    let conn = db.conn();
    let mut statement =
        conn.prepare("SELECT id FROM monitor_definitions ORDER BY display_name COLLATE NOCASE")?;
    let ids = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    ids.iter().map(|id| monitor_by_id(&conn, id)).collect()
}

#[tauri::command]
pub fn set_monitor_enabled(
    db: State<'_, Database>,
    id: String,
    enabled: bool,
) -> Result<MonitorDefinition, AppError> {
    uuid::Uuid::parse_str(&id)
        .map_err(|_| AppError::Validation("Invalid monitor identifier".into()))?;
    let conn = db.conn();
    let changed = conn.execute(
        "UPDATE monitor_definitions SET enabled = ?1, updated_at = ?2 WHERE id = ?3",
        params![enabled as i32, chrono::Utc::now().to_rfc3339(), id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "Monitor definition not found: {id}"
        )));
    }
    monitor_by_id(&conn, &id)
}

#[tauri::command]
pub fn set_monitor_interval(
    db: State<'_, Database>,
    id: String,
    interval_seconds: u32,
) -> Result<MonitorDefinition, AppError> {
    uuid::Uuid::parse_str(&id)
        .map_err(|_| AppError::Validation("Invalid monitor identifier".into()))?;
    if !(MIN_INTERVAL_SECONDS..=MAX_INTERVAL_SECONDS).contains(&interval_seconds) {
        return Err(AppError::Validation(format!(
            "Monitor interval must be between {MIN_INTERVAL_SECONDS} and {MAX_INTERVAL_SECONDS} seconds"
        )));
    }
    let conn = db.conn();
    let changed = conn.execute(
        "UPDATE monitor_definitions SET interval_seconds = ?1, updated_at = ?2 WHERE id = ?3",
        params![interval_seconds, chrono::Utc::now().to_rfc3339(), id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "Monitor definition not found: {id}"
        )));
    }
    monitor_by_id(&conn, &id)
}

#[tauri::command]
pub fn delete_monitor_definition(db: State<'_, Database>, id: String) -> Result<(), AppError> {
    uuid::Uuid::parse_str(&id)
        .map_err(|_| AppError::Validation("Invalid monitor identifier".into()))?;
    let deleted = db
        .conn()
        .execute("DELETE FROM monitor_definitions WHERE id = ?1", params![id])?;
    if deleted == 0 {
        return Err(AppError::NotFound(format!(
            "Monitor definition not found: {id}"
        )));
    }
    Ok(())
}

fn load_monitor_run_config(conn: &Connection, id: &str) -> Result<MonitorRunConfig, AppError> {
    let mut config = conn
        .query_row(
                    "SELECT m.id, m.session_id, m.provider_id, m.monitor_kind, s.host, s.port, COALESCE(s.username, ''), s.authentication_method,
                    s.credential_profile_id, s.private_key_reference, m.interface_name, m.retention_hours, m.thresholds_json
             FROM monitor_definitions m JOIN sessions s ON s.id = m.session_id
             WHERE m.id = ?1 AND m.enabled = 1",
            params![id],
            |row| {
                Ok(MonitorRunConfig {
                    monitor_id: row.get(0)?,
                    session_id: row.get(1)?,
                    provider_id: row.get(2)?,
                    monitor_kind: row.get(3)?,
                    host: row.get(4)?,
                    port: row.get(5)?,
                    username: row.get(6)?,
                    authentication_method: row.get(7)?,
                    credential_profile_id: row.get(8)?,
                    private_key_reference: row.get(9)?,
                    jump_host_ids: Vec::new(),
                    interface_name: row.get(10)?,
                    retention_hours: row.get(11)?,
                    thresholds: serde_json::from_str(&row.get::<_, String>(12)?)
                        .unwrap_or_default(),
                })
            },
        )
        .map_err(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound("Enabled monitor definition not found".into())
            }
            other => AppError::Database(other),
        })?;
    let mut statement = conn.prepare(
        "SELECT jump_session_id FROM session_jump_hosts
         WHERE session_id = (SELECT session_id FROM monitor_definitions WHERE id = ?1)
         ORDER BY position",
    )?;
    config.jump_host_ids = statement
        .query_map(params![id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(config)
}

fn acquire_monitor_run_lease<'a>(
    db: &'a Database,
    config: &MonitorRunConfig,
) -> Result<MonitorRunLease<'a>, AppError> {
    let now = chrono::Utc::now();
    let stale_before =
        (now - chrono::Duration::minutes(MONITOR_LEASE_TIMEOUT_MINUTES)).to_rfc3339();
    let changed = db.conn().execute(
        "INSERT INTO monitor_run_leases (session_id, monitor_id, started_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(session_id) DO UPDATE SET monitor_id = excluded.monitor_id, started_at = excluded.started_at
         WHERE monitor_run_leases.started_at <= ?4",
        params![config.session_id, config.monitor_id, now.to_rfc3339(), stale_before],
    )?;
    if changed == 0 {
        return Err(AppError::Generic(
            "A Network Health check is already running for this saved session".into(),
        ));
    }
    Ok(MonitorRunLease {
        db,
        session_id: config.session_id.clone(),
        monitor_id: config.monitor_id.clone(),
    })
}

fn is_transient_ssh_error(error: &AppError) -> bool {
    let AppError::Ssh(message) = error else {
        return false;
    };
    let message = message.to_ascii_lowercase();
    [
        "unable to exchange encryption keys",
        "session(-8)",
        "timed out",
        "timeout",
        "connection reset",
        "connection aborted",
        "broken pipe",
        "temporarily unavailable",
        "tcp connection",
    ]
    .iter()
    .any(|needle| message.contains(needle))
        && !message.contains("authentication")
        && !message.contains("host key")
}

fn retry_delay(monitor_id: &str, attempt: usize) -> Duration {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    monitor_id.hash(&mut hasher);
    attempt.hash(&mut hasher);
    let jitter_ms = hasher.finish() % 200;
    Duration::from_millis(250 * (1_u64 << attempt) + jitter_ms)
}

async fn open_monitor_connection(
    db: &Database,
    config: &MonitorRunConfig,
    host: &str,
) -> Result<crate::terminal::StandaloneSshConnection, AppError> {
    for attempt in 0..MAX_SSH_ATTEMPTS {
        let authentication = super::terminal::resolve_ssh_authentication(
            db,
            &config.authentication_method,
            config.credential_profile_id.as_deref(),
            config.private_key_reference.as_deref(),
            "",
        )?;
        let jump_hosts = super::terminal::resolve_jump_hosts(db, &config.jump_host_ids)?;
        match crate::terminal::open_trusted_ssh_connection(
            db,
            host.to_string(),
            config.port,
            config.username.clone(),
            authentication,
            jump_hosts,
        )
        .await
        {
            Ok(connection) => return Ok(connection),
            Err(error) if is_transient_ssh_error(&error) && attempt + 1 < MAX_SSH_ATTEMPTS => {
                log::warn!(
                    "Transient monitor SSH transport failure for monitor {}; retrying attempt {} of {}",
                    config.monitor_id,
                    attempt + 2,
                    MAX_SSH_ATTEMPTS
                );
                tokio::time::sleep(retry_delay(&config.monitor_id, attempt)).await;
            }
            Err(AppError::Ssh(message))
                if is_transient_ssh_error(&AppError::Ssh(message.clone())) =>
            {
                return Err(AppError::Ssh(format!(
                    "Monitor transport failed after {MAX_SSH_ATTEMPTS} attempts: {message}. Check device SSH connection limits, reachability, and supported key-exchange algorithms"
                )));
            }
            Err(error) => return Err(error),
        }
    }
    unreachable!("the bounded SSH retry loop always returns")
}

fn persist_sample(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
    duration_ms: i64,
    raw_output: &str,
    observations: &[InterfaceObservation],
    log_count: usize,
) -> Result<i64, AppError> {
    let down_count = observations
        .iter()
        .filter(|interface| {
            interface.admin_status.as_deref() != Some("disabled")
                && matches!(
                    interface.oper_status.as_deref(),
                    Some("down" | "notconnect" | "errdisabled")
                )
        })
        .count();
    let error_count = observations.iter().try_fold(0, |count, interface| {
        Ok::<_, AppError>(
            count
                + usize::from(interface_counters_increased(
                    conn,
                    &config.monitor_id,
                    interface,
                )?),
        )
    })?;
    let status = if observations.is_empty() {
        "unknown"
    } else if down_count > 0 {
        "critical"
    } else if error_count > 0 {
        "warning"
    } else {
        "healthy"
    };
    let summary = serde_json::json!({
        "interfaceCount": observations.len(),
        "downCount": down_count,
        "errorCount": error_count,
        "logCount": log_count,
    });
    conn.execute(
        "INSERT INTO monitor_samples (monitor_id, observed_at, status, duration_ms, summary_json, raw_output)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![config.monitor_id, observed_at, status, duration_ms, summary.to_string(), raw_output],
    )?;
    let sample_id = conn.last_insert_rowid();
    for interface in observations {
        conn.execute(
            "INSERT INTO interface_samples
             (sample_id, interface_name, admin_status, oper_status, speed_bps, input_rate_bps,
              output_rate_bps, input_errors, output_errors, input_discards, output_discards, neighbor, transceiver_status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![sample_id, interface.name, interface.admin_status, interface.oper_status,
                interface.speed_bps, interface.input_rate_bps, interface.output_rate_bps,
                interface.input_errors, interface.output_errors, interface.input_discards,
                interface.output_discards, interface.neighbor, interface.transceiver_status],
        )?;
    }
    update_interface_incident(conn, config, observed_at, down_count)?;
    update_interface_error_incident(conn, config, observed_at, error_count)?;
    resolve_execution_incident(conn, config, observed_at)?;
    conn.execute(
        "DELETE FROM monitor_samples WHERE monitor_id = ?1
         AND julianday(observed_at) < julianday(?2, '-' || ?3 || ' hours')",
        params![config.monitor_id, observed_at, config.retention_hours],
    )?;
    Ok(sample_id)
}

fn severity_rank(severity: Option<&str>) -> u8 {
    match severity {
        Some("critical") => 2,
        Some("warning") => 1,
        _ => 0,
    }
}

fn open_incident_exists(
    conn: &Connection,
    monitor_id: &str,
    fingerprint: &str,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM monitor_incidents
         WHERE monitor_id = ?1 AND fingerprint = ?2 AND state != 'resolved')",
        params![monitor_id, fingerprint],
        |row| row.get(0),
    )?)
}

fn threshold_severity(
    value: Option<f64>,
    warning: f64,
    critical: f64,
    incident_open: bool,
) -> Option<&'static str> {
    let value = value?;
    if value >= critical {
        Some("critical")
    } else if value >= warning || (incident_open && value >= (warning - 5.0).max(0.0)) {
        Some("warning")
    } else {
        None
    }
}

fn sensor_severity(sensor: &DeviceSensorObservation, incident_open: bool) -> Option<&'static str> {
    let reported = match sensor.status.as_str() {
        "critical" => Some("critical"),
        "warning" => Some("warning"),
        _ => None,
    };
    let measured = match (
        sensor.current_value,
        sensor.warning_threshold,
        sensor.critical_threshold,
    ) {
        (Some(value), Some(warning), Some(critical)) => {
            threshold_severity(Some(value), warning, critical, incident_open)
        }
        _ => None,
    };
    if severity_rank(reported) >= severity_rank(measured) {
        reported
    } else {
        measured
    }
}

fn sync_device_incident(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
    fingerprint: &str,
    severity: Option<&str>,
    title: &str,
    details: &str,
) -> Result<(), AppError> {
    if let Some(severity) = severity {
        let updated = conn.execute(
            "UPDATE monitor_incidents SET severity = ?1, title = ?2, details = ?3,
                    last_seen_at = ?4, occurrence_count = occurrence_count + 1
             WHERE monitor_id = ?5 AND fingerprint = ?6 AND state != 'resolved'",
            params![
                severity,
                title,
                details,
                observed_at,
                config.monitor_id,
                fingerprint
            ],
        )?;
        if updated == 0 {
            conn.execute(
                "INSERT INTO monitor_incidents
                 (id, monitor_id, fingerprint, severity, state, title, details, started_at, last_seen_at)
                 VALUES (?1, ?2, ?3, ?4, 'open', ?5, ?6, ?7, ?7)",
                params![
                    uuid::Uuid::new_v4().to_string(),
                    config.monitor_id,
                    fingerprint,
                    severity,
                    title,
                    details,
                    observed_at
                ],
            )?;
        }
    } else {
        conn.execute(
            "UPDATE monitor_incidents SET state = 'resolved', resolved_at = ?1, last_seen_at = ?1
             WHERE monitor_id = ?2 AND fingerprint = ?3 AND state != 'resolved'",
            params![observed_at, config.monitor_id, fingerprint],
        )?;
    }
    Ok(())
}

fn persist_device_sample(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
    duration_ms: i64,
    raw_output: &str,
    observation: &DeviceObservation,
) -> Result<i64, AppError> {
    let previous_uptime = conn
        .query_row(
            "SELECT device.uptime_seconds
             FROM device_samples device
             JOIN monitor_samples sample ON sample.id = device.sample_id
             WHERE sample.monitor_id = ?1 AND device.uptime_seconds IS NOT NULL
             ORDER BY sample.observed_at DESC, sample.id DESC LIMIT 1",
            params![config.monitor_id],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    let reboot_detected = matches!(
        (previous_uptime, observation.uptime_seconds),
        (Some(previous), Some(current)) if current < previous
    );

    let cpu_fingerprint = format!("{}:device-cpu", config.provider_id);
    let memory_fingerprint = format!("{}:device-memory", config.provider_id);
    let cpu_incident_open = open_incident_exists(conn, &config.monitor_id, &cpu_fingerprint)?;
    let memory_incident_open = open_incident_exists(conn, &config.monitor_id, &memory_fingerprint)?;
    let cpu_severity = threshold_severity(
        observation.cpu_percent,
        config.thresholds.cpu_warning_percent,
        config.thresholds.cpu_critical_percent,
        cpu_incident_open,
    );
    let memory_severity = threshold_severity(
        observation.memory_percent,
        config.thresholds.memory_warning_percent,
        config.thresholds.memory_critical_percent,
        memory_incident_open,
    );
    let cpu_health_severity = cpu_severity
        .or_else(|| (observation.cpu_percent.is_none() && cpu_incident_open).then_some("warning"));
    let memory_health_severity = memory_severity.or_else(|| {
        (observation.memory_percent.is_none() && memory_incident_open).then_some("warning")
    });
    let mut sensor_assessments = Vec::with_capacity(observation.sensors.len());
    for sensor in &observation.sensors {
        let fingerprint = format!(
            "{}:device-sensor:{}:{}",
            config.provider_id,
            sensor.kind.as_str(),
            sensor.name
        );
        let severity = sensor_severity(
            sensor,
            open_incident_exists(conn, &config.monitor_id, &fingerprint)?,
        );
        sensor_assessments.push((sensor, fingerprint, severity));
    }

    let worst_rank = sensor_assessments
        .iter()
        .map(|(_, _, severity)| severity_rank(*severity))
        .chain([
            severity_rank(cpu_health_severity),
            severity_rank(memory_health_severity),
        ])
        .max()
        .unwrap_or(0);
    let has_available_metrics = observation.cpu_percent.is_some()
        || observation.memory_percent.is_some()
        || observation.uptime_seconds.is_some()
        || !observation.sensors.is_empty();
    let status = if reboot_detected || worst_rank == 2 {
        "critical"
    } else if worst_rank == 1 {
        "warning"
    } else if has_available_metrics {
        "healthy"
    } else {
        "unknown"
    };
    let environment_status = match sensor_assessments
        .iter()
        .map(|(_, _, severity)| severity_rank(*severity))
        .max()
        .unwrap_or(0)
    {
        2 => "critical",
        1 => "warning",
        _ if observation.sensors.is_empty() => "unknown",
        _ => "healthy",
    };
    let summary = serde_json::json!({
        "cpuPercent": observation.cpu_percent,
        "memoryPercent": observation.memory_percent,
        "uptimeSeconds": observation.uptime_seconds,
        "environmentStatus": environment_status,
        "sensorCount": observation.sensors.len(),
        "rebootDetected": reboot_detected,
        "unavailableMetrics": observation.unavailable_metrics,
    });
    conn.execute(
        "INSERT INTO monitor_samples (monitor_id, observed_at, status, duration_ms, summary_json, raw_output)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            config.monitor_id,
            observed_at,
            status,
            duration_ms,
            summary.to_string(),
            raw_output
        ],
    )?;
    let sample_id = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO device_samples
         (sample_id, reachability_status, cpu_percent, memory_percent, memory_used_bytes,
          memory_available_bytes, uptime_seconds, environment_status, reboot_detected,
          unavailable_metrics_json)
         VALUES (?1, 'reachable', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            sample_id,
            observation.cpu_percent,
            observation.memory_percent,
            observation.memory_used_bytes,
            observation.memory_available_bytes,
            observation.uptime_seconds,
            environment_status,
            i64::from(reboot_detected),
            serde_json::to_string(&observation.unavailable_metrics).unwrap_or_else(|_| "[]".into())
        ],
    )?;
    for (sensor, _, severity) in &sensor_assessments {
        let persisted_status = severity.unwrap_or(sensor.status.as_str());
        conn.execute(
            "INSERT INTO device_sensor_samples
             (sample_id, sensor_type, sensor_name, status, current_value, unit,
              warning_threshold, critical_threshold, details_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                sample_id,
                sensor.kind.as_str(),
                sensor.name,
                persisted_status,
                sensor.current_value,
                sensor.unit,
                sensor.warning_threshold,
                sensor.critical_threshold,
                sensor.details.to_string()
            ],
        )?;
    }

    if observation.cpu_percent.is_some() {
        sync_device_incident(
            conn,
            config,
            observed_at,
            &cpu_fingerprint,
            cpu_severity,
            "High device CPU utilization",
            &format!("CPU utilization is {:?}%", observation.cpu_percent),
        )?;
    }
    if observation.memory_percent.is_some() {
        sync_device_incident(
            conn,
            config,
            observed_at,
            &memory_fingerprint,
            memory_severity,
            "High device memory utilization",
            &format!("Memory utilization is {:?}%", observation.memory_percent),
        )?;
    }
    for (sensor, fingerprint, severity) in sensor_assessments {
        sync_device_incident(
            conn,
            config,
            observed_at,
            &fingerprint,
            severity,
            &format!("{} sensor {}", sensor.kind.as_str(), sensor.name),
            &format!(
                "Sensor status is {} with value {:?} {:?}",
                sensor.status, sensor.current_value, sensor.unit
            ),
        )?;
    }
    if observation.uptime_seconds.is_some() {
        sync_device_incident(
            conn,
            config,
            observed_at,
            &format!("{}:device-reboot", config.provider_id),
            reboot_detected.then_some("critical"),
            "Device reboot detected",
            "Reported uptime decreased from the previous successful device sample",
        )?;
    }
    resolve_execution_incident(conn, config, observed_at)?;
    conn.execute(
        "DELETE FROM monitor_samples WHERE monitor_id = ?1
         AND julianday(observed_at) < julianday(?2, '-' || ?3 || ' hours')",
        params![config.monitor_id, observed_at, config.retention_hours],
    )?;
    Ok(sample_id)
}

fn interface_counters_increased(
    conn: &Connection,
    monitor_id: &str,
    current: &InterfaceObservation,
) -> Result<bool, AppError> {
    let previous = conn
        .query_row(
            "SELECT i.input_errors, i.output_errors, i.input_discards, i.output_discards
             FROM interface_samples i
             JOIN monitor_samples sample ON sample.id = i.sample_id
             WHERE sample.monitor_id = ?1 AND i.interface_name = ?2
             ORDER BY sample.observed_at DESC, sample.id DESC
             LIMIT 1",
            params![monitor_id, current.name],
            |row| {
                Ok([
                    row.get::<_, Option<i64>>(0)?.unwrap_or(0),
                    row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                    row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                    row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                ])
            },
        )
        .optional()?;
    let Some(previous) = previous else {
        return Ok(false);
    };
    let current = [
        current.input_errors.unwrap_or(0),
        current.output_errors.unwrap_or(0),
        current.input_discards.unwrap_or(0),
        current.output_discards.unwrap_or(0),
    ];
    Ok(current
        .iter()
        .zip(previous)
        .any(|(current, previous)| *current > previous))
}

fn persist_failed_sample(
    conn: &Connection,
    config: &MonitorRunConfig,
    started: Instant,
    error: &AppError,
) -> Result<(), AppError> {
    let observed_at = chrono::Utc::now().to_rfc3339();
    let duration_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
    let bounded_error = error.to_string().chars().take(2_048).collect::<String>();
    conn.execute(
        "INSERT INTO monitor_samples (monitor_id, observed_at, status, duration_ms, summary_json, error)
         VALUES (?1, ?2, 'failed', ?3, '{}', ?4)",
        params![config.monitor_id, observed_at, duration_ms, bounded_error],
    )?;
    update_execution_incident(conn, config, &observed_at)?;
    conn.execute(
        "DELETE FROM monitor_samples WHERE monitor_id = ?1
         AND julianday(observed_at) < julianday(?2, '-' || ?3 || ' hours')",
        params![config.monitor_id, observed_at, config.retention_hours],
    )?;
    Ok(())
}

fn update_execution_incident(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
) -> Result<(), AppError> {
    let fingerprint = format!("{}:monitor-execution-failed", config.provider_id);
    let existing = conn.query_row(
        "SELECT id FROM monitor_incidents
         WHERE monitor_id = ?1 AND fingerprint = ?2 AND state != 'resolved'",
        params![config.monitor_id, fingerprint],
        |row| row.get::<_, String>(0),
    );
    match existing {
        Ok(id) => {
            conn.execute(
                "UPDATE monitor_incidents SET last_seen_at = ?1,
                        occurrence_count = occurrence_count + 1,
                        details = 'The monitor could not collect a sample' WHERE id = ?2",
                params![observed_at, id],
            )?;
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            conn.execute(
                "INSERT INTO monitor_incidents
                 (id, monitor_id, fingerprint, severity, state, title, details, started_at, last_seen_at)
                 VALUES (?1, ?2, ?3, 'critical', 'open', 'Monitor collection failed',
                         'The monitor could not collect a sample', ?4, ?4)",
                params![
                    uuid::Uuid::new_v4().to_string(),
                    config.monitor_id,
                    fingerprint,
                    observed_at
                ],
            )?;
        }
        Err(error) => return Err(AppError::Database(error)),
    }
    Ok(())
}

fn resolve_execution_incident(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
) -> Result<(), AppError> {
    let fingerprint = format!("{}:monitor-execution-failed", config.provider_id);
    conn.execute(
        "UPDATE monitor_incidents SET state = 'resolved', resolved_at = ?1, last_seen_at = ?1
         WHERE monitor_id = ?2 AND fingerprint = ?3
           AND state != 'resolved'",
        params![observed_at, config.monitor_id, fingerprint],
    )?;
    Ok(())
}

fn update_interface_incident(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
    down_count: usize,
) -> Result<(), AppError> {
    let fingerprint = format!("{}:interfaces-down", config.provider_id);
    let existing = conn.query_row(
        "SELECT id FROM monitor_incidents WHERE monitor_id = ?1 AND fingerprint = ?2 AND state != 'resolved'",
        params![config.monitor_id, fingerprint],
        |row| row.get::<_, String>(0),
    );
    if down_count > 0 {
        match existing {
            Ok(id) => {
                conn.execute(
                    "UPDATE monitor_incidents SET last_seen_at = ?1, occurrence_count = occurrence_count + 1,
                            details = ?2 WHERE id = ?3",
                    params![observed_at, format!("{down_count} monitored interfaces are down"), id],
                )?;
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                conn.execute(
                    "INSERT INTO monitor_incidents
                     (id, monitor_id, fingerprint, severity, state, title, details, started_at, last_seen_at)
                     VALUES (?1, ?2, ?3, 'critical', 'open', 'Interfaces down', ?4, ?5, ?5)",
                    params![uuid::Uuid::new_v4().to_string(), config.monitor_id, fingerprint,
                        format!("{down_count} monitored interfaces are down"), observed_at],
                )?;
            }
            Err(error) => return Err(AppError::Database(error)),
        }
    } else if let Ok(id) = existing {
        conn.execute(
            "UPDATE monitor_incidents SET state = 'resolved', resolved_at = ?1, last_seen_at = ?1 WHERE id = ?2",
            params![observed_at, id],
        )?;
    }
    Ok(())
}

fn update_interface_error_incident(
    conn: &Connection,
    config: &MonitorRunConfig,
    observed_at: &str,
    error_count: usize,
) -> Result<(), AppError> {
    let fingerprint = format!("{}:interface-errors", config.provider_id);
    let existing = conn.query_row(
        "SELECT id FROM monitor_incidents WHERE monitor_id = ?1 AND fingerprint = ?2 AND state != 'resolved'",
        params![config.monitor_id, fingerprint],
        |row| row.get::<_, String>(0),
    );
    if error_count > 0 {
        let interface_name = config
            .interface_name
            .as_deref()
            .unwrap_or("monitored interface");
        let details = format!("{interface_name} reports nonzero error or discard counters");
        match existing {
            Ok(id) => {
                conn.execute(
                    "UPDATE monitor_incidents SET last_seen_at = ?1, occurrence_count = occurrence_count + 1,
                            details = ?2 WHERE id = ?3",
                    params![observed_at, details, id],
                )?;
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                conn.execute(
                    "INSERT INTO monitor_incidents
                     (id, monitor_id, fingerprint, severity, state, title, details, started_at, last_seen_at)
                     VALUES (?1, ?2, ?3, 'warning', 'open', 'Interface errors detected', ?4, ?5, ?5)",
                    params![uuid::Uuid::new_v4().to_string(), config.monitor_id, fingerprint, details, observed_at],
                )?;
            }
            Err(error) => return Err(AppError::Database(error)),
        }
    } else if let Ok(id) = existing {
        conn.execute(
            "UPDATE monitor_incidents SET state = 'resolved', resolved_at = ?1, last_seen_at = ?1 WHERE id = ?2",
            params![observed_at, id],
        )?;
    }
    Ok(())
}

pub(crate) async fn run_monitor_by_id(
    db: &Database,
    id: &str,
) -> Result<MonitorDefinition, AppError> {
    uuid::Uuid::parse_str(id)
        .map_err(|_| AppError::Validation("Invalid monitor identifier".into()))?;
    let config = load_monitor_run_config(&db.conn(), id)?;
    let _lease = acquire_monitor_run_lease(db, &config)?;
    let request_token = {
        let mut conn = db.conn();
        mark_monitor_run_started(&mut conn, id)?
    };
    let started = Instant::now();
    let result = execute_monitor(db, &config, started).await;
    match result {
        Ok(()) => {
            complete_monitor_run(&db.conn(), id, request_token.as_deref())?;
            monitor_by_id(&db.conn(), id)
        }
        Err(error) => {
            let conn = db.conn();
            match persist_failed_sample(&conn, &config, started, &error) {
                Ok(()) => complete_monitor_run(&conn, id, request_token.as_deref())?,
                Err(persist_error) => {
                    log::error!("Could not persist failed monitor sample: {persist_error}");
                }
            }
            Err(error)
        }
    }
}

fn mark_monitor_run_started(conn: &mut Connection, id: &str) -> Result<Option<String>, AppError> {
    let transaction = conn.transaction()?;
    let request_token = transaction
        .query_row(
            "SELECT requested_at FROM monitor_run_requests WHERE monitor_id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?;
    transaction.execute(
        "UPDATE monitor_definitions SET last_started_at = ?1 WHERE id = ?2",
        params![chrono::Utc::now().to_rfc3339(), id],
    )?;
    transaction.commit()?;
    Ok(request_token)
}

fn complete_monitor_run(
    conn: &Connection,
    id: &str,
    request_token: Option<&str>,
) -> Result<(), AppError> {
    if let Some(request_token) = request_token {
        conn.execute(
            "DELETE FROM monitor_run_requests WHERE monitor_id = ?1 AND requested_at = ?2",
            params![id, request_token],
        )?;
    }
    Ok(())
}

fn queue_monitor_run(conn: &Connection, id: &str) -> Result<MonitorDefinition, AppError> {
    uuid::Uuid::parse_str(id)
        .map_err(|_| AppError::Validation("Invalid monitor identifier".into()))?;
    let monitor = monitor_by_id(conn, id)?;
    if !monitor.enabled {
        return Err(AppError::Validation(
            "Enable the monitor before running it".into(),
        ));
    }
    let valid_session = conn.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM monitor_definitions monitor
            JOIN sessions session ON session.id = monitor.session_id
            WHERE monitor.id = ?1 AND session.protocol = 'ssh'
        )",
        params![id],
        |row| row.get::<_, bool>(0),
    )?;
    if !valid_session {
        return Err(AppError::Validation(
            "The monitor no longer references an available SSH session".into(),
        ));
    }
    conn.execute(
        "INSERT INTO monitor_run_requests (monitor_id, requested_at)
         VALUES (?1, ?2)
         ON CONFLICT(monitor_id) DO UPDATE SET requested_at = excluded.requested_at",
        params![id, chrono::Utc::now().to_rfc3339()],
    )?;
    monitor_by_id(conn, id)
}

async fn execute_monitor(
    db: &Database,
    config: &MonitorRunConfig,
    started: Instant,
) -> Result<(), AppError> {
    if config.username.trim().is_empty() {
        return Err(AppError::Validation(
            "The monitored SSH session requires a username".into(),
        ));
    }
    let host = super::terminal::validate_ssh_endpoint(&config.host, config.port)?;
    let connection = open_monitor_connection(db, config, &host).await?;
    if config.monitor_kind == "device" {
        let mut outputs = BTreeMap::new();
        let mut raw_sections = Vec::new();
        for command in crate::providers::device_monitor::commands(&config.provider_id)? {
            let output = super::diagnostics::execute_bounded_ssh_command(
                &connection.session,
                command.command,
                &AtomicBool::new(false),
            )
            .await;
            if output.status == "completed" {
                raw_sections.push(format!("{}:\n{}", command.metric, output.stdout));
                outputs.insert(command.metric.to_string(), output.stdout);
            } else {
                raw_sections.push(format!(
                    "{}: unavailable ({})",
                    command.metric,
                    output
                        .error
                        .unwrap_or_else(|| "provider command was not accepted".into())
                ));
            }
        }
        let observation = crate::providers::device_monitor::parse(&config.provider_id, &outputs)?;
        let observed_at = chrono::Utc::now().to_rfc3339();
        let duration_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
        persist_device_sample(
            &db.conn(),
            config,
            &observed_at,
            duration_ms,
            &raw_sections.join("\n\n"),
            &observation,
        )?;
        return Ok(());
    }
    if config.monitor_kind != "interfaces" {
        return Err(AppError::Validation(
            "The monitor has an unsupported scope".into(),
        ));
    }
    let commands = monitor_commands(&config.provider_id, config.interface_name.as_deref())?;
    let output = super::diagnostics::execute_bounded_ssh_command(
        &connection.session,
        &commands.interface,
        &AtomicBool::new(false),
    )
    .await;
    if output.status != "completed" {
        return Err(AppError::Ssh(
            output
                .error
                .unwrap_or_else(|| "Arista EOS monitor command failed".into()),
        ));
    }
    let interface_name = config.interface_name.as_deref().ok_or_else(|| {
        AppError::Validation("The monitor does not have an interface scope".into())
    })?;
    let observations =
        network_monitor::parse_interfaces(&config.provider_id, interface_name, &output.stdout)?;
    let log_output = super::diagnostics::execute_bounded_ssh_command(
        &connection.session,
        &commands.logs,
        &AtomicBool::new(false),
    )
    .await;
    let (relevant_logs, log_count) = normalize_log_output(log_output);
    let raw_output = format!(
        "Interface state:\n{}\n\nRelevant logs:\n{}",
        output.stdout, relevant_logs
    );
    let observed_at = chrono::Utc::now().to_rfc3339();
    let duration_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);
    persist_sample(
        &db.conn(),
        config,
        &observed_at,
        duration_ms,
        &raw_output,
        &observations,
        log_count,
    )?;
    Ok(())
}

fn normalize_log_output(output: super::diagnostics::BoundedSshOutput) -> (String, usize) {
    if output.status == "completed" {
        let count = output
            .stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count();
        return (output.stdout, count);
    }
    (
        format!(
            "Log collection unavailable: {}",
            output
                .error
                .unwrap_or_else(|| "Provider logging command failed".into())
        ),
        0,
    )
}

#[tauri::command]
pub fn run_monitor_now(db: State<'_, Database>, id: String) -> Result<MonitorDefinition, AppError> {
    queue_monitor_run(&db.conn(), &id)
}

#[cfg(test)]
mod tests {
    use rusqlite::params;
    use std::time::Instant;

    use super::{
        acquire_monitor_run_lease, complete_monitor_run, create_monitor, is_transient_ssh_error,
        load_monitor_run_config, mark_monitor_run_started, monitor_by_id, monitor_commands,
        normalize_log_output, persist_device_sample, persist_failed_sample, persist_sample,
        queue_monitor_run, run_monitor_by_id, CreateMonitorRequest, DeviceThresholds,
    };
    use crate::{
        providers::{
            arista_eos::parse_interfaces,
            device_monitor::{DeviceObservation, DeviceSensorObservation, SensorKind},
        },
        AppError, Database,
    };

    #[test]
    fn creates_only_allowlisted_bounded_ssh_monitors() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-monitoring-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        let conn = db.conn();
        conn.execute(
            "INSERT INTO sessions (id, name, host, port, protocol, authentication_method, created_at, updated_at)
             VALUES (?1, 'Leaf 1', '192.0.2.10', 22, 'ssh', 'password', datetime('now'), datetime('now'))",
            rusqlite::params![session_id],
        )
        .unwrap();
        let request = CreateMonitorRequest {
            session_id,
            provider_id: "arista-eos".into(),
            monitor_kind: "interfaces".into(),
            interface_name: Some("Ethernet15".into()),
            display_name: "Leaf interfaces".into(),
            interval_seconds: 60,
            retention_hours: 168,
            thresholds: None,
        };
        let monitor = create_monitor(&conn, &request).unwrap();
        assert_eq!(monitor.session_name, "Leaf 1");
        assert_eq!(monitor.interface_name.as_deref(), Some("Ethernet15"));
        assert!(monitor.enabled);
        assert!(create_monitor(&conn, &request).is_err());

        assert_eq!(
            monitor_commands("arista-eos", Some("Ethernet15")).unwrap(),
            crate::providers::network_monitor::MonitorCommands {
                interface: "show interfaces Ethernet15 | json".into(),
                logs: "show logging | grep Ethernet15".into(),
            }
        );
        assert!(monitor_commands("arista-eos", Some("Ethernet15 | reload")).is_err());
        assert!(monitor_commands("arista-eos", Some("Ethernet15; reload")).is_err());
        assert!(monitor_commands("arista-eos", Some("../../../etc/passwd")).is_err());
        assert!(monitor_commands("arista-eos", Some("-all")).is_err());
        assert!(monitor_commands("arista-eos", Some(&"a".repeat(65))).is_err());
        assert!(monitor_commands("arista-eos", None).is_err());

        let device_request = CreateMonitorRequest {
            session_id: request.session_id.clone(),
            provider_id: "arista-eos".into(),
            monitor_kind: "device".into(),
            interface_name: None,
            display_name: "Leaf device".into(),
            interval_seconds: 60,
            retention_hours: 168,
            thresholds: Some(DeviceThresholds {
                cpu_warning_percent: 75.0,
                cpu_critical_percent: 90.0,
                memory_warning_percent: 80.0,
                memory_critical_percent: 92.0,
            }),
        };
        let device_monitor = create_monitor(&conn, &device_request).unwrap();
        assert_eq!(device_monitor.monitor_kind, "device");
        assert_eq!(device_monitor.interface_name, None);
        assert_eq!(device_monitor.thresholds.cpu_warning_percent, 75.0);
        assert!(create_monitor(&conn, &device_request).is_err());

        let invalid_thresholds = CreateMonitorRequest {
            session_id: request.session_id.clone(),
            provider_id: "cisco-ios".into(),
            monitor_kind: "device".into(),
            interface_name: None,
            display_name: "Invalid thresholds".into(),
            interval_seconds: 60,
            retention_hours: 168,
            thresholds: Some(DeviceThresholds {
                cpu_warning_percent: 95.0,
                cpu_critical_percent: 90.0,
                ..DeviceThresholds::default()
            }),
        };
        assert!(create_monitor(&conn, &invalid_thresholds).is_err());

        drop(conn);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn serializes_monitor_runs_per_saved_session_and_recovers_stale_leases() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-monitor-lease-{}.db",
            uuid::Uuid::new_v4()
        ));
        let first_db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        let monitor_id = uuid::Uuid::new_v4().to_string();
        {
            let conn = first_db.conn();
            conn.execute(
                "INSERT INTO sessions (id, name, host, port, protocol, username, authentication_method, created_at, updated_at)
                 VALUES (?1, 'Leaf', '192.0.2.10', 22, 'ssh', 'admin', 'agent', datetime('now'), datetime('now'))",
                params![session_id],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO monitor_definitions
                 (id, session_id, provider_id, monitor_kind, interface_name, display_name, interval_seconds)
                 VALUES (?1, ?2, 'arista-eos', 'interfaces', 'Ethernet1', 'Port', 30)",
                params![monitor_id, session_id],
            )
            .unwrap();
        }
        let second_db = Database::new(&path).unwrap();
        let config = load_monitor_run_config(&first_db.conn(), &monitor_id).unwrap();
        let lease = acquire_monitor_run_lease(&first_db, &config).unwrap();
        assert!(acquire_monitor_run_lease(&second_db, &config).is_err());
        drop(lease);
        let replacement = acquire_monitor_run_lease(&second_db, &config).unwrap();
        drop(replacement);

        first_db
            .conn()
            .execute(
                "INSERT INTO monitor_run_leases (session_id, monitor_id, started_at)
             VALUES (?1, ?2, '2000-01-01T00:00:00Z')",
                params![session_id, monitor_id],
            )
            .unwrap();
        let recovered = acquire_monitor_run_lease(&second_db, &config).unwrap();
        drop(recovered);

        drop(second_db);
        drop(first_db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn retries_only_transient_ssh_transport_failures() {
        assert!(is_transient_ssh_error(&AppError::Ssh(
            "SSH handshake failed: [Session(-8)] Unable to exchange encryption keys".into()
        )));
        assert!(is_transient_ssh_error(&AppError::Ssh(
            "TCP connection timed out".into()
        )));
        assert!(!is_transient_ssh_error(&AppError::Ssh(
            "Authentication stage failed: password rejected".into()
        )));
        assert!(!is_transient_ssh_error(&AppError::Ssh(
            "Host key changed".into()
        )));
        assert!(!is_transient_ssh_error(&AppError::Validation(
            "Invalid host".into()
        )));
    }

    #[tokio::test]
    async fn queues_manual_runs_until_the_session_lease_is_acquired() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-monitor-queue-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        let monitor_id = uuid::Uuid::new_v4().to_string();
        {
            let conn = db.conn();
            conn.execute(
                "INSERT INTO sessions (id, name, host, protocol, authentication_method, created_at, updated_at)
                 VALUES (?1, 'Router', '192.0.2.10', 'ssh', 'agent', datetime('now'), datetime('now'))",
                params![session_id],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO monitor_definitions
                 (id, session_id, provider_id, monitor_kind, interface_name, display_name, interval_seconds)
                 VALUES (?1, ?2, 'cisco-ios', 'interfaces', 'GigabitEthernet1/0/1', 'WAN', 3600)",
                params![monitor_id, session_id],
            )
            .unwrap();

            let queued = queue_monitor_run(&conn, &monitor_id).unwrap();
            assert_eq!(queued.id, monitor_id);
            assert_eq!(queued.execution_status, "queued");
            queue_monitor_run(&conn, &monitor_id).unwrap();
        }
        let config = load_monitor_run_config(&db.conn(), &monitor_id).unwrap();
        let lease = acquire_monitor_run_lease(&db, &config).unwrap();
        assert_eq!(
            monitor_by_id(&db.conn(), &monitor_id)
                .unwrap()
                .execution_status,
            "running"
        );
        assert!(run_monitor_by_id(&db, &monitor_id).await.is_err());
        assert_eq!(
            db.conn()
                .query_row(
                    "SELECT COUNT(*) FROM monitor_run_requests WHERE monitor_id = ?1",
                    params![monitor_id],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        drop(lease);
        let request_token = mark_monitor_run_started(&mut db.conn(), &monitor_id)
            .unwrap()
            .unwrap();
        let (last_started_at, request_count): (Option<String>, i64) = db
            .conn()
            .query_row(
                "SELECT last_started_at,
                        (SELECT COUNT(*) FROM monitor_run_requests WHERE monitor_id = ?1)
                 FROM monitor_definitions WHERE id = ?1",
                params![monitor_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert!(last_started_at.is_some());
        assert_eq!(request_count, 1);
        let newer_request = "2099-01-01T00:00:00Z";
        db.conn()
            .execute(
                "UPDATE monitor_run_requests SET requested_at = ?1 WHERE monitor_id = ?2",
                params![newer_request, monitor_id],
            )
            .unwrap();
        complete_monitor_run(&db.conn(), &monitor_id, Some(&request_token)).unwrap();
        let request_count = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM monitor_run_requests WHERE monitor_id = ?1",
                params![monitor_id],
                |row| row.get::<_, i64>(0),
            )
            .unwrap();
        assert_eq!(request_count, 1);
        complete_monitor_run(&db.conn(), &monitor_id, Some(newer_request)).unwrap();
        let request_count = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM monitor_run_requests WHERE monitor_id = ?1",
                params![monitor_id],
                |row| row.get::<_, i64>(0),
            )
            .unwrap();
        assert_eq!(request_count, 0);

        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn accepts_empty_matching_logs_without_failing_the_sample() {
        let (logs, count) = normalize_log_output(super::super::diagnostics::BoundedSshOutput {
            status: "completed",
            stdout: String::new(),
            stderr: String::new(),
            exit_code: Some(0),
            truncated: false,
            error: None,
        });
        assert!(logs.is_empty());
        assert_eq!(count, 0);
    }

    #[test]
    fn persists_normalized_samples_incident_lifecycle_and_retention() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-monitor-samples-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        let monitor_id = {
            let conn = db.conn();
            conn.execute(
                "INSERT INTO sessions (id, name, host, port, protocol, username, authentication_method, created_at, updated_at)
                 VALUES (?1, 'Leaf 1', '192.0.2.10', 22, 'ssh', 'admin', 'agent', datetime('now'), datetime('now'))",
                rusqlite::params![session_id],
            ).unwrap();
            create_monitor(
                &conn,
                &CreateMonitorRequest {
                    session_id,
                    provider_id: "arista-eos".into(),
                    monitor_kind: "interfaces".into(),
                    interface_name: Some("Ethernet1".into()),
                    display_name: "Leaf interfaces".into(),
                    interval_seconds: 60,
                    retention_hours: 24,
                    thresholds: None,
                },
            )
            .unwrap()
            .id
        };
        let config = load_monitor_run_config(&db.conn(), &monitor_id).unwrap();
        let observed_at = chrono::Utc::now().to_rfc3339();
        let old_observed_at = (chrono::Utc::now() - chrono::Duration::hours(25)).to_rfc3339();
        db.conn()
            .execute(
                "INSERT INTO monitor_samples (monitor_id, observed_at, status, duration_ms)
             VALUES (?1, ?2, 'healthy', 1)",
                rusqlite::params![monitor_id, old_observed_at],
            )
            .unwrap();
        let down = parse_interfaces(
            r#"{"interfaces":{"Ethernet1":{"adminStatus":"enabled","lineProtocolStatus":"down","interfaceCounters":{"inErrors":2}}}}"#,
        ).unwrap();
        persist_sample(&db.conn(), &config, &observed_at, 12, "{}", &down, 2).unwrap();
        persist_sample(&db.conn(), &config, &observed_at, 13, "{}", &down, 2).unwrap();
        let healthy = parse_interfaces(
            r#"{"interfaces":{"Ethernet1":{"adminStatus":"enabled","lineProtocolStatus":"up","interfaceCounters":{"inErrors":2}}}}"#,
        ).unwrap();
        persist_sample(&db.conn(), &config, &observed_at, 14, "{}", &healthy, 0).unwrap();
        let increased = parse_interfaces(
            r#"{"interfaces":{"Ethernet1":{"adminStatus":"enabled","lineProtocolStatus":"up","interfaceCounters":{"inErrors":3}}}}"#,
        ).unwrap();
        persist_sample(&db.conn(), &config, &observed_at, 15, "{}", &increased, 0).unwrap();
        persist_sample(&db.conn(), &config, &observed_at, 16, "{}", &increased, 0).unwrap();

        let conn = db.conn();
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM monitor_samples WHERE monitor_id = ?1",
                rusqlite::params![monitor_id],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            5
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM interface_samples WHERE interface_name = 'Ethernet1'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            5
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM monitor_incidents
                 WHERE monitor_id = ?1 AND state = 'resolved' AND occurrence_count = 2",
                rusqlite::params![monitor_id],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            1
        );
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM monitor_incidents
                 WHERE monitor_id = ?1 AND state = 'resolved'",
                rusqlite::params![monitor_id],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            2
        );
        assert_eq!(
            conn.query_row(
                "SELECT status FROM monitor_samples WHERE monitor_id = ?1 ORDER BY id DESC LIMIT 1",
                rusqlite::params![monitor_id],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
            "healthy"
        );
        assert_eq!(
            conn.query_row(
                "SELECT json_extract(summary_json, '$.logCount') FROM monitor_samples
                 WHERE monitor_id = ?1 ORDER BY id LIMIT 1",
                rusqlite::params![monitor_id],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            2
        );
        drop(conn);

        db.conn()
            .execute(
                "UPDATE monitor_samples SET observed_at = datetime('now', '-10 minutes')
                 WHERE monitor_id = ?1",
                rusqlite::params![monitor_id],
            )
            .unwrap();
        let stale = monitor_by_id(&db.conn(), &monitor_id).unwrap();
        assert_eq!(stale.latest_status.as_deref(), Some("unknown"));
        assert!(stale.is_stale);

        let long_error = AppError::Validation("x".repeat(3_000));
        persist_failed_sample(&db.conn(), &config, Instant::now(), &long_error).unwrap();
        let failure: (String, i64) = db.conn().query_row(
            "SELECT status, length(error) FROM monitor_samples WHERE monitor_id = ?1 ORDER BY id DESC LIMIT 1",
            rusqlite::params![monitor_id], |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
        assert_eq!(failure, ("failed".into(), 2_048));

        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn persists_device_health_with_hysteresis_recovery_and_reboot_detection() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-device-monitor-samples-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        let monitor_id = {
            let conn = db.conn();
            conn.execute(
                "INSERT INTO sessions (id, name, host, port, protocol, username, authentication_method, created_at, updated_at)
                 VALUES (?1, 'Core 1', '192.0.2.20', 22, 'ssh', 'admin', 'agent', datetime('now'), datetime('now'))",
                params![session_id],
            )
            .unwrap();
            create_monitor(
                &conn,
                &CreateMonitorRequest {
                    session_id,
                    provider_id: "arista-eos".into(),
                    monitor_kind: "device".into(),
                    interface_name: None,
                    display_name: "Core device".into(),
                    interval_seconds: 60,
                    retention_hours: 24,
                    thresholds: None,
                },
            )
            .unwrap()
            .id
        };
        let config = load_monitor_run_config(&db.conn(), &monitor_id).unwrap();
        let sensor = DeviceSensorObservation {
            kind: SensorKind::Fan,
            name: "Fan1".into(),
            status: "healthy".into(),
            current_value: Some(7_200.0),
            unit: Some("rpm".into()),
            warning_threshold: None,
            critical_threshold: None,
            details: serde_json::json!({"status": "ok"}),
        };
        let observed_at = chrono::Utc::now().to_rfc3339();
        let first = DeviceObservation {
            cpu_percent: Some(85.0),
            memory_percent: Some(60.0),
            memory_used_bytes: Some(600),
            memory_available_bytes: Some(400),
            uptime_seconds: Some(1_000),
            sensors: vec![sensor],
            unavailable_metrics: Vec::new(),
        };
        persist_device_sample(&db.conn(), &config, &observed_at, 10, "fixture", &first).unwrap();
        let first_status: (String, i64) = db
            .conn()
            .query_row(
                "SELECT sample.status, device.reboot_detected FROM monitor_samples sample
                 JOIN device_samples device ON device.sample_id = sample.id
                 WHERE sample.monitor_id = ?1 ORDER BY sample.id DESC LIMIT 1",
                params![monitor_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(first_status, ("warning".into(), 0));

        let mut recovering = first;
        recovering.cpu_percent = None;
        recovering.unavailable_metrics = vec!["cpu".into()];
        persist_device_sample(
            &db.conn(),
            &config,
            &observed_at,
            10,
            "partial fixture",
            &recovering,
        )
        .unwrap();
        let unavailable_state: (String, String) = db
            .conn()
            .query_row(
                "SELECT sample.status, incident.state FROM monitor_samples sample
                 JOIN monitor_incidents incident ON incident.monitor_id = sample.monitor_id
                 WHERE sample.monitor_id = ?1 AND incident.fingerprint LIKE '%:device-cpu'
                 ORDER BY sample.id DESC LIMIT 1",
                params![monitor_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(unavailable_state, ("warning".into(), "open".into()));

        recovering.cpu_percent = Some(76.0);
        recovering.unavailable_metrics.clear();
        persist_device_sample(
            &db.conn(),
            &config,
            &observed_at,
            10,
            "fixture",
            &recovering,
        )
        .unwrap();
        assert_eq!(
            db.conn()
                .query_row(
                    "SELECT status FROM monitor_samples WHERE monitor_id = ?1 ORDER BY id DESC LIMIT 1",
                    params![monitor_id],
                    |row| row.get::<_, String>(0),
                )
                .unwrap(),
            "warning"
        );

        recovering.cpu_percent = Some(74.0);
        persist_device_sample(
            &db.conn(),
            &config,
            &observed_at,
            10,
            "fixture",
            &recovering,
        )
        .unwrap();
        let cpu_incident_state: String = db
            .conn()
            .query_row(
                "SELECT state FROM monitor_incidents WHERE monitor_id = ?1 AND fingerprint LIKE '%:device-cpu'",
                params![monitor_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(cpu_incident_state, "resolved");

        recovering.uptime_seconds = Some(50);
        persist_device_sample(
            &db.conn(),
            &config,
            &observed_at,
            10,
            "fixture",
            &recovering,
        )
        .unwrap();
        let reboot: (String, i64) = db
            .conn()
            .query_row(
                "SELECT sample.status, device.reboot_detected FROM monitor_samples sample
                 JOIN device_samples device ON device.sample_id = sample.id
                 WHERE sample.monitor_id = ?1 ORDER BY sample.id DESC LIMIT 1",
                params![monitor_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(reboot, ("critical".into(), 1));
        assert_eq!(
            db.conn()
                .query_row(
                    "SELECT COUNT(*) FROM device_sensor_samples sensor
                     JOIN monitor_samples sample ON sample.id = sensor.sample_id
                     WHERE sample.monitor_id = ?1",
                    params![monitor_id],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            5
        );

        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn failed_run_persists_one_failed_sample() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-monitor-failure-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        let monitor_id = {
            let conn = db.conn();
            conn.execute(
                "INSERT INTO sessions (id, name, host, port, protocol, authentication_method, created_at, updated_at)
                 VALUES (?1, 'Incomplete', '192.0.2.10', 22, 'ssh', 'agent', datetime('now'), datetime('now'))",
                rusqlite::params![session_id],
            ).unwrap();
            create_monitor(
                &conn,
                &CreateMonitorRequest {
                    session_id,
                    provider_id: "arista-eos".into(),
                    monitor_kind: "interfaces".into(),
                    interface_name: Some("Ethernet1".into()),
                    display_name: "Incomplete monitor".into(),
                    interval_seconds: 60,
                    retention_hours: 24,
                    thresholds: None,
                },
            )
            .unwrap()
            .id
        };

        assert!(run_monitor_by_id(&db, &monitor_id).await.is_err());
        assert_eq!(
            db.conn().query_row(
                "SELECT COUNT(*) FROM monitor_samples WHERE monitor_id = ?1 AND status = 'failed'",
                rusqlite::params![monitor_id],
                |row| row.get::<_, i64>(0),
            ).unwrap(),
            1
        );

        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
