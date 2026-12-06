use std::time::Duration;

use futures_util::StreamExt;
use reqwest::header::{HeaderValue, ACCEPT, AUTHORIZATION};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use tauri::State;
use zeroize::Zeroizing;

use crate::credential_vault::{self, CredentialVault};
use crate::db::Database;
use crate::error::AppError;
use crate::providers::inventory::{self, InventoryDevice, InventoryProviderDescriptor};
use crate::providers::netbox;

const MAX_TOKEN_LENGTH: usize = 4096;
const MAX_QUERY_LENGTH: usize = 200;
const MAX_RESPONSE_BYTES: usize = 5 * 1024 * 1024;
const DEVICE_LIMIT: usize = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventorySource {
    id: String,
    provider_id: String,
    name: String,
    base_url: String,
    token_configured: bool,
    last_verified_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigureInventorySourceRequest {
    id: Option<String>,
    name: String,
    base_url: String,
    token: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryDevicePage {
    targets: Vec<crate::models::Session>,
    note_priorities: std::collections::HashMap<String, Vec<String>>,
    devices: Vec<InventoryDevice>,
    total: u64,
    truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventorySourceTestResult {
    reachable: bool,
    visible_device_count: u64,
    verified_at: String,
}

struct StoredSource {
    id: String,
    base_url: String,
    vault_reference: String,
}

#[tauri::command]
pub fn get_inventory_providers() -> Vec<InventoryProviderDescriptor> {
    inventory::providers().to_vec()
}

#[tauri::command]
pub fn get_inventory_sources(db: State<'_, Database>) -> Result<Vec<InventorySource>, AppError> {
    let conn = db.conn();
    let mut statement = conn.prepare(
        "SELECT id, provider_id, name, base_url, last_verified_at, created_at, updated_at, vault_reference
         FROM inventory_sources ORDER BY name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            InventorySource {
                id: row.get(0)?,
                provider_id: row.get(1)?,
                name: row.get(2)?,
                base_url: row.get(3)?,
                token_configured: false,
                last_verified_at: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            },
            row.get::<_, String>(7)?,
        ))
    })?;
    let vault = credential_vault::get_vault();
    rows.map(|row| {
        let (mut source, vault_reference) = row?;
        source.token_configured = vault
            .get_secret(&vault_reference)?
            .map(Zeroizing::new)
            .is_some();
        Ok(source)
    })
    .collect()
}

#[tauri::command]
pub fn configure_inventory_source(
    db: State<'_, Database>,
    request: ConfigureInventorySourceRequest,
) -> Result<InventorySource, AppError> {
    inventory::provider(netbox::PROVIDER_ID)?;
    let name = validate_name(&request.name)?;
    let base_url = netbox::normalize_base_url(&request.base_url)?;
    let replacement_token = request
        .token
        .map(|token| normalize_token(&token))
        .transpose()?;

    let now = chrono::Utc::now().to_rfc3339();
    if let Some(id) = request.id {
        validate_uuid(&id, "inventory source ID")?;
        let (vault_reference, created_at, previous_url) = db
            .conn()
            .query_row(
                "SELECT vault_reference, created_at, base_url FROM inventory_sources WHERE id = ?1 AND provider_id = 'netbox'",
                rusqlite::params![id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)),
            )
            .map_err(|_| AppError::NotFound("Inventory source not found".into()))?;
        if previous_url != base_url {
            return Err(AppError::Validation(
                "Add a new source for a different NetBox URL".into(),
            ));
        }
        let vault = credential_vault::get_vault();
        let previous_token = vault.get_secret(&vault_reference)?.map(Zeroizing::new);
        if let Some(token) = replacement_token.as_deref() {
            vault.store_secret(&vault_reference, token)?;
        }
        let result = db.conn().execute(
            "UPDATE inventory_sources SET name = ?1, base_url = ?2, updated_at = ?3 WHERE id = ?4",
            rusqlite::params![name, base_url, now, id],
        );
        if let Err(error) = result {
            if replacement_token.is_some() {
                match previous_token.as_deref() {
                    Some(token) => {
                        let _ = vault.store_secret(&vault_reference, token);
                    }
                    None => {
                        let _ = vault.delete_secret(&vault_reference);
                    }
                }
            }
            return Err(error.into());
        }
        return Ok(InventorySource {
            id,
            provider_id: netbox::PROVIDER_ID.into(),
            name,
            base_url,
            token_configured: replacement_token.is_some() || previous_token.is_some(),
            last_verified_at: None,
            created_at,
            updated_at: now,
        });
    }

    let token = replacement_token.ok_or_else(|| {
        AppError::Validation("A NetBox API token is required for a new source".into())
    })?;
    let id = uuid::Uuid::new_v4().to_string();
    let vault_reference = format!("inventory_netbox_{id}");
    let vault = credential_vault::get_vault();
    vault.store_secret(&vault_reference, token.as_str())?;
    let result = db.conn().execute(
        "INSERT INTO inventory_sources (id, provider_id, name, base_url, vault_reference, created_at, updated_at)
         VALUES (?1, 'netbox', ?2, ?3, ?4, ?5, ?5)",
        rusqlite::params![id, name, base_url, vault_reference, now],
    );
    if let Err(error) = result {
        let _ = vault.delete_secret(&vault_reference);
        return Err(error.into());
    }
    Ok(InventorySource {
        id,
        provider_id: netbox::PROVIDER_ID.into(),
        name,
        base_url,
        token_configured: true,
        last_verified_at: None,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn delete_inventory_source(db: State<'_, Database>, id: String) -> Result<(), AppError> {
    delete_inventory_source_with_vault(&db, &id, &credential_vault::get_vault())
}

fn delete_inventory_source_with_vault(
    db: &Database,
    id: &str,
    vault: &impl CredentialVault,
) -> Result<(), AppError> {
    validate_uuid(id, "inventory source ID")?;
    let vault_reference: String = db
        .conn()
        .query_row(
            "SELECT vault_reference FROM inventory_sources WHERE id = ?1",
            rusqlite::params![id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::NotFound("Inventory source not found".into()))?;
    let previous_token = vault.get_secret(&vault_reference)?.map(Zeroizing::new);
    vault.delete_secret(&vault_reference)?;
    let result = db.conn().execute(
        "DELETE FROM inventory_sources WHERE id = ?1",
        rusqlite::params![id],
    );
    if let Err(error) = result {
        if let Some(token) = previous_token.as_deref() {
            if let Err(restore_error) = vault.store_secret(&vault_reference, token) {
                log::warn!(
                    "Could not restore an inventory credential after database deletion failed: {restore_error}"
                );
            }
        }
        return Err(error.into());
    }
    Ok(())
}

#[tauri::command]
pub async fn test_inventory_source(
    db: State<'_, Database>,
    id: String,
) -> Result<InventorySourceTestResult, AppError> {
    let source = load_source(&db, &id)?;
    let page = fetch_devices(&source, None, 1).await?;
    let verified_at = chrono::Utc::now().to_rfc3339();
    db.conn().execute(
        "UPDATE inventory_sources SET last_verified_at = ?1, updated_at = ?1 WHERE id = ?2",
        rusqlite::params![verified_at, source.id],
    )?;
    Ok(InventorySourceTestResult {
        reachable: true,
        visible_device_count: page.total,
        verified_at,
    })
}

#[tauri::command]
pub async fn get_inventory_devices(
    db: State<'_, Database>,
    source_id: String,
    query: Option<String>,
) -> Result<InventoryDevicePage, AppError> {
    let query = validate_query(query.as_deref())?;
    let source = load_source(&db, &source_id)?;
    let page = fetch_devices(&source, query.as_deref(), DEVICE_LIMIT).await?;
    let (targets, note_priorities) = cache_targets(&db, &source, &page.devices)?;
    Ok(InventoryDevicePage {
        targets,
        note_priorities,
        devices: page.devices,
        total: page.total,
        truncated: page.truncated,
    })
}

type CatalogPage = (
    Vec<crate::models::Session>,
    std::collections::HashMap<String, Vec<String>>,
);

fn cache_targets(
    db: &Database,
    source: &StoredSource,
    devices: &[InventoryDevice],
) -> Result<CatalogPage, AppError> {
    let mut targets = Vec::with_capacity(devices.len());
    let mut priorities = std::collections::HashMap::new();
    let mut conn = db.conn();
    let transaction = conn.transaction()?;
    let current: bool = transaction.query_row(
        "SELECT EXISTS(SELECT 1 FROM inventory_sources WHERE id=?1 AND base_url=?2)",
        rusqlite::params![source.id, source.base_url],
        |row| row.get(0),
    )?;
    if !current {
        return Err(AppError::Validation(
            "Inventory source changed; refresh devices".into(),
        ));
    }
    {
        let mut insert = transaction.prepare("INSERT INTO sessions(id, name, host, authentication_method, inventory_source_id, inventory_external_id, device_type, vendor, model) VALUES (?1, ?2, ?3, 'manual', ?4, ?5, ?6, ?7, ?8) ON CONFLICT(inventory_source_id, inventory_external_id) DO UPDATE SET name=excluded.name, host=excluded.host, device_type=excluded.device_type, vendor=excluded.vendor, model=excluded.model RETURNING *")?;
        let mut levels = transaction.prepare(
            "SELECT DISTINCT priority FROM device_notes WHERE session_id=?1 AND completed=0",
        )?;
        for device in devices {
            let target = insert.query_row(
                rusqlite::params![
                    uuid::Uuid::new_v4().to_string(),
                    device.name,
                    device.host.as_deref().unwrap_or(""),
                    source.id,
                    device.external_id,
                    device.device_type,
                    device.vendor,
                    device.model
                ],
                super::sessions::row_to_session,
            )?;
            priorities.insert(
                device.external_id.clone(),
                levels
                    .query_map([&target.id], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<String>>>()?,
            );
            targets.push(target);
        }
    }
    transaction.commit()?;
    Ok((targets, priorities))
}

fn load_source(db: &Database, id: &str) -> Result<StoredSource, AppError> {
    validate_uuid(id, "inventory source ID")?;
    db.conn()
        .query_row(
            "SELECT id, base_url, vault_reference FROM inventory_sources WHERE id = ?1 AND provider_id = 'netbox'",
            rusqlite::params![id],
            |row| {
                Ok(StoredSource {
                    id: row.get(0)?,
                    base_url: row.get(1)?,
                    vault_reference: row.get(2)?,
                })
            },
        )
        .map_err(|_| AppError::NotFound("Inventory source not found".into()))
}

async fn fetch_devices(
    source: &StoredSource,
    query: Option<&str>,
    limit: usize,
) -> Result<netbox::NetBoxDevicePage, AppError> {
    let token = credential_vault::get_vault()
        .get_secret(&source.vault_reference)?
        .map(Zeroizing::new)
        .ok_or_else(|| AppError::CredentialVault("NetBox token is unavailable".into()))?;
    let authorization = authorization_header(token.as_str())?;
    let client = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .user_agent("SessionDock/NetBox")
        .build()
        .map_err(|_| AppError::Generic("NetBox client initialization failed".into()))?;
    let endpoint = netbox::devices_endpoint(&source.base_url, query, limit)?;
    let response = client
        .get(endpoint)
        .header(AUTHORIZATION, authorization)
        .header(ACCEPT, "application/json")
        .send()
        .await
        .map_err(|_| AppError::Generic("NetBox connection failed".into()))?;
    let status = response.status();
    if matches!(status, StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED) {
        return Err(netbox_denial(response).await);
    }
    if !status.is_success() {
        return Err(AppError::Generic(format!(
            "NetBox request failed with HTTP {status}"
        )));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(AppError::Validation(
            "NetBox device response is too large".into(),
        ));
    }
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| AppError::Generic("NetBox response read failed".into()))?;
        if body.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err(AppError::Validation(
                "NetBox device response is too large".into(),
            ));
        }
        body.extend_from_slice(&chunk);
    }
    netbox::parse_devices(&body, limit)
}

async fn netbox_denial(response: reqwest::Response) -> AppError {
    let status = response.status();
    let mut body = Zeroizing::new(Vec::new());
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        match chunk {
            Ok(bytes) if body.len().saturating_add(bytes.len()) <= 4096 => {
                body.extend_from_slice(&bytes)
            }
            _ => return netbox_forbidden_error(status, &[]),
        }
    }
    netbox_forbidden_error(status, &body)
}

fn netbox_forbidden_error(status: StatusCode, body: &[u8]) -> AppError {
    #[derive(Deserialize)]
    struct Denial<'a> {
        detail: &'a str,
    }
    let detail = serde_json::from_slice::<Denial>(body)
        .ok()
        .map(|denial| denial.detail);
    let message = match detail {
        Some("Invalid v1 token" | "Invalid v2 token" | "Invalid token") => "NetBox did not recognize the token for this instance",
        Some("Token disabled") => "NetBox reports that the token is disabled",
        Some("Token expired") => "NetBox reports that the token has expired",
        Some("User inactive") => "NetBox reports that the token owner's account is inactive",
        Some("Authentication credentials were not provided.") => "NetBox did not receive recognized credentials; check authorization header forwarding with the API administrator",
        Some("You do not have permission to perform this action.") => "NetBox denied device-list permission; check dcim.view_device for the token owner",
        Some(reason) if reason.starts_with("Source IP ") && reason.ends_with(" is not permitted to authenticate using this token.") => "NetBox reports that this client's source IP is outside the token's allowed range",
        _ => "Device request denied without a recognized NetBox reason; ask the administrator to check the API gateway and NetBox logs",
    };
    AppError::Generic(format!("HTTP {status}: {message}"))
}

fn validate_uuid(value: &str, label: &str) -> Result<(), AppError> {
    uuid::Uuid::parse_str(value)
        .map(|_| ())
        .map_err(|_| AppError::Validation(format!("Invalid {label}")))
}

fn validate_name(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 120 || value.contains('\0') {
        return Err(AppError::Validation(
            "Inventory source name must contain 1 to 120 characters".into(),
        ));
    }
    Ok(value.to_string())
}

fn validate_token(value: &str) -> Result<(), AppError> {
    if value.len() < 20 || value.len() > MAX_TOKEN_LENGTH || value.chars().any(char::is_whitespace)
    {
        return Err(AppError::Validation("NetBox API token is invalid".into()));
    }
    Ok(())
}

fn normalize_token(value: &str) -> Result<Zeroizing<String>, AppError> {
    let value = value.trim();
    let token = value
        .split_once(char::is_whitespace)
        .filter(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("Bearer") || scheme.eq_ignore_ascii_case("Token")
        })
        .map_or(value, |(_, token)| token.trim());
    validate_token(token)?;
    Ok(Zeroizing::new(token.to_string()))
}

fn authorization_header(value: &str) -> Result<HeaderValue, AppError> {
    let token = normalize_token(value)?;
    let scheme = if token.starts_with("nbt_") {
        "Bearer"
    } else {
        "Token"
    };
    let mut authorization = HeaderValue::from_str(&format!("{scheme} {}", token.as_str()))
        .map_err(|_| AppError::Validation("Stored NetBox token is invalid".into()))?;
    authorization.set_sensitive(true);
    Ok(authorization)
}

fn validate_query(value: Option<&str>) -> Result<Option<String>, AppError> {
    let value = value.map(str::trim).filter(|value| !value.is_empty());
    if value.is_some_and(|value| {
        value.chars().count() > MAX_QUERY_LENGTH || value.chars().any(char::is_control)
    }) {
        return Err(AppError::Validation(format!(
            "Inventory search must contain at most {MAX_QUERY_LENGTH} characters"
        )));
    }
    Ok(value.map(str::to_string))
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs, sync::Mutex};

    use crate::{credential_vault::CredentialVault, db::Database, error::AppError};

    use super::{
        authorization_header, delete_inventory_source_with_vault, netbox_forbidden_error,
        normalize_token, validate_name, validate_query, validate_token,
    };

    #[derive(Default)]
    struct TestVault {
        secrets: Mutex<HashMap<String, String>>,
    }

    impl CredentialVault for TestVault {
        fn store_secret(&self, key: &str, value: &str) -> Result<(), AppError> {
            self.secrets
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            Ok(())
        }

        fn get_secret(&self, key: &str) -> Result<Option<String>, AppError> {
            Ok(self.secrets.lock().unwrap().get(key).cloned())
        }

        fn delete_secret(&self, key: &str) -> Result<(), AppError> {
            self.secrets.lock().unwrap().remove(key);
            Ok(())
        }
    }

    #[test]
    fn inventory_catalog_preserves_identity_and_note_levels_across_refresh() {
        let db = Database::new(std::path::Path::new(":memory:")).unwrap();
        let page = crate::providers::netbox::parse_devices(
            br#"{"count":1,"results":[{"id":1,"name":"switch"}]}"#,
            1,
        )
        .unwrap();
        let mut ids = Vec::new();
        for key in ["a", "b"] {
            let source = super::StoredSource {
                id: key.into(),
                base_url: "https://example.test/".into(),
                vault_reference: key.into(),
            };
            db.conn().execute("INSERT INTO inventory_sources(id,provider_id,name,base_url,vault_reference,created_at,updated_at) VALUES (?1,'netbox',?1,?2,?1,'now','now')",rusqlite::params![key,source.base_url]).unwrap();
            let (targets, levels) = super::cache_targets(&db, &source, &page.devices).unwrap();
            let target = &targets[0];
            assert!(target.host.is_empty() && target.credential_profile_id.is_none());
            assert!(levels["1"].is_empty());
            db.conn().execute("INSERT INTO device_notes(id,session_id,priority,content,created_at,updated_at) VALUES (?1,?1,'high','check','now','now')",[&target.id]).unwrap();
            let (again, levels) = super::cache_targets(&db, &source, &page.devices).unwrap();
            assert_eq!(again[0].id, target.id);
            assert_eq!(levels["1"], ["high"]);
            ids.push(target.id.clone());
        }
        assert_ne!(ids[0], ids[1]);
    }

    #[test]
    fn bounds_inventory_configuration_and_search_inputs() {
        assert_eq!(validate_name(" Lab NetBox ").unwrap(), "Lab NetBox");
        assert!(validate_name(" ").is_err());
        assert!(validate_name(&"n".repeat(121)).is_err());
        assert!(validate_token("0123456789012345678901234567890123456789").is_ok());
        assert!(validate_token("short").is_err());
        assert!(validate_token("01234567890123456789\n").is_err());
        assert_eq!(
            validate_query(Some(" leaf ")).unwrap().as_deref(),
            Some("leaf")
        );
        assert!(validate_query(Some(&"q".repeat(201))).is_err());
    }

    #[test]
    fn selects_authorization_scheme_for_netbox_token_generation() {
        let legacy = authorization_header("0123456789012345678901234567890123456789").unwrap();
        assert_eq!(
            legacy.to_str().unwrap(),
            "Token 0123456789012345678901234567890123456789"
        );
        assert!(legacy.is_sensitive());

        let version_two = authorization_header("nbt_0123456789.01234567890123456789").unwrap();
        assert_eq!(
            version_two.to_str().unwrap(),
            "Bearer nbt_0123456789.01234567890123456789"
        );
        assert!(version_two.is_sensitive());
    }

    #[test]
    fn normalizes_raw_and_prefixed_netbox_tokens() {
        let version_two = "nbt_0123456789.01234567890123456789";
        assert_eq!(normalize_token(version_two).unwrap().as_str(), version_two);
        assert_eq!(
            normalize_token(&format!("  Bearer {version_two}  "))
                .unwrap()
                .as_str(),
            version_two
        );
        assert_eq!(
            authorization_header(&format!("Bearer {version_two}"))
                .unwrap()
                .to_str()
                .unwrap(),
            format!("Bearer {version_two}")
        );

        let legacy = "0123456789012345678901234567890123456789";
        assert_eq!(
            authorization_header(&format!("Token {legacy}"))
                .unwrap()
                .to_str()
                .unwrap(),
            format!("Token {legacy}")
        );
        assert!(normalize_token(&format!("Bearer {version_two} extra")).is_err());
    }

    #[test]
    fn classifies_forbidden_netbox_responses_without_exposing_response_bodies() {
        let classify =
            |body: &[u8]| netbox_forbidden_error(reqwest::StatusCode::FORBIDDEN, body).to_string();
        assert!(classify(br#"{"detail":"Token expired"}"#).contains("expired"));
        assert!(
            classify(br#"{"detail":"You do not have permission to perform this action."}"#)
                .contains("dcim.view_device")
        );
        for body in [
            b"<html>test-private-value</html>".as_slice(),
            br#"{"detail":"test-private-value"}"#,
        ] {
            let error = classify(body);
            assert!(error.contains("gateway"));
            assert!(!error.contains("test-private-value"));
        }
    }

    #[test]
    fn restores_inventory_token_when_database_deletion_fails() {
        let path = std::env::temp_dir().join(format!(
            "sessiondock-inventory-delete-{}.db",
            uuid::Uuid::new_v4()
        ));
        let db = Database::new(&path).unwrap();
        let source_id = uuid::Uuid::new_v4().to_string();
        let vault_reference = format!("inventory_netbox_{source_id}");
        db.conn()
            .execute(
                "INSERT INTO inventory_sources (id, provider_id, name, base_url, vault_reference, created_at, updated_at) VALUES (?1, 'netbox', 'Lab', 'https://netbox.example.test/', ?2, datetime('now'), datetime('now'))",
                rusqlite::params![source_id, vault_reference],
            )
            .unwrap();
        db.conn()
            .execute_batch(
                "CREATE TRIGGER reject_inventory_delete BEFORE DELETE ON inventory_sources BEGIN SELECT RAISE(FAIL, 'blocked'); END;",
            )
            .unwrap();
        let vault = TestVault::default();
        vault
            .store_secret(&vault_reference, "0123456789012345678901234567890123456789")
            .unwrap();

        assert!(delete_inventory_source_with_vault(&db, &source_id, &vault).is_err());
        assert!(vault.get_secret(&vault_reference).unwrap().is_some());
        assert_eq!(
            db.conn()
                .query_row(
                    "SELECT COUNT(*) FROM inventory_sources WHERE id = ?1",
                    rusqlite::params![source_id],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );

        drop(db);
        let _ = fs::remove_file(path);
    }
}
