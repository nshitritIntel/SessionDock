use crate::credential_vault::{self, CredentialVault};
use crate::error::AppError;
#[cfg(any(feature = "dev-updater", test))]
use serde::Deserialize;
use serde::Serialize;
use tauri::AppHandle;
use zeroize::{Zeroize, Zeroizing};

const DEV_DISTRIBUTION_REPOSITORY: &str = "nshitritIntel/SessionDock-Dev-Releases";
#[cfg(feature = "dev-updater")]
const DEV_RELEASE_API: &str =
    "https://api.github.com/repos/nshitritIntel/SessionDock-Dev-Releases/releases/latest";
#[cfg(any(feature = "dev-updater", test))]
const DEV_RELEASE_ASSET_API: &str =
    "https://api.github.com/repos/nshitritIntel/SessionDock-Dev-Releases/releases/assets";
const DEV_UPDATE_TOKEN_KEY: &str = "dev-updater-github-token";
#[cfg(feature = "dev-updater")]
const UPDATE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);
#[cfg(any(feature = "dev-updater", test))]
const MAX_RELEASE_METADATA_BYTES: usize = 1024 * 1024;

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

#[cfg(any(feature = "dev-updater", test))]
#[derive(Debug, Deserialize)]
struct GithubReleaseAsset {
    id: u64,
    name: String,
}

#[cfg(any(feature = "dev-updater", test))]
#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<GithubReleaseAsset>,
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

#[cfg(any(feature = "dev-updater", test))]
fn is_newer_dev_version(current: &str, remote: &str) -> bool {
    matches!(
        (parse_dev_version(current), parse_dev_version(remote)),
        (Some(current), Some(remote)) if remote > current
    )
}

#[cfg(feature = "dev-updater")]
fn build_updater(app: &AppHandle, token: &str) -> Result<tauri_plugin_updater::Updater, AppError> {
    use tauri_plugin_updater::UpdaterExt;

    let endpoint = DEV_RELEASE_API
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
    #[cfg(target_os = "windows")]
    let builder = match crate::updater_proxy::private_update_proxy() {
        Some(proxy) => builder.proxy(
            proxy
                .parse()
                .map_err(|_| AppError::Generic("Invalid private update proxy".into()))?,
        ),
        None => builder,
    };
    builder
        .build()
        .map_err(|_| AppError::Generic("The private Dev updater could not be initialized".into()))
}

#[cfg(any(feature = "dev-updater", test))]
fn release_asset_ids(release: &GithubRelease) -> Result<(u64, u64), AppError> {
    if release.draft || release.prerelease {
        return Err(AppError::Validation(
            "The private Dev release channel returned an unpublished release".into(),
        ));
    }
    let version = release
        .tag_name
        .strip_prefix('v')
        .ok_or_else(|| AppError::Validation("The private Dev release tag is invalid".into()))?;
    if parse_dev_version(version).is_none() {
        return Err(AppError::Validation(
            "The private Dev release channel returned a cross-channel version".into(),
        ));
    }

    let manifest_assets = release
        .assets
        .iter()
        .filter(|asset| asset.name == "latest.json")
        .collect::<Vec<_>>();
    let installer_assets = release
        .assets
        .iter()
        .filter(|asset| asset.name.ends_with("_x64-setup.exe"))
        .collect::<Vec<_>>();
    if manifest_assets.len() != 1 || installer_assets.len() != 1 {
        return Err(AppError::Validation(
            "The private Dev release asset set is invalid".into(),
        ));
    }
    Ok((manifest_assets[0].id, installer_assets[0].id))
}

#[cfg(any(feature = "dev-updater", test))]
fn prepare_private_manifest(
    release: &GithubRelease,
    installer_asset_id: u64,
    manifest_bytes: &[u8],
) -> Result<serde_json::Value, AppError> {
    if manifest_bytes.len() > MAX_RELEASE_METADATA_BYTES {
        return Err(AppError::Validation(
            "The private Dev update manifest is too large".into(),
        ));
    }
    let mut manifest: serde_json::Value = serde_json::from_slice(manifest_bytes)
        .map_err(|_| AppError::Validation("The private Dev update manifest is invalid".into()))?;
    let version = manifest
        .get("version")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| AppError::Validation("The private Dev update version is missing".into()))?;
    if release.tag_name != format!("v{version}") || parse_dev_version(version).is_none() {
        return Err(AppError::Validation(
            "The private Dev update version does not match its release".into(),
        ));
    }
    let platform = manifest
        .get_mut("platforms")
        .and_then(serde_json::Value::as_object_mut)
        .and_then(|platforms| platforms.get_mut("windows-x86_64"))
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| AppError::Validation("The private Dev update platform is missing".into()))?;
    platform.insert(
        "url".into(),
        serde_json::Value::String(format!("{DEV_RELEASE_ASSET_API}/{installer_asset_id}")),
    );
    Ok(manifest)
}

#[cfg(feature = "dev-updater")]
async fn authenticated_get(token: &str, url: &str, accept: &str) -> Result<Vec<u8>, AppError> {
    let authorization = Zeroizing::new(format!("Bearer {token}"));
    let client = reqwest::Client::builder();
    #[cfg(target_os = "windows")]
    let client = match crate::updater_proxy::private_update_proxy() {
        Some(proxy) => client.proxy(
            reqwest::Proxy::https(proxy)
                .map_err(|_| AppError::Generic("Invalid private update proxy".into()))?,
        ),
        None => client,
    };
    let response = client
        .timeout(UPDATE_TIMEOUT)
        .build()
        .map_err(|_| AppError::Generic("The private Dev update client could not start".into()))?
        .get(url)
        .header("Authorization", authorization.as_str())
        .header("Accept", accept)
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "SessionDock Dev")
        .send()
        .await
        .map_err(|_| {
            AppError::Generic(
                "Unable to contact the private Dev release API. Verify network connectivity".into(),
            )
        })?;
    if matches!(response.status().as_u16(), 401 | 403 | 404) {
        return Err(AppError::Validation(
            "GitHub denied access to private Dev updates. Verify repository access and Contents read permission"
                .into(),
        ));
    }
    if !response.status().is_success() {
        return Err(AppError::Generic(
            "The private Dev release API returned an unexpected response".into(),
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RELEASE_METADATA_BYTES as u64)
    {
        return Err(AppError::Validation(
            "The private Dev release metadata is too large".into(),
        ));
    }
    let bytes = response.bytes().await.map_err(|_| {
        AppError::Generic("The private Dev release response could not be read".into())
    })?;
    if bytes.len() > MAX_RELEASE_METADATA_BYTES {
        return Err(AppError::Validation(
            "The private Dev release metadata is too large".into(),
        ));
    }
    Ok(bytes.to_vec())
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
    let release_bytes =
        authenticated_get(&token, DEV_RELEASE_API, "application/vnd.github+json").await?;
    let release: GithubRelease = serde_json::from_slice(&release_bytes)
        .map_err(|_| AppError::Validation("The private Dev release metadata is invalid".into()))?;
    let (manifest_asset_id, installer_asset_id) = release_asset_ids(&release)?;
    let manifest_bytes = authenticated_get(
        &token,
        &format!("{DEV_RELEASE_ASSET_API}/{manifest_asset_id}"),
        "application/octet-stream",
    )
    .await?;
    let manifest = prepare_private_manifest(&release, installer_asset_id, &manifest_bytes)?;
    let updater = build_updater(app, &token)?;
    updater.restore_update(manifest).map_err(|_| {
        AppError::Generic("The private Dev update manifest failed updater validation".into())
    })
}

#[cfg(feature = "dev-updater")]
fn map_install_error(error: tauri_plugin_updater::Error) -> AppError {
    use tauri_plugin_updater::Error as UpdaterError;

    let message = match error {
        UpdaterError::MissingSignedVersion | UpdaterError::SignedVersionMismatch { .. } => {
            "The private Dev update signature is not bound to the announced version"
        }
        UpdaterError::Minisign(_)
        | UpdaterError::Base64(_)
        | UpdaterError::SignatureUtf8(_) => {
            "The private Dev update signature verification failed"
        }
        UpdaterError::Reqwest(_) | UpdaterError::Network(_) => {
            "The private Dev update download failed. Verify network connectivity and repository access"
        }
        _ => "The private Dev update installation could not start",
    };
    AppError::Generic(message.into())
}

#[tauri::command]
pub async fn check_dev_update(app: AppHandle) -> Result<Option<DevUpdateMetadata>, AppError> {
    #[cfg(not(feature = "dev-updater"))]
    {
        let _ = app;
        Err(AppError::Validation(
            "Private Dev updates are not enabled in this build".into(),
        ))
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
        Err(AppError::Validation(
            "Private Dev updates are not enabled in this build".into(),
        ))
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
        if let Err(error) = update.download_and_install(|_, _| {}, || {}).await {
            let _ = crate::restart_monitor_worker_after_update_failure(app);
            return Err(map_install_error(error));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "dev-updater")]
    use super::map_install_error;
    use super::{
        is_newer_dev_version, parse_dev_version, prepare_private_manifest, release_asset_ids,
        validate_token, GithubRelease, GithubReleaseAsset,
    };

    fn release(tag_name: &str) -> GithubRelease {
        GithubRelease {
            tag_name: tag_name.into(),
            draft: false,
            prerelease: false,
            assets: vec![
                GithubReleaseAsset {
                    id: 41,
                    name: "latest.json".into(),
                },
                GithubReleaseAsset {
                    id: 42,
                    name: "SessionDock.Dev_2.1.3-dev.9_x64-setup.exe".into(),
                },
            ],
        }
    }

    #[test]
    fn accepts_only_strict_dev_versions() {
        assert_eq!(parse_dev_version("2.1.3-dev.7"), Some((2, 1, 3, 7)));
        assert_eq!(parse_dev_version("2.1.3"), None);
        assert_eq!(parse_dev_version("2.1.3-rc.7"), None);
        assert_eq!(parse_dev_version("2.1.3-dev.7.extra"), None);
    }

    #[cfg(feature = "dev-updater")]
    #[test]
    fn maps_install_errors_without_exposing_internal_details() {
        assert_eq!(
            map_install_error(tauri_plugin_updater::Error::MissingSignedVersion).to_string(),
            "The private Dev update signature is not bound to the announced version"
        );
        assert_eq!(
            map_install_error(tauri_plugin_updater::Error::Network(
                "sensitive upstream response".into()
            ))
            .to_string(),
            "The private Dev update download failed. Verify network connectivity and repository access"
        );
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

    #[test]
    fn resolves_only_a_strict_private_dev_asset_set() {
        assert_eq!(
            release_asset_ids(&release("v2.1.3-dev.9")).unwrap(),
            (41, 42)
        );

        let mut duplicate = release("v2.1.3-dev.9");
        duplicate.assets.push(GithubReleaseAsset {
            id: 43,
            name: "latest.json".into(),
        });
        assert!(release_asset_ids(&duplicate).is_err());
        assert!(release_asset_ids(&release("v2.1.3")).is_err());
    }

    #[test]
    fn rewrites_the_manifest_to_the_authenticated_installer_asset() {
        let manifest = br#"{
            "version": "2.1.3-dev.9",
            "platforms": {
                "windows-x86_64": {
                    "signature": "fixture",
                    "url": "https://invalid.example/installer.exe"
                }
            }
        }"#;

        let prepared = prepare_private_manifest(&release("v2.1.3-dev.9"), 42, manifest).unwrap();

        assert_eq!(
            prepared["platforms"]["windows-x86_64"]["url"],
            "https://api.github.com/repos/nshitritIntel/SessionDock-Dev-Releases/releases/assets/42"
        );
    }

    #[test]
    fn rejects_a_manifest_that_does_not_match_its_release() {
        let manifest = br#"{
            "version": "2.1.3-dev.8",
            "platforms": {
                "windows-x86_64": { "signature": "fixture", "url": "https://invalid.example" }
            }
        }"#;

        assert!(prepare_private_manifest(&release("v2.1.3-dev.9"), 42, manifest).is_err());
    }
}
