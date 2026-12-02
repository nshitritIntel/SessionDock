use serde::Serialize;

const UNKNOWN: &str = "unknown";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuildInfo {
    pub edition: String,
    pub version: String,
    pub package_version: String,
    pub commit_sha: String,
    pub branch: String,
    pub build_date: String,
    pub build_number: String,
    pub update_channel: String,
    pub operating_system: String,
    pub architecture: String,
}

fn compile_value(value: Option<&'static str>, fallback: &str) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.len() <= 128)
        .unwrap_or(fallback)
        .to_string()
}

pub fn current_build_info(package_version: &str) -> BuildInfo {
    #[cfg(feature = "dev-edition")]
    let (edition, version_fallback, channel_fallback) = (
        "Development",
        format!("{package_version}-dev.local"),
        "development-manual",
    );

    #[cfg(not(feature = "dev-edition"))]
    let (edition, version_fallback, channel_fallback) =
        ("Stable", package_version.to_string(), "stable");

    BuildInfo {
        edition: edition.to_string(),
        version: compile_value(option_env!("SESSIONDOCK_BUILD_VERSION"), &version_fallback),
        package_version: package_version.to_string(),
        commit_sha: compile_value(option_env!("SESSIONDOCK_COMMIT_SHA"), UNKNOWN),
        branch: compile_value(option_env!("SESSIONDOCK_GIT_BRANCH"), UNKNOWN),
        build_date: compile_value(option_env!("SESSIONDOCK_BUILD_DATE"), UNKNOWN),
        build_number: compile_value(option_env!("SESSIONDOCK_BUILD_NUMBER"), UNKNOWN),
        update_channel: compile_value(option_env!("SESSIONDOCK_UPDATE_CHANNEL"), channel_fallback),
        operating_system: std::env::consts::OS.to_string(),
        architecture: std::env::consts::ARCH.to_string(),
    }
}

#[tauri::command]
pub fn get_build_info(app: tauri::AppHandle) -> BuildInfo {
    current_build_info(&app.package_info().version.to_string())
}

#[cfg(test)]
mod tests {
    use super::current_build_info;

    #[test]
    fn reports_compile_time_edition_and_channel() {
        let info = current_build_info("2.1.2");

        if let Some(version) = option_env!("SESSIONDOCK_BUILD_VERSION") {
            assert_eq!(info.version, version);
        }

        #[cfg(feature = "dev-edition")]
        {
            assert_eq!(info.edition, "Development");
            assert_eq!(
                info.version,
                option_env!("SESSIONDOCK_BUILD_VERSION").unwrap_or("2.1.2-dev.local")
            );
            assert_eq!(
                info.update_channel,
                option_env!("SESSIONDOCK_UPDATE_CHANNEL").unwrap_or("development-manual")
            );
        }

        #[cfg(not(feature = "dev-edition"))]
        {
            assert_eq!(info.edition, "Stable");
            assert_eq!(
                info.version,
                option_env!("SESSIONDOCK_BUILD_VERSION").unwrap_or("2.1.2")
            );
            assert_eq!(
                info.update_channel,
                option_env!("SESSIONDOCK_UPDATE_CHANNEL").unwrap_or("stable")
            );
        }
    }

    #[test]
    fn reports_runtime_platform() {
        let info = current_build_info("2.1.2");
        assert_eq!(info.operating_system, std::env::consts::OS);
        assert_eq!(info.architecture, std::env::consts::ARCH);
    }
}
