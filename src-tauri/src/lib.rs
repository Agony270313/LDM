mod bridge;
mod engine;
mod models;
mod updater;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::engine::DownloadManager;
use crate::models::{AppSettings, DownloadItem, ProbeResult, RequestHeaders, UpdateInfo};

struct AppState {
    manager: Arc<DownloadManager>,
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
async fn pause_download(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.manager.pause_download(&id).await
}

#[tauri::command]
async fn resume_download(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.manager.start_download(app, id).await
}

#[tauri::command]
async fn remove_download(
    state: State<'_, AppState>,
    id: String,
    delete_file: bool,
) -> Result<(), String> {
    state.manager.remove_download(&id, delete_file).await
}

#[tauri::command]
async fn update_download_url(
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Result<DownloadItem, String> {
    state.manager.update_download_url(&id, url).await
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
async fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    state.manager.update_settings(settings).await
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
    let manager = Arc::new(DownloadManager::new());
    let ticker_manager = Arc::clone(&manager);
    let bridge_manager = Arc::clone(&manager);

    tauri::Builder::default()
        .manage(AppState { manager })
        .setup(move |app| {
            ticker_manager.spawn_ticker(app.handle().clone());
            bridge::spawn_bridge(app.handle().clone(), bridge_manager);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            get_bridge_port,
            list_downloads,
            probe_url,
            add_download,
            pause_download,
            resume_download,
            remove_download,
            update_download_url,
            clear_completed,
            get_settings,
            save_settings,
            check_for_updates,
            install_update,
            open_in_folder,
            open_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running LDM");
}
