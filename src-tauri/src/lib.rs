use tauri::Manager;

mod commands;
mod credential_vault;
mod db;
mod error;
mod models;
mod monitor_alerts;
mod monitor_worker;
mod protocols;
mod providers;
mod terminal;
mod updater_proxy;

use commands::diagnostics::DiagnosticsManager;
use commands::multi_exec::MultiExecManager;
use commands::sftp::SftpTransferManager;
use commands::terminal_logging::TerminalLogManager;
use commands::tunnels::SshTunnelManager;
use commands::vnc::VncProxyManager;
pub use db::Database;
pub use error::AppError;

pub async fn run_monitor_worker(app_data_dir: std::path::PathBuf) -> Result<(), AppError> {
    monitor_worker::run(app_data_dir).await
}

fn spawn_monitor_worker(app_data_dir: &std::path::Path) -> Result<(), AppError> {
    monitor_worker::clear_shutdown_request(app_data_dir)?;
    let executable = std::env::current_exe()?;
    let mut command = std::process::Command::new(executable);
    command
        .arg("--monitor-worker")
        .arg(app_data_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    command.spawn()?;
    Ok(())
}

#[tauri::command]
async fn stop_monitor_worker_for_update(app: tauri::AppHandle) -> Result<(), AppError> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        AppError::Generic(format!("Could not locate application data: {error}"))
    })?;
    monitor_worker::request_shutdown(&app_data_dir).await
}

#[tauri::command]
fn restart_monitor_worker_after_update_failure(app: tauri::AppHandle) -> Result<(), AppError> {
    let app_data_dir = app.path().app_data_dir().map_err(|error| {
        AppError::Generic(format!("Could not locate application data: {error}"))
    })?;
    spawn_monitor_worker(&app_data_dir)
}
use terminal::{NativeSshManager, SerialManager, TelnetManager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init());

    #[cfg(any(not(feature = "dev-edition"), feature = "dev-updater"))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    builder
        .setup(|app| {
            #[cfg(all(target_os = "windows", feature = "dev-edition"))]
            if let Some(window) = app.get_webview_window("main") {
                window.set_icon(tauri::include_image!("icons/dev/128x128.png"))?;
            }
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");

            std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");

            let db_path = app_data_dir.join("sessiondock.db");
            let database = Database::new(&db_path).expect("Failed to initialize database");

            if let Err(error) = spawn_monitor_worker(&app_data_dir) {
                log::warn!("Could not start monitor worker: {error}");
            }

            app.manage(database);
            app.manage(NativeSshManager::new());
            app.manage(SftpTransferManager::new());
            app.manage(SshTunnelManager::new());
            app.manage(DiagnosticsManager::new());
            app.manage(MultiExecManager::new());
            app.manage(TerminalLogManager::new());
            app.manage(TelnetManager::new());
            app.manage(SerialManager::new());
            app.manage(VncProxyManager::new());

            let build_info = commands::build_info::current_build_info(
                &app.package_info().version.to_string(),
            );
            log::info!(
                "SessionDock initialized. edition={} version={} commit={} build={} channel={} DB={:?}",
                build_info.edition,
                build_info.version,
                build_info.commit_sha,
                build_info.build_number,
                build_info.update_channel,
                db_path
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::build_info::get_build_info,
            commands::dev_updater::get_dev_updater_status,
            commands::dev_updater::configure_dev_updater_token,
            commands::dev_updater::delete_dev_updater_token,
            commands::dev_updater::check_dev_update,
            commands::dev_updater::install_dev_update,
            commands::sessions::create_session,
            commands::sessions::record_session_open,
            commands::sessions::get_sessions,
            commands::sessions::get_session,
            commands::sessions::update_session,
            commands::sessions::delete_session,
            commands::sessions::search_sessions,
            commands::device_notes::create_device_note,
            commands::device_notes::get_device_notes,
            commands::device_notes::update_device_note,
            commands::device_notes::delete_device_note,
            commands::device_notes::search_device_notes,
            commands::inventory::get_inventory_providers,
            commands::inventory::get_inventory_sources,
            commands::inventory::configure_inventory_source,
            commands::inventory::delete_inventory_source,
            commands::inventory::test_inventory_source,
            commands::inventory::get_inventory_devices,
            commands::folders::create_folder,
            commands::folders::get_folders,
            commands::folders::update_folder,
            commands::folders::delete_folder,
            commands::groups::create_session_group,
            commands::groups::get_session_groups,
            commands::groups::update_session_group,
            commands::groups::delete_session_group,
            commands::groups::get_session_group_members,
            commands::groups::set_session_group_members,
            commands::credentials::store_credential,
            commands::credentials::update_credential,
            commands::credentials::get_credential_secret,
            commands::credentials::get_credential_profiles,
            commands::credentials::delete_credential,
            commands::serial::list_serial_ports,
            commands::known_hosts::get_known_hosts,
            commands::known_hosts::verify_host_key,
            commands::known_hosts::trust_host_key,
            commands::known_hosts::remove_known_host,
            commands::data::export_sessions_json,
            commands::data::export_sessions_csv,
            commands::data::import_sessions_json,
            commands::data::write_text_file_to_path,
            commands::data::read_text_file_from_path,
            commands::data::clear_recent_sessions,
            commands::data::reset_application_data,
            commands::terminal::spawn_terminal,
            commands::terminal::inspect_ssh_host_key,
            commands::terminal::write_terminal,
            commands::terminal::resize_terminal,
            commands::terminal::close_terminal,
            commands::terminal_logging::start_terminal_logging,
            commands::terminal_logging::stop_terminal_logging,
            commands::terminal_logging::get_terminal_logging_status,
            commands::local_files::list_local_directory,
            commands::local_files::create_local_directory,
            commands::local_files::rename_local_entry,
            commands::local_files::delete_local_entry,
            commands::sftp::list_sftp_directory,
            commands::sftp::create_sftp_directory,
            commands::sftp::rename_sftp_entry,
            commands::sftp::delete_sftp_entry,
            commands::sftp::start_sftp_upload,
            commands::sftp::start_sftp_upload_batch,
            commands::sftp::start_sftp_download,
            commands::sftp::start_sftp_download_batch,
            commands::sftp::pause_sftp_transfer,
            commands::sftp::resume_sftp_transfer,
            commands::sftp::cancel_sftp_transfer,
            commands::scp::start_scp_upload,
            commands::scp::start_scp_download,
            commands::tunnels::start_local_tunnel,
            commands::tunnels::start_remote_tunnel,
            commands::tunnels::start_dynamic_tunnel,
            commands::tunnels::list_ssh_tunnels,
            commands::tunnels::stop_ssh_tunnel,
            commands::diagnostics::start_ssh_diagnostic,
            commands::diagnostics::cancel_ssh_diagnostic,
            commands::multi_exec::classify_multi_exec_command,
            commands::multi_exec::start_multi_exec,
            commands::multi_exec::cancel_multi_exec,
            commands::vault_commands::inspect_vault_command,
            commands::vault_commands::execute_vault_command,
            commands::monitoring::create_monitor_definition,
            commands::monitoring::get_monitor_definitions,
            commands::monitoring::set_monitor_enabled,
            commands::monitoring::set_monitor_interval,
            commands::monitoring::delete_monitor_definition,
            commands::monitoring::run_monitor_now,
            commands::monitoring_data::get_monitor_samples,
            commands::monitoring_data::get_monitor_sample_detail,
            commands::monitoring_data::get_monitor_incidents,
            commands::monitoring_data::acknowledge_monitor_incident,
            commands::monitoring_data::unacknowledge_monitor_incident,
            commands::monitoring_data::capture_monitor_baseline,
            commands::monitoring_data::get_monitor_baselines,
            commands::monitoring_data::compare_monitor_baseline,
            commands::monitoring_data::delete_monitor_baseline,
            commands::monitoring_data::create_monitor_maintenance,
            commands::monitoring_data::get_monitor_maintenance,
            commands::monitoring_data::delete_monitor_maintenance,
            commands::snippets::get_snippets,
            commands::snippets::create_snippet,
            commands::snippets::update_snippet,
            commands::snippets::delete_snippet,
            commands::bmc::create_bmc_webview,
            commands::bmc::set_bmc_webview_bounds,
            commands::bmc::set_bmc_webview_visible,
            commands::bmc::reload_bmc_webview,
            commands::bmc::close_bmc_webview,
            commands::bmc::test_bmc_connection,
            commands::vnc::launch_vnc_viewer,
            commands::vnc::start_vnc_proxy,
            commands::vnc::get_vnc_proxy_diagnostics,
            commands::vnc::stop_vnc_proxy,
            stop_monitor_worker_for_update,
            updater_proxy::check_stable_update,
            restart_monitor_worker_after_update_failure,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
