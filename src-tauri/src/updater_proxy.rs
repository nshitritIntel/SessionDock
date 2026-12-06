#[cfg(any(all(target_os = "windows", not(feature = "dev-edition")), test))]
const STABLE_UPDATE_ENDPOINT: &str =
    "https://github.com/nshitritIntel/SessionDock/releases/latest/download/latest.json";
#[cfg(any(
    all(
        target_os = "windows",
        any(not(feature = "dev-edition"), feature = "dev-updater")
    ),
    test
))]
const DEV_UPDATE_ENDPOINT: &str =
    "https://api.github.com/repos/nshitritIntel/SessionDock-Dev-Releases/releases/latest";

#[cfg(any(all(target_os = "windows", not(feature = "dev-edition")), test))]
fn update_endpoint() -> Option<&'static str> {
    if cfg!(feature = "dev-updater") {
        Some(DEV_UPDATE_ENDPOINT)
    } else if cfg!(not(feature = "dev-edition")) {
        Some(STABLE_UPDATE_ENDPOINT)
    } else {
        None
    }
}

#[cfg(any(not(feature = "dev-edition"), test))]
async fn stable_update_proxy() -> Option<String> {
    #[cfg(target_os = "windows")]
    if !cfg!(feature = "dev-edition")
        && ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"]
            .iter()
            .all(|name| std::env::var_os(name).is_none())
        && !feed_bypasses_proxy(&std::env::var("NO_PROXY").unwrap_or_default())
    {
        return tauri::async_runtime::spawn_blocking(|| {
            let proxy = windows::resolve(update_endpoint()?)?;
            proxy_origin(&proxy)
        })
        .await
        .ok()
        .flatten();
    }
    None
}

#[tauri::command]
pub async fn check_stable_update(
    webview: tauri::Webview,
) -> Result<Option<serde_json::Value>, String> {
    if webview.label() != "main" {
        return Err("Stable update checks require the main window".into());
    }
    #[cfg(feature = "dev-edition")]
    return Err("Stable updater is disabled in Dev".into());
    #[cfg(not(feature = "dev-edition"))]
    {
        use tauri::Manager;
        use tauri_plugin_updater::UpdaterExt;

        let mut builder = webview
            .updater_builder()
            .timeout(std::time::Duration::from_secs(30));
        if let Some(origin) = stable_update_proxy().await {
            let proxy = request_proxy(&origin, reqwest::NoProxy::from_env())
                .map_err(|_| "Invalid updater proxy")?;
            builder = builder.configure_client(move |client| client.proxy(proxy.clone()));
        }
        let updater = builder
            .build()
            .map_err(|_| "Stable updater initialization failed")?;
        Ok(updater
            .check()
            .await
            .map_err(|_| "Stable update check failed")?
            .map(|update| {
                let mut metadata = serde_json::json!({
                    "currentVersion": update.current_version, "version": update.version,
                    "body": update.body, "rawJson": update.raw_json,
                });
                metadata["rid"] = webview.resources_table().add(update).into();
                metadata
            }))
    }
}

#[cfg(any(not(feature = "dev-edition"), test))]
fn request_proxy(
    origin: &str,
    exclusions: Option<reqwest::NoProxy>,
) -> reqwest::Result<reqwest::Proxy> {
    Ok(reqwest::Proxy::https(origin)?.no_proxy(exclusions))
}

#[cfg(any(all(target_os = "windows", not(feature = "dev-edition")), test))]
fn feed_bypasses_proxy(exclusions: &str) -> bool {
    let endpoint = tauri::Url::parse(STABLE_UPDATE_ENDPOINT).expect("static Stable feed URL");
    let host = endpoint.host_str().expect("Stable feed host");
    exclusions.split(',').any(|entry| {
        let entry = entry.trim().to_ascii_lowercase();
        if entry == "*" {
            return true;
        }
        let domain = entry.strip_suffix(":443").unwrap_or(&entry);
        let domain = domain.trim_start_matches("*.").trim_start_matches('.');
        !domain.is_empty()
            && (host == domain
                || host
                    .strip_suffix(domain)
                    .is_some_and(|prefix| prefix.ends_with('.')))
    })
}

#[cfg(any(all(target_os = "windows", not(feature = "dev-edition")), test))]
fn proxy_origin(value: &str) -> Option<String> {
    let url = tauri::Url::parse(value).ok()?;
    (matches!(url.scheme(), "https" | "http")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none())
    .then(|| url.origin().ascii_serialization())
}

#[cfg(all(target_os = "windows", feature = "dev-updater"))]
pub fn private_update_proxy() -> Option<&'static str> {
    static PROXY: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PROXY
        .get_or_init(|| {
            if ["HTTPS_PROXY", "HTTP_PROXY", "ALL_PROXY", "NO_PROXY"]
                .iter()
                .any(|name| std::env::var_os(name).is_some())
            {
                None
            } else {
                windows::resolve(DEV_UPDATE_ENDPOINT)
            }
        })
        .as_deref()
}

#[cfg(any(
    all(
        target_os = "windows",
        any(not(feature = "dev-edition"), feature = "dev-updater")
    ),
    test
))]
fn select_proxy(value: &str) -> Option<String> {
    let entries: Vec<&str> = value
        .split(';')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .collect();
    let selected = entries
        .iter()
        .find_map(|entry| entry.strip_prefix("https="))
        .or_else(|| entries.iter().find_map(|entry| entry.strip_prefix("http=")))
        .or_else(|| entries.first().copied())?
        .trim();

    if selected.eq_ignore_ascii_case("direct") || selected.is_empty() {
        None
    } else if selected.contains("://") {
        Some(selected.to_string())
    } else {
        Some(format!("http://{selected}"))
    }
}

#[cfg(all(
    target_os = "windows",
    any(not(feature = "dev-edition"), feature = "dev-updater", test)
))]
mod windows {
    use super::select_proxy;
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt, ptr};
    use winapi::{
        shared::minwindef::HGLOBAL,
        um::{
            winbase::GlobalFree,
            winhttp::{
                WinHttpCloseHandle, WinHttpGetIEProxyConfigForCurrentUser, WinHttpGetProxyForUrl,
                WinHttpOpen, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_AUTOPROXY_AUTO_DETECT,
                WINHTTP_AUTOPROXY_CONFIG_URL, WINHTTP_AUTOPROXY_OPTIONS,
                WINHTTP_AUTO_DETECT_TYPE_DHCP, WINHTTP_AUTO_DETECT_TYPE_DNS_A,
                WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WINHTTP_PROXY_INFO,
            },
        },
    };

    pub fn resolve(url: &str) -> Option<String> {
        unsafe {
            let mut config: WINHTTP_CURRENT_USER_IE_PROXY_CONFIG = std::mem::zeroed();
            if WinHttpGetIEProxyConfigForCurrentUser(&mut config) == 0 {
                return None;
            }

            let result = resolve_from_config(url, &config).or_else(|| {
                pointer_to_string(config.lpszProxy).and_then(|proxy| select_proxy(&proxy))
            });

            free_global(config.lpszAutoConfigUrl);
            free_global(config.lpszProxy);
            free_global(config.lpszProxyBypass);
            result
        }
    }

    unsafe fn resolve_from_config(
        url: &str,
        config: &WINHTTP_CURRENT_USER_IE_PROXY_CONFIG,
    ) -> Option<String> {
        let auto_config_url = pointer_to_string(config.lpszAutoConfigUrl);
        if auto_config_url.is_none() && config.fAutoDetect == 0 {
            return None;
        }

        let agent = wide("SessionDock Updater");
        let session = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return None;
        }

        let auto_config_wide = auto_config_url.as_deref().map(wide);
        let mut options: WINHTTP_AUTOPROXY_OPTIONS = std::mem::zeroed();
        if let Some(auto_config) = auto_config_wide.as_ref() {
            options.dwFlags = WINHTTP_AUTOPROXY_CONFIG_URL;
            options.lpszAutoConfigUrl = auto_config.as_ptr();
        } else {
            options.dwFlags = WINHTTP_AUTOPROXY_AUTO_DETECT;
            options.dwAutoDetectFlags =
                WINHTTP_AUTO_DETECT_TYPE_DHCP | WINHTTP_AUTO_DETECT_TYPE_DNS_A;
        }
        options.fAutoLogonIfChallenged = 1;

        let mut proxy_info: WINHTTP_PROXY_INFO = std::mem::zeroed();
        let url_wide = wide(url);
        let succeeded =
            WinHttpGetProxyForUrl(session, url_wide.as_ptr(), &mut options, &mut proxy_info);
        WinHttpCloseHandle(session);

        let proxy = if succeeded != 0 {
            pointer_to_string(proxy_info.lpszProxy).and_then(|value| select_proxy(&value))
        } else {
            None
        };
        free_global(proxy_info.lpszProxy);
        free_global(proxy_info.lpszProxyBypass);
        proxy
    }

    fn wide(value: &str) -> Vec<u16> {
        OsStr::new(value).encode_wide().chain(Some(0)).collect()
    }

    unsafe fn pointer_to_string(pointer: *mut u16) -> Option<String> {
        if pointer.is_null() {
            return None;
        }
        let length = (0..)
            .take_while(|offset| *pointer.add(*offset) != 0)
            .count();
        String::from_utf16(std::slice::from_raw_parts(pointer, length)).ok()
    }

    unsafe fn free_global(pointer: *mut u16) {
        if !pointer.is_null() {
            GlobalFree(pointer as HGLOBAL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{select_proxy, update_endpoint};

    #[tokio::test]
    async fn updater_routes_feed_and_excluded_asset_separately() {
        use std::time::Duration;
        use tokio::net::TcpListener;

        let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let asset = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let asset_url = format!("https://{}/installer", asset.local_addr().unwrap());
        let client = reqwest::Client::builder()
            .proxy(
                super::request_proxy(
                    &format!("http://{}", proxy.local_addr().unwrap()),
                    reqwest::NoProxy::from_string("127.0.0.1"),
                )
                .unwrap(),
            )
            .build()
            .unwrap();
        for (url, listener) in [
            ("https://feed.invalid/manifest", &proxy),
            (asset_url.as_str(), &asset),
        ] {
            let request = client.get(url);
            let task = tokio::spawn(async move { request.send().await });
            let _connection = tokio::time::timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            task.abort();
        }
    }

    #[test]
    fn only_feed_exclusions_suppress_stable_discovery() {
        for excluded in ["*", "localhost, GITHUB.COM", ".github.com:443"] {
            assert!(super::feed_bypasses_proxy(excluded));
        }
        for unrelated in ["", "localhost,127.0.0.1", "hub.com", "github.com:80"] {
            assert!(!super::feed_bypasses_proxy(unrelated));
        }
    }

    #[tokio::test]
    async fn stable_lookup_preserves_process_proxy_settings() {
        let settings =
            || ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"].map(std::env::var_os);
        let before = settings();
        let proxy = super::stable_update_proxy().await;
        assert_eq!(before, settings());
        if cfg!(feature = "dev-edition") || before[..3].iter().any(Option::is_some) {
            assert_eq!(proxy, None);
        }
    }

    #[test]
    fn exposes_only_a_plain_proxy_origin() {
        assert_eq!(
            super::proxy_origin("http://proxy:8080").as_deref(),
            Some("http://proxy:8080")
        );
        for rejected in [
            "http://user:pass@proxy",
            "https://proxy/path",
            "https://proxy/?key=value",
            "file:///tmp",
        ] {
            assert_eq!(super::proxy_origin(rejected), None);
        }
    }

    #[cfg(feature = "dev-updater")]
    #[test]
    fn dev_updater_uses_private_api_for_proxy_resolution() {
        assert_eq!(update_endpoint(), Some(super::DEV_UPDATE_ENDPOINT));
    }

    #[cfg(all(feature = "dev-edition", not(feature = "dev-updater")))]
    #[test]
    fn updater_disabled_dev_does_not_configure_a_proxy() {
        assert_eq!(update_endpoint(), None);
    }

    #[cfg(not(feature = "dev-edition"))]
    #[test]
    fn stable_uses_public_feed_for_proxy_resolution() {
        assert_eq!(update_endpoint(), Some(super::STABLE_UPDATE_ENDPOINT));
    }

    #[test]
    fn prefers_https_proxy() {
        assert_eq!(
            select_proxy("http=web-proxy:8080;https=secure-proxy:8443"),
            Some("http://secure-proxy:8443".to_string())
        );
    }

    #[test]
    fn rejects_direct_connection() {
        assert_eq!(select_proxy("DIRECT"), None);
    }
}
