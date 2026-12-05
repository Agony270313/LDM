mod bridge;
mod engine;
mod models;
mod system;
mod updater;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use tauri::{AppHandle, Manager, State, WindowEvent};

use crate::bridge::BridgeState;
use crate::engine::DownloadManager;
use crate::models::{AppSettings, DownloadItem, ProbeResult, RequestHeaders, UpdateInfo};

struct AppState {
    manager: Arc<DownloadManager>,
    bridge: Arc<BridgeState>,
}

#[tauri::command]
fn bridge_pair_respond(state: State<'_, AppState>, request_id: String, approve: bool) -> Result<(), String> {
    state.bridge.respond(&request_id, approve)
}

#[tauri::command]
fn bridge_reset_pairing(state: State<'_, AppState>) {
    state.bridge.reset_token();
}

#[tauri::command]
fn get_app_version() -> String {
    updater::CURRENT_VERSION.to_string()
}

#[tauri::command]
fn get_bridge_port() -> u16 {
    bridge::BRIDGE_PORT
}

#[tauri::command]
async fn pick_folder(initial_dir: Option<String>) -> Result<Option<String>, String> {
    let mut dialog = rfd::AsyncFileDialog::new();
    if let Some(dir) = initial_dir {
        let p = Path::new(&dir);
        if p.exists() {
            dialog = dialog.set_directory(p);
        }
    }
    let picked = dialog.pick_folder().await;
    Ok(picked.map(|h| h.path().to_string_lossy().to_string()))
}

#[tauri::command]
async fn list_downloads(state: State<'_, AppState>) -> Result<Vec<DownloadItem>, String> {
    Ok(state.manager.list_downloads().await)
}

#[tauri::command]
async fn probe_url(
    state: State<'_, AppState>,
    url: String,
    headers: Option<RequestHeaders>,
) -> Result<ProbeResult, String> {
    let hdrs = headers.unwrap_or_default();
    state.manager.probe_url_with_headers(&url, &hdrs).await
}

#[tauri::command]
async fn add_download(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    save_dir: Option<String>,
    file_name: Option<String>,
    connections: Option<usize>,
    headers: Option<RequestHeaders>,
) -> Result<DownloadItem, String> {
    let hdrs = headers.unwrap_or_default();
    state
        .manager
        .add_download_with_headers(app, url, save_dir, file_name, connections, hdrs)
        .await
}

#[tauri::command]
async fn add_batch_downloads(
    app: AppHandle,
    state: State<'_, AppState>,
    urls: Vec<String>,
    save_dir: Option<String>,
    connections: Option<usize>,
) -> Result<(usize, usize), String> {
    state
        .manager
        .add_batch_downloads(app, urls, save_dir, connections)
        .await
}

#[tauri::command]
async fn pause_download(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.manager.pause_download(app, &id).await
}

#[tauri::command]
async fn resume_download(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.manager.start_download(app, id).await
}

#[tauri::command]
async fn remove_download(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    delete_file: bool,
) -> Result<(), String> {
    state.manager.remove_download(app, &id, delete_file).await
}

#[tauri::command]
async fn update_download_url(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Result<DownloadItem, String> {
    state.manager.update_download_url(app, &id, url).await
}

#[tauri::command]
async fn clear_completed(state: State<'_, AppState>) -> Result<(), String> {
    state.manager.clear_completed().await
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.manager.get_settings().await)
}

#[tauri::command]
async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let saved = state.manager.update_settings(settings).await?;
    state.manager.schedule_queue(app).await;
    Ok(saved)
}

#[tauri::command]
async fn execute_post_action(state: State<'_, AppState>, action: String) -> Result<(), String> {
    state.manager.reset_power_post_action().await;
    system::execute_power_action(&action)
}

#[tauri::command]
async fn check_for_updates(state: State<'_, AppState>) -> Result<UpdateInfo, String> {
    updater::check_for_updates(state.manager.client()).await
}

#[tauri::command]
async fn install_update(
    app: AppHandle,
    state: State<'_, AppState>,
    download_url: String,
    sha256_url: Option<String>,
) -> Result<(), String> {
    updater::install_update(app, state.manager.client(), download_url, sha256_url).await
}

#[tauri::command]
fn open_in_folder(path: String) -> Result<(), String> {
    let target = Path::new(&path);
    if target.exists() {
        #[cfg(windows)]
        {
            Command::new("explorer")
                .arg(format!("/select,{}", path))
                .spawn()
                .map_err(|e| format!("Could not open folder: {e}"))?;
            return Ok(());
        }
    }
    if let Some(parent) = target.parent() {
        if parent.exists() {
            #[cfg(windows)]
            {
                Command::new("explorer")
                    .arg(parent)
                    .spawn()
                    .map_err(|e| format!("Could not open folder: {e}"))?;
                return Ok(());
            }
        }
    }
    Err("File or folder not found".to_string())
}

#[tauri::command]
fn open_file(path: String) -> Result<(), String> {
    let target = Path::new(&path);
    if !target.exists() {
        return Err("File not found".to_string());
    }
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Could not open file: {e}"))?;
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        Err("Unsupported operating system".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let start_minimized = std::env::args().any(|a| a == "--minimized");
    let manager = Arc::new(DownloadManager::new());
    let bridge_state = Arc::new(BridgeState::load(manager.data_dir()));
    let bridge_for_server = Arc::clone(&bridge_state);
    let ticker_manager = Arc::clone(&manager);
    let bridge_manager = Arc::clone(&manager);
    let close_manager = Arc::clone(&manager);

    tauri::Builder::default()
        .manage(AppState {
            manager,
            bridge: bridge_state,
        })
        .setup(move |app| {
            let _ = system::setup_tray(app.handle());
            if start_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.hide();
                }
            }
            ticker_manager.spawn_ticker(app.handle().clone());
            bridge::spawn_bridge(app.handle().clone(), bridge_manager, bridge_for_server);
            Ok(())
        })
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if close_manager.should_minimize_to_tray() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            get_bridge_port,
            bridge_pair_respond,
            bridge_reset_pairing,
            pick_folder,
            list_downloads,
            probe_url,
            add_download,
            add_batch_downloads,
            pause_download,
            resume_download,
            remove_download,
            update_download_url,
            clear_completed,
            get_settings,
            save_settings,
            execute_post_action,
            check_for_updates,
            install_update,
            open_in_folder,
            open_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running LDM");
}
