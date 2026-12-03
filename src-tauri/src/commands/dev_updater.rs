use crate::credential_vault::{self, CredentialVault};
use crate::error::AppError;
use serde::Serialize;
use tauri::AppHandle;
use zeroize::{Zeroize, Zeroizing};

const DEV_DISTRIBUTION_REPOSITORY: &str = "nshitritIntel/SessionDock-Dev-Releases";
const DEV_UPDATE_ENDPOINT: &str = "https://github.com/nshitritIntel/SessionDock-Dev-Releases/releases/latest/download/latest.json";
const DEV_UPDATE_TOKEN_KEY: &str = "dev-updater-github-token";
const UPDATE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

const DEV_UPDATE_PUBLIC_KEY: &str = match option_env!("SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY") {
    Some(value) => value,
    None => "",
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevUpdaterStatus {
    enabled: bool,
    public_key_configured: bool,
    token_configured: bool,
    repository: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevUpdateMetadata {
    version: String,
    notes: Option<String>,
    published_at: Option<String>,
}

fn feature_enabled() -> bool {
    cfg!(all(feature = "dev-edition", feature = "dev-updater"))
}

fn public_key_configured() -> bool {
    !DEV_UPDATE_PUBLIC_KEY.trim().is_empty()
}

fn ensure_ready() -> Result<(), AppError> {
    if !feature_enabled() {
        return Err(AppError::Validation(
            "Private Dev updates are not enabled in this build".into(),
        ));
    }
    if !public_key_configured() {
        return Err(AppError::Validation(
            "The private Dev update signing key is not configured in this build".into(),
        ));
    }
    Ok(())
}

fn validate_token(token: &str) -> Result<(), AppError> {
    if token.len() < 32
        || token.len() > 512
        || !token.starts_with("github_pat_")
        || !token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(AppError::Validation(
            "Use a fine-grained GitHub token scoped read-only to the private Dev distribution repository"
                .into(),
        ));
    }
    Ok(())
}

fn parse_dev_version(version: &str) -> Option<(u64, u64, u64, u64)> {
    let (core, build) = version.split_once("-dev.")?;
    if build.is_empty() || build.contains('.') {
        return None;
    }
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch, build.parse().ok()?))
}

fn is_newer_dev_version(current: &str, remote: &str) -> bool {
    matches!(
        (parse_dev_version(current), parse_dev_version(remote)),
        (Some(current), Some(remote)) if remote > current
    )
}

#[cfg(feature = "dev-updater")]
fn build_updater(app: &AppHandle, token: &str) -> Result<tauri_plugin_updater::Updater, AppError> {
    use tauri_plugin_updater::UpdaterExt;

    let endpoint = DEV_UPDATE_ENDPOINT
        .parse()
        .map_err(|_| AppError::Generic("The private Dev update endpoint is invalid".into()))?;
    let authorization = Zeroizing::new(format!("Bearer {token}"));
    let builder = app
        .updater_builder()
        .endpoints(vec![endpoint])
        .map_err(|_| AppError::Generic("The private Dev updater could not be configured".into()))?
        .pubkey(DEV_UPDATE_PUBLIC_KEY)
        .timeout(UPDATE_TIMEOUT)
        .version_comparator(|current, remote| {
            is_newer_dev_version(&current.to_string(), &remote.version.to_string())
        })
        .header("Authorization", authorization.as_str())
        .map_err(|_| AppError::Generic("The private Dev authorization header is invalid".into()))?
        .header("Accept", "application/octet-stream")
        .map_err(|_| AppError::Generic("The private Dev request headers are invalid".into()))?;
    builder
        .build()
        .map_err(|_| AppError::Generic("The private Dev updater could not be initialized".into()))
}

#[tauri::command]
pub fn get_dev_updater_status() -> Result<DevUpdaterStatus, AppError> {
    let enabled = feature_enabled();
    let public_key_configured = enabled && public_key_configured();
    let token_configured = if public_key_configured {
        let mut token = credential_vault::get_vault().get_secret(DEV_UPDATE_TOKEN_KEY)?;
        let configured = token.as_ref().is_some_and(|value| !value.is_empty());
        if let Some(value) = token.as_mut() {
            value.zeroize();
        }
        configured
    } else {
        false
    };

    Ok(DevUpdaterStatus {
        enabled,
        public_key_configured,
        token_configured,
        repository: DEV_DISTRIBUTION_REPOSITORY,
    })
}

#[tauri::command]
pub fn configure_dev_updater_token(token: String) -> Result<(), AppError> {
    let token = Zeroizing::new(token);
    ensure_ready()?;
    validate_token(&token)
        .and_then(|_| credential_vault::get_vault().store_secret(DEV_UPDATE_TOKEN_KEY, &token))
}

#[tauri::command]
pub fn delete_dev_updater_token() -> Result<(), AppError> {
    if !feature_enabled() {
        return Err(AppError::Validation(
            "Private Dev updates are not enabled in this build".into(),
        ));
    }
    credential_vault::get_vault().delete_secret(DEV_UPDATE_TOKEN_KEY)
}

#[cfg(feature = "dev-updater")]
async fn checked_update(app: &AppHandle) -> Result<Option<tauri_plugin_updater::Update>, AppError> {
    ensure_ready()?;
    let token = Zeroizing::new(
        credential_vault::get_vault()
            .get_secret(DEV_UPDATE_TOKEN_KEY)?
            .ok_or_else(|| {
                AppError::Validation(
                "Configure a read-only private Dev distribution token before checking for updates"
                    .into(),
            )
            })?,
    );
    validate_token(&token)?;
    let updater = build_updater(app, &token)?;
    updater.check().await.map_err(|_| {
        AppError::Generic(
            "Unable to check private Dev updates. Verify repository access and network connectivity"
                .into(),
        )
    })
}

#[tauri::command]
pub async fn check_dev_update(app: AppHandle) -> Result<Option<DevUpdateMetadata>, AppError> {
    #[cfg(not(feature = "dev-updater"))]
    {
        let _ = app;
        return Err(AppError::Validation(
            "Private Dev updates are not enabled in this build".into(),
        ));
    }

    #[cfg(feature = "dev-updater")]
    {
        let update = checked_update(&app).await?;
        Ok(update.map(|update| DevUpdateMetadata {
            version: update.version,
            notes: update.body,
            published_at: update.date.map(|date| date.to_string()),
        }))
    }
}

#[tauri::command]
pub async fn install_dev_update(app: AppHandle, expected_version: String) -> Result<(), AppError> {
    if parse_dev_version(&expected_version).is_none() {
        return Err(AppError::Validation(
            "The requested Dev update version is invalid".into(),
        ));
    }

    #[cfg(not(feature = "dev-updater"))]
    {
        let _ = app;
        return Err(AppError::Validation(
            "Private Dev updates are not enabled in this build".into(),
        ));
    }

    #[cfg(feature = "dev-updater")]
    {
        let update = checked_update(&app)
            .await?
            .ok_or_else(|| AppError::NotFound("No newer private Dev update is available".into()))?;
        if update.version != expected_version {
            return Err(AppError::Validation(
                "The available Dev update changed; check again before installing".into(),
            ));
        }

        crate::stop_monitor_worker_for_update(app.clone()).await?;
        let install_result = update.download_and_install(|_, _| {}, || {}).await;
        if install_result.is_err() {
            let _ = crate::restart_monitor_worker_after_update_failure(app);
            return Err(AppError::Generic(
                "The private Dev update failed signature verification, download, or installation"
                    .into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{is_newer_dev_version, parse_dev_version, validate_token};

    #[test]
    fn accepts_only_strict_dev_versions() {
        assert_eq!(parse_dev_version("2.1.3-dev.7"), Some((2, 1, 3, 7)));
        assert_eq!(parse_dev_version("2.1.3"), None);
        assert_eq!(parse_dev_version("2.1.3-rc.7"), None);
        assert_eq!(parse_dev_version("2.1.3-dev.7.extra"), None);
    }

    #[test]
    fn rejects_cross_channel_downgrade_and_replay_versions() {
        assert!(is_newer_dev_version("2.1.3-dev.7", "2.1.3-dev.8"));
        assert!(!is_newer_dev_version("2.1.3-dev.7", "2.1.3-dev.7"));
        assert!(!is_newer_dev_version("2.1.3-dev.7", "2.1.3-dev.6"));
        assert!(!is_newer_dev_version("2.1.3-dev.7", "2.1.4"));
    }

    #[test]
    fn accepts_only_bounded_fine_grained_tokens() {
        assert!(validate_token("github_pat_abcdefghijklmnopqrstuvwxyz123456").is_ok());
        assert!(validate_token("ghp_abcdefghijklmnopqrstuvwxyz1234567890").is_err());
        assert!(validate_token("github_pat_value with spaces 1234567890").is_err());
        assert!(validate_token(&format!("github_pat_{}", "a".repeat(600))).is_err());
    }
}
