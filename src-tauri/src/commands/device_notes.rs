use crate::db::Database;
use crate::error::AppError;
use rusqlite::{params, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use tauri::State;

const MAX_NOTE_LENGTH: usize = 10_000;
const MAX_SEARCH_LENGTH: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceNote {
    pub id: String,
    pub session_id: String,
    pub content: String,
    pub completed: bool,
    pub pinned: bool,
    pub priority: String,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceNoteRequest {
    pub session_id: String,
    pub content: String,
    pub priority: Option<String>,
    pub due_date: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceNoteRequest {
    pub id: String,
    pub content: Option<String>,
    pub completed: Option<bool>,
    pub pinned: Option<bool>,
    pub priority: Option<String>,
    pub due_date: Option<String>,
    #[serde(default)]
    pub clear_due_date: bool,
}

#[tauri::command]
pub fn create_device_note(
    db: State<'_, Database>,
    request: CreateDeviceNoteRequest,
) -> Result<DeviceNote, AppError> {
    create_note(&db, request)
}

#[tauri::command]
pub fn get_device_notes(
    db: State<'_, Database>,
    session_id: Option<String>,
) -> Result<Vec<DeviceNote>, AppError> {
    list_notes(&db, session_id.as_deref())
}

#[tauri::command]
pub fn update_device_note(
    db: State<'_, Database>,
    request: UpdateDeviceNoteRequest,
) -> Result<DeviceNote, AppError> {
    update_note(&db, request)
}

#[tauri::command]
pub fn delete_device_note(db: State<'_, Database>, id: String) -> Result<(), AppError> {
    delete_note(&db, &id)
}

#[tauri::command]
pub fn search_device_notes(
    db: State<'_, Database>,
    query: String,
    session_id: Option<String>,
) -> Result<Vec<DeviceNote>, AppError> {
    search_notes(&db, &query, session_id.as_deref())
}

fn create_note(db: &Database, request: CreateDeviceNoteRequest) -> Result<DeviceNote, AppError> {
    validate_uuid(&request.session_id, "session ID")?;
    let content = validate_content(&request.content)?;
    let priority = validate_priority(request.priority.as_deref().unwrap_or("normal"))?;
    let due_date = validate_due_date(request.due_date.as_deref())?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let conn = db.conn();
    let session_exists = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sessions WHERE id = ?1)",
        params![request.session_id],
        |row| row.get::<_, bool>(0),
    )?;
    if !session_exists {
        return Err(AppError::NotFound("Session not found".into()));
    }
    conn.execute(
        "INSERT INTO device_notes (id, session_id, content, priority, due_date, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, request.session_id, content, priority, due_date, now],
    )?;
    get_note(&conn, &id)
}

fn list_notes(db: &Database, session_id: Option<&str>) -> Result<Vec<DeviceNote>, AppError> {
    if let Some(id) = session_id {
        validate_uuid(id, "session ID")?;
    }
    let conn = db.conn();
    let mut statement = conn.prepare(
        "SELECT id, session_id, content, completed, pinned, priority, due_date, created_at, updated_at
         FROM device_notes
         WHERE (?1 IS NULL OR session_id = ?1)
         ORDER BY pinned DESC, completed ASC, due_date IS NULL, due_date ASC, updated_at DESC",
    )?;
    let rows = statement.query_map(params![session_id], map_note)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

fn update_note(db: &Database, request: UpdateDeviceNoteRequest) -> Result<DeviceNote, AppError> {
    validate_uuid(&request.id, "note ID")?;
    let content = request
        .content
        .as_deref()
        .map(validate_content)
        .transpose()?;
    let priority = request
        .priority
        .as_deref()
        .map(validate_priority)
        .transpose()?;
    let due_date = validate_due_date(request.due_date.as_deref())?;
    let now = chrono::Utc::now().to_rfc3339();
    let conn = db.conn();
    let changed = conn.execute(
        "UPDATE device_notes SET
            content = COALESCE(?2, content),
            completed = COALESCE(?3, completed),
            pinned = COALESCE(?4, pinned),
            priority = COALESCE(?5, priority),
            due_date = CASE WHEN ?7 THEN NULL ELSE COALESCE(?6, due_date) END,
            updated_at = ?8
         WHERE id = ?1",
        params![
            request.id,
            content,
            request.completed,
            request.pinned,
            priority,
            due_date,
            request.clear_due_date,
            now,
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("Device note not found".into()));
    }
    get_note(&conn, &request.id)
}

fn delete_note(db: &Database, id: &str) -> Result<(), AppError> {
    validate_uuid(id, "note ID")?;
    let changed = db
        .conn()
        .execute("DELETE FROM device_notes WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound("Device note not found".into()));
    }
    Ok(())
}

fn search_notes(
    db: &Database,
    query: &str,
    session_id: Option<&str>,
) -> Result<Vec<DeviceNote>, AppError> {
    if query.trim().is_empty() || query.chars().count() > MAX_SEARCH_LENGTH {
        return Err(AppError::Validation(format!(
            "Search must contain 1 to {MAX_SEARCH_LENGTH} characters"
        )));
    }
    if let Some(id) = session_id {
        validate_uuid(id, "session ID")?;
    }
    let terms = query
        .split_whitespace()
        .filter(|term| !term.is_empty())
        .take(20)
        .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return Err(AppError::Validation("Search contains no terms".into()));
    }
    let fts_query = terms.join(" AND ");
    let conn = db.conn();
    let mut statement = conn.prepare(
        "SELECT n.id, n.session_id, n.content, n.completed, n.pinned, n.priority, n.due_date, n.created_at, n.updated_at
         FROM device_notes_fts f
         JOIN device_notes n ON n.id = f.note_id
         WHERE device_notes_fts MATCH ?1 AND (?2 IS NULL OR n.session_id = ?2)
         ORDER BY n.pinned DESC, n.completed ASC, rank",
    )?;
    let rows = statement.query_map(params![fts_query, session_id], map_note)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

fn get_note(conn: &rusqlite::Connection, id: &str) -> Result<DeviceNote, AppError> {
    conn.query_row(
        "SELECT id, session_id, content, completed, pinned, priority, due_date, created_at, updated_at
         FROM device_notes WHERE id = ?1",
        params![id],
        map_note,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound("Device note not found".into()))
}

fn map_note(row: &Row<'_>) -> rusqlite::Result<DeviceNote> {
    Ok(DeviceNote {
        id: row.get(0)?,
        session_id: row.get(1)?,
        content: row.get(2)?,
        completed: row.get(3)?,
        pinned: row.get(4)?,
        priority: row.get(5)?,
        due_date: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

fn validate_uuid(value: &str, label: &str) -> Result<(), AppError> {
    uuid::Uuid::parse_str(value)
        .map(|_| ())
        .map_err(|_| AppError::Validation(format!("Invalid {label}")))
}

fn validate_content(value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    let length = trimmed.chars().count();
    if length == 0 || length > MAX_NOTE_LENGTH {
        return Err(AppError::Validation(format!(
            "Note must contain 1 to {MAX_NOTE_LENGTH} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_priority(value: &str) -> Result<String, AppError> {
    match value {
        "low" | "normal" | "high" | "critical" => Ok(value.to_string()),
        _ => Err(AppError::Validation("Invalid note priority".into())),
    }
}

fn validate_due_date(value: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Due date must use YYYY-MM-DD".into()))?;
    Ok(Some(value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{
        create_note, delete_note, list_notes, search_notes, update_note, CreateDeviceNoteRequest,
        UpdateDeviceNoteRequest,
    };
    use crate::db::Database;
    use rusqlite::params;

    fn test_database() -> (Database, std::path::PathBuf, String) {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-device-notes-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let session_id = uuid::Uuid::new_v4().to_string();
        db.conn()
            .execute(
                "INSERT INTO sessions (id, name, host, port, protocol, authentication_method, created_at, updated_at)
                 VALUES (?1, 'Core switch', '192.0.2.1', 22, 'ssh', 'password', datetime('now'), datetime('now'))",
                params![session_id],
            )
            .unwrap();
        (db, path, session_id)
    }

    #[test]
    fn creates_updates_searches_and_deletes_notes() {
        let (db, path, session_id) = test_database();
        let note = create_note(
            &db,
            CreateDeviceNoteRequest {
                session_id: session_id.clone(),
                content: " Replace failed power supply ".into(),
                priority: Some("critical".into()),
                due_date: Some("2026-07-12".into()),
            },
        )
        .unwrap();
        assert_eq!(note.content, "Replace failed power supply");
        assert_eq!(
            list_notes(&db, Some(&session_id)).unwrap(),
            vec![note.clone()]
        );
        assert_eq!(
            search_notes(&db, "power supply", None).unwrap(),
            vec![note.clone()]
        );

        let updated = update_note(
            &db,
            UpdateDeviceNoteRequest {
                id: note.id.clone(),
                content: Some("Verify replacement fan".into()),
                completed: Some(true),
                pinned: Some(true),
                priority: Some("high".into()),
                due_date: None,
                clear_due_date: true,
            },
        )
        .unwrap();
        assert!(updated.completed);
        assert!(updated.pinned);
        assert_eq!(updated.due_date, None);
        assert!(search_notes(&db, "replacement fan", None).is_ok());
        assert!(search_notes(&db, "power", None).unwrap().is_empty());
        delete_note(&db, &note.id).unwrap();
        assert!(list_notes(&db, None).unwrap().is_empty());
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_invalid_ids_content_priority_and_dates() {
        let (db, path, session_id) = test_database();
        for request in [
            CreateDeviceNoteRequest {
                session_id: "not-an-id".into(),
                content: "note".into(),
                priority: None,
                due_date: None,
            },
            CreateDeviceNoteRequest {
                session_id: session_id.clone(),
                content: " ".into(),
                priority: None,
                due_date: None,
            },
            CreateDeviceNoteRequest {
                session_id: session_id.clone(),
                content: "note".into(),
                priority: Some("urgent".into()),
                due_date: None,
            },
            CreateDeviceNoteRequest {
                session_id: session_id.clone(),
                content: "note".into(),
                priority: None,
                due_date: Some("tomorrow".into()),
            },
        ] {
            assert!(create_note(&db, request).is_err());
        }
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
