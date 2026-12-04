use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::fs::FileExt;

use futures_util::StreamExt;
use reqwest::header::{ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, COOKIE, RANGE, REFERER, USER_AGENT};
use reqwest::Client;
use tauri::{AppHandle, Emitter};
use tokio::sync::{Mutex, RwLock};
use url::Url;
use uuid::Uuid;

use crate::models::{AppSettings, ChunkState, DownloadItem, DownloadStatus, ProbeResult, RequestHeaders, TickPayload};

const MIN_SPLIT_SIZE: u64 = 1024 * 1024;
const MIN_STEAL_BYTES: u64 = 512 * 1024;
const WRITE_BUFFER_BYTES: usize = 256 * 1024;
const MAX_CHUNK_RETRIES: usize = 5;

struct LiveChunk {
    start: u64,
    end: AtomicU64,
    downloaded: AtomicU64,
    done: AtomicBool,
}

impl LiveChunk {
    fn from_state(c: &ChunkState) -> Arc<Self> {
        Arc::new(Self {
            start: c.start,
            end: AtomicU64::new(c.end),
            downloaded: AtomicU64::new(c.downloaded),
            done: AtomicBool::new(c.is_done()),
        })
    }

    fn to_state(&self, index: usize) -> ChunkState {
        ChunkState {
            index,
            start: self.start,
            end: self.end.load(Ordering::Acquire),
            downloaded: self.downloaded.load(Ordering::Acquire),
        }
    }
}

struct ActiveControl {
    stop_flag: Arc<AtomicBool>,
    pause_mode: Arc<AtomicBool>,
    live_chunks: Arc<StdMutex<Vec<Arc<LiveChunk>>>>,
    single_progress: Arc<AtomicU64>,
    speed_bps: Arc<AtomicU64>,
}

pub struct DownloadManager {
    client: Client,
    downloads: Arc<RwLock<Vec<DownloadItem>>>,
    controls: Arc<Mutex<HashMap<String, ActiveControl>>>,
    headers_map: Arc<RwLock<HashMap<String, RequestHeaders>>>,
    settings: Arc<RwLock<AppSettings>>,
    minimize_to_tray: Arc<AtomicBool>,
    state_path: PathBuf,
    settings_path: PathBuf,
}

impl DownloadManager {
    pub fn new() -> Self {
        let data_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("LDM");
        let _ = fs::create_dir_all(&data_dir);

        let default_dir = dirs::download_dir()
            .unwrap_or_else(|| data_dir.clone())
            .to_string_lossy()
            .to_string();

        let state_path = data_dir.join("downloads.json");
        let settings_path = data_dir.join("settings.json");

        let settings = fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| serde_json::from_str::<AppSettings>(&s).ok())
            .unwrap_or(AppSettings {
                default_dir,
                default_connections: 8,
                speed_limit_kbps: 0,
                language: "en".to_string(),
                auto_check_updates: true,
                minimize_to_tray: true,
                launch_on_startup: false,
                max_concurrent: 3,
                categorize_by_type: false,
                post_action: "sound".to_string(),
            });

        let mut downloads = fs::read_to_string(&state_path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<DownloadItem>>(&s).ok())
            .unwrap_or_default();

        for item in &mut downloads {
            if item.status == DownloadStatus::Downloading || item.status == DownloadStatus::Queued {
                item.status = DownloadStatus::Paused;
            }
            item.speed_bps = 0;
            item.eta_secs = None;
        }

        let client = Client::builder()
            .user_agent(format!("LDM/{} (Windows NT 10.0; Win64; x64)", env!("CARGO_PKG_VERSION")))
            .redirect(reqwest::redirect::Policy::limited(10))
            .connect_timeout(Duration::from_secs(20))
            .pool_max_idle_per_host(32)
            .build()
            .expect("failed to create http client");

        let minimize_to_tray = Arc::new(AtomicBool::new(settings.minimize_to_tray));

        Self {
            client,
            downloads: Arc::new(RwLock::new(downloads)),
            controls: Arc::new(Mutex::new(HashMap::new())),
            headers_map: Arc::new(RwLock::new(HashMap::new())),
            settings: Arc::new(RwLock::new(settings)),
            minimize_to_tray,
            state_path,
            settings_path,
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn should_minimize_to_tray(&self) -> bool {
        self.minimize_to_tray.load(Ordering::Relaxed)
    }

    pub async fn get_settings(&self) -> AppSettings {
        self.settings.read().await.clone()
    }

    pub async fn update_settings(&self, mut next: AppSettings) -> Result<AppSettings, String> {
        next.default_connections = next.default_connections.clamp(1, 32);
        next.max_concurrent = next.max_concurrent.clamp(1, 10);
        if next.language != "tr" && next.language != "en" {
            next.language = "en".to_string();
        }
        if !matches!(next.post_action.as_str(), "none" | "sound" | "sleep" | "shutdown") {
            next.post_action = "none".to_string();
        }
        if next.default_dir.trim().is_empty() {
            return Err("Save directory cannot be empty".to_string());
        }
        fs::create_dir_all(&next.default_dir).map_err(|e| format!("Could not create folder: {e}"))?;

        let prev_startup = self.settings.read().await.launch_on_startup;
        if prev_startup != next.launch_on_startup {
            crate::system::set_launch_on_startup(next.launch_on_startup)?;
        }

        {
            let mut guard = self.settings.write().await;
            *guard = next.clone();
        }
        self.minimize_to_tray.store(next.minimize_to_tray, Ordering::Relaxed);
        self.persist_settings().await;
        Ok(next)
    }

    pub async fn reset_power_post_action(&self) {
        let mut guard = self.settings.write().await;
        if guard.post_action == "sleep" || guard.post_action == "shutdown" {
            guard.post_action = "none".to_string();
            drop(guard);
            self.persist_settings().await;
        }
    }

    pub async fn list_downloads(&self) -> Vec<DownloadItem> {
        self.downloads.read().await.clone()
    }

    pub async fn probe_url_with_headers(
        &self,
        raw_url: &str,
        headers: &RequestHeaders,
    ) -> Result<ProbeResult, String> {
        let parsed = Url::parse(raw_url.trim()).map_err(|_| "Invalid URL".to_string())?;
        if parsed.scheme() != "http" && parsed.scheme() != "https" {
            return Err("Only HTTP and HTTPS URLs are supported".to_string());
        }

        let mut total_size = None;
        let mut supports_range = false;
        let mut final_url = parsed.to_string();
        let mut cd_header: Option<String> = None;
        let mut succeeded = false;
        let mut last_err: Option<String> = None;

        match apply_request_headers(self.client.head(parsed.as_str()), headers).send().await {
            Ok(resp) if resp.status().is_success() => {
                succeeded = true;
                final_url = resp.url().to_string();
                if let Some(len) = resp
                    .headers()
                    .get(CONTENT_LENGTH)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok())
                {
                    if len > 0 {
                        total_size = Some(len);
                    }
                }
                if let Some(ar) = resp.headers().get(ACCEPT_RANGES).and_then(|v| v.to_str().ok()) {
                    supports_range = ar.to_ascii_lowercase().contains("bytes");
                }
                if let Some(cd) = resp.headers().get(CONTENT_DISPOSITION).and_then(|v| v.to_str().ok()) {
                    cd_header = Some(cd.to_string());
                }
            }
            Ok(resp) => {
                last_err = Some(format!("HTTP {}", resp.status().as_u16()));
            }
            Err(e) => {
                last_err = Some(format!("Connection error: {e}"));
            }
        }

        if !succeeded || total_size.is_none() || !supports_range {
            match apply_request_headers(
                self.client.get(&final_url).header(RANGE, "bytes=0-0"),
                headers,
            )
            .send()
            .await
            {
                Ok(resp) if resp.status().is_success() || resp.status().as_u16() == 206 => {
                    succeeded = true;
                    final_url = resp.url().to_string();
                    if resp.status().as_u16() == 206 {
                        supports_range = true;
                        if let Some(cr) = resp.headers().get(CONTENT_RANGE).and_then(|v| v.to_str().ok()) {
                            if let Some(total) = parse_content_range_total(cr) {
                                total_size = Some(total);
                            }
                        }
                    } else if total_size.is_none() {
                        total_size = resp
                            .headers()
                            .get(CONTENT_LENGTH)
                            .and_then(|v| v.to_str().ok())
                            .and_then(|s| s.parse::<u64>().ok())
                            .filter(|&n| n > 0);
                    }
                    if cd_header.is_none() {
                        if let Some(cd) = resp.headers().get(CONTENT_DISPOSITION).and_then(|v| v.to_str().ok()) {
                            cd_header = Some(cd.to_string());
                        }
                    }
                }
                Ok(resp) => {
                    last_err = Some(format!("HTTP {}", resp.status().as_u16()));
                }
                Err(e) => {
                    last_err = Some(format!("Connection error: {e}"));
                }
            }
        }

        if !succeeded {
            return Err(last_err.unwrap_or_else(|| "Unable to reach URL".to_string()));
        }

        let file_name = extract_filename(cd_header.as_deref(), &final_url);

        Ok(ProbeResult {
            final_url,
            file_name,
            total_size,
            supports_range,
        })
    }

    pub async fn add_download_with_headers(
        self: &Arc<Self>,
        app: AppHandle,
        url: String,
        save_dir: Option<String>,
        file_name: Option<String>,
        connections: Option<usize>,
        headers: RequestHeaders,
    ) -> Result<DownloadItem, String> {
        let probe = self.probe_url_with_headers(&url, &headers).await?;
        let settings = self.settings.read().await.clone();

        let raw_name = file_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(probe.file_name);
        let safe_name = sanitize_filename(&raw_name);

        let custom_dir = save_dir.filter(|s| !s.trim().is_empty());
        let dir = match custom_dir {
            Some(d) => {
                if settings.categorize_by_type && d.eq_ignore_ascii_case(&settings.default_dir) {
                    apply_category_folder(&d, &safe_name)
                } else {
                    d
                }
            }
            None => {
                if settings.categorize_by_type {
                    apply_category_folder(&settings.default_dir, &safe_name)
                } else {
                    settings.default_dir
                }
            }
        };
        fs::create_dir_all(&dir).map_err(|e| format!("Could not create folder: {e}"))?;

        let conn_count = connections
            .unwrap_or(settings.default_connections)
            .clamp(1, 32);

        let chunks = build_chunks(probe.total_size, probe.supports_range, conn_count);
        let effective_conns = if chunks.is_empty() { 1 } else { chunks.len() };

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let item = {
            let mut list = self.downloads.write().await;
            let reserved: Vec<String> = list.iter().map(|d| d.file_path.to_ascii_lowercase()).collect();
            let final_path = unique_file_path(Path::new(&dir), &safe_name, &reserved);
            let final_name = final_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or(safe_name);

            let entry = DownloadItem {
                id: Uuid::new_v4().to_string(),
                url: probe.final_url,
                file_name: final_name,
                save_dir: dir,
                file_path: final_path.to_string_lossy().to_string(),
                total_size: probe.total_size,
                downloaded: 0,
                supports_range: probe.supports_range,
                connections: effective_conns,
                status: DownloadStatus::Queued,
                error: None,
                created_at: now,
                chunks,
                speed_bps: 0,
                eta_secs: None,
            };
            list.insert(0, entry.clone());
            entry
        };

        if headers.referer.is_some() || headers.cookie.is_some() || headers.user_agent.is_some() {
            let mut hmap = self.headers_map.write().await;
            hmap.insert(item.id.clone(), headers);
        }

        self.persist_state().await;
        self.schedule_queue(app).await;

        let current = self
            .downloads
            .read()
            .await
            .iter()
            .find(|d| d.id == item.id)
            .cloned()
            .unwrap_or(item);
        Ok(current)
    }

    pub async fn add_batch_downloads(
        self: &Arc<Self>,
        app: AppHandle,
        urls: Vec<String>,
        save_dir: Option<String>,
        connections: Option<usize>,
    ) -> Result<(usize, usize), String> {
        let mut added = 0usize;
        let mut failed = 0usize;
        for raw in urls {
            let u = raw.trim().to_string();
            if u.is_empty() {
                continue;
            }
            match self
                .add_download_with_headers(
                    app.clone(),
                    u,
                    save_dir.clone(),
                    None,
                    connections,
                    RequestHeaders::default(),
                )
                .await
            {
                Ok(_) => added += 1,
                Err(_) => failed += 1,
            }
        }
        if added == 0 && failed > 0 {
            return Err("No valid URLs could be added".to_string());
        }
        Ok((added, failed))
    }

    pub fn schedule_queue(
        self: &Arc<Self>,
        app: AppHandle,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
        let manager = Arc::clone(self);
        Box::pin(async move {
            let max_conc = manager.settings.read().await.max_concurrent.clamp(1, 10);
            loop {
                let active_now = manager.controls.lock().await.len();
                if active_now >= max_conc {
                    break;
                }
                let next_id = {
                    let list = manager.downloads.read().await;
                    list.iter()
                        .rev()
                        .find(|d| d.status == DownloadStatus::Queued)
                        .map(|d| d.id.clone())
                };
                let Some(id) = next_id else {
                    break;
                };
                if manager.spawn_download_now(app.clone(), id).await.is_err() {
                    break;
                }
            }
        })
    }

    pub async fn start_download(self: &Arc<Self>, app: AppHandle, id: String) -> Result<(), String> {
        let max_conc = self.settings.read().await.max_concurrent.clamp(1, 10);
        let active_now = self.controls.lock().await.len();
        if active_now >= max_conc {
            let mut list = self.downloads.write().await;
            let entry = list
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or_else(|| "Download not found".to_string())?;
            if entry.status != DownloadStatus::Completed && entry.status != DownloadStatus::Downloading {
                entry.status = DownloadStatus::Queued;
                entry.error = None;
            }
            drop(list);
            self.persist_state().await;
            return Ok(());
        }
        self.spawn_download_now(app, id).await
    }

    async fn spawn_download_now(self: &Arc<Self>, app: AppHandle, id: String) -> Result<(), String> {
        {
            let controls = self.controls.lock().await;
            if controls.contains_key(&id) {
                return Ok(());
            }
        }

        let item = {
            let mut list = self.downloads.write().await;
            let entry = list
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or_else(|| "Download not found".to_string())?;
            if entry.status == DownloadStatus::Completed {
                return Ok(());
            }
            let part_exists = part_file_path(&entry.file_path).exists();
            if !entry.supports_range || entry.chunks.is_empty() || !part_exists {
                entry.downloaded = 0;
                entry.chunks = build_chunks(entry.total_size, entry.supports_range, entry.connections);
            }
            entry.status = DownloadStatus::Downloading;
            entry.error = None;
            entry.clone()
        };

        let live_vec: Vec<Arc<LiveChunk>> = item.chunks.iter().map(LiveChunk::from_state).collect();
        let live_chunks = Arc::new(StdMutex::new(live_vec));
        let single_progress = Arc::new(AtomicU64::new(item.downloaded));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let pause_mode = Arc::new(AtomicBool::new(false));
        let speed_bps = Arc::new(AtomicU64::new(0));

        {
            let mut controls = self.controls.lock().await;
            controls.insert(
                id.clone(),
                ActiveControl {
                    stop_flag: stop_flag.clone(),
                    pause_mode: pause_mode.clone(),
                    live_chunks: live_chunks.clone(),
                    single_progress: single_progress.clone(),
                    speed_bps: speed_bps.clone(),
                },
            );
        }

        self.persist_state().await;
        let manager = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            manager
                .run_download_task(app, item, stop_flag, pause_mode, live_chunks, single_progress)
                .await;
        });

        Ok(())
    }

    pub async fn pause_download(self: &Arc<Self>, app: AppHandle, id: &str) -> Result<(), String> {
        let mut was_running = false;
        {
            let controls = self.controls.lock().await;
            if let Some(ctrl) = controls.get(id) {
                ctrl.pause_mode.store(true, Ordering::SeqCst);
                ctrl.stop_flag.store(true, Ordering::SeqCst);
                was_running = true;
            }
        }
        if was_running {
            return Ok(());
        }

        let mut list = self.downloads.write().await;
        if let Some(item) = list.iter_mut().find(|d| d.id == id) {
            if item.status == DownloadStatus::Downloading || item.status == DownloadStatus::Queued {
                item.status = DownloadStatus::Paused;
                item.speed_bps = 0;
                item.eta_secs = None;
            }
        }
        drop(list);
        self.persist_state().await;
        self.schedule_queue(app).await;
        Ok(())
    }

    pub async fn remove_download(self: &Arc<Self>, app: AppHandle, id: &str, delete_file: bool) -> Result<(), String> {
        {
            let controls = self.controls.lock().await;
            if let Some(ctrl) = controls.get(id) {
                ctrl.pause_mode.store(false, Ordering::SeqCst);
                ctrl.stop_flag.store(true, Ordering::SeqCst);
            }
        }

        for _ in 0..40 {
            let still_running = self.controls.lock().await.contains_key(id);
            if !still_running {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }

        let removed = {
            let mut list = self.downloads.write().await;
            let pos = list.iter().position(|d| d.id == id);
            pos.map(|idx| list.remove(idx))
        };

        if let Some(item) = removed {
            self.headers_map.write().await.remove(&item.id);
            let part_path = part_file_path(&item.file_path);
            let _ = fs::remove_file(&part_path);
            if delete_file {
                let _ = fs::remove_file(&item.file_path);
            }
        }

        self.persist_state().await;
        self.schedule_queue(app).await;
        Ok(())
    }

    pub async fn update_download_url(self: &Arc<Self>, app: AppHandle, id: &str, new_url: String) -> Result<DownloadItem, String> {
        let parsed = Url::parse(new_url.trim()).map_err(|_| "Invalid URL".to_string())?;
        if parsed.scheme() != "http" && parsed.scheme() != "https" {
            return Err("Only HTTP and HTTPS URLs are supported".to_string());
        }
        self.pause_download(app, id).await?;
        for _ in 0..40 {
            if !self.controls.lock().await.contains_key(id) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }

        let updated = {
            let mut list = self.downloads.write().await;
            let item = list
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or_else(|| "Download not found".to_string())?;
            item.url = parsed.to_string();
            item.error = None;
            if item.status == DownloadStatus::Error {
                item.status = DownloadStatus::Paused;
            }
            item.clone()
        };
        self.persist_state().await;
        Ok(updated)
    }

    pub async fn clear_completed(&self) -> Result<(), String> {
        {
            let mut list = self.downloads.write().await;
            list.retain(|d| d.status != DownloadStatus::Completed);
        }
        self.persist_state().await;
        Ok(())
    }

    pub fn spawn_ticker(self: &Arc<Self>, app: AppHandle) {
        let manager = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(250));
            let mut prev_totals: HashMap<String, (u64, Instant)> = HashMap::new();
            let mut smoothed_speeds: HashMap<String, f64> = HashMap::new();

            loop {
                interval.tick().await;
                let snapshots: Vec<(String, Vec<ChunkState>, u64, Arc<AtomicU64>)> = {
                    let controls = manager.controls.lock().await;
                    controls
                        .iter()
                        .map(|(id, c)| {
                            let chunks_snap: Vec<ChunkState> = c
                                .live_chunks
                                .lock()
                                .map(|vec| {
                                    vec.iter()
                                        .enumerate()
                                        .map(|(i, lc)| lc.to_state(i))
                                        .collect()
                                })
                                .unwrap_or_default();
                            let single = c.single_progress.load(Ordering::Relaxed);
                            (id.clone(), chunks_snap, single, c.speed_bps.clone())
                        })
                        .collect()
                };

                let now = Instant::now();
                let mut total_speed_bps: u64 = 0;
                let mut active_count: usize = 0;

                {
                    let mut list = manager.downloads.write().await;
                    let active_ids: Vec<String> = snapshots.iter().map(|s| s.0.clone()).collect();
                    prev_totals.retain(|k, _| active_ids.contains(k));
                    smoothed_speeds.retain(|k, _| active_ids.contains(k));

                    for (id, chunks_snap, single_val, speed_atomic) in snapshots {
                        if let Some(item) = list.iter_mut().find(|d| d.id == id) {
                            let sum: u64 = if chunks_snap.is_empty() {
                                single_val
                            } else {
                                chunks_snap.iter().map(|c| c.downloaded).sum()
                            };
                            item.downloaded = sum;
                            if !chunks_snap.is_empty() {
                                item.chunks = chunks_snap;
                            }

                            let inst_speed = if let Some((prev_bytes, prev_time)) = prev_totals.get(&id) {
                                let dt = now.duration_since(*prev_time).as_secs_f64();
                                if dt > 0.05 && sum >= *prev_bytes {
                                    (sum - *prev_bytes) as f64 / dt
                                } else {
                                    0.0
                                }
                            } else {
                                0.0
                            };

                            let prev_smooth = *smoothed_speeds.get(&id).unwrap_or(&inst_speed);
                            let smooth = if prev_smooth <= 0.1 {
                                inst_speed
                            } else {
                                prev_smooth * 0.65 + inst_speed * 0.35
                            };
                            smoothed_speeds.insert(id.clone(), smooth);
                            prev_totals.insert(id.clone(), (sum, now));

                            let spd = smooth.max(0.0) as u64;
                            speed_atomic.store(spd, Ordering::Relaxed);
                            item.speed_bps = spd;
                            total_speed_bps = total_speed_bps.saturating_add(spd);
                            active_count += 1;

                            if let Some(total) = item.total_size {
                                if spd > 0 && total > sum {
                                    item.eta_secs = Some((total - sum) / spd);
                                } else {
                                    item.eta_secs = None;
                                }
                            }
                        }
                    }

                    let payload = TickPayload {
                        downloads: list.clone(),
                        total_speed_bps,
                        active_count,
                    };
                    let _ = app.emit("download-tick", payload);
                }
            }
        });
    }

    async fn run_download_task(
        self: Arc<Self>,
        app: AppHandle,
        item: DownloadItem,
        stop_flag: Arc<AtomicBool>,
        pause_mode: Arc<AtomicBool>,
        live_chunks: Arc<StdMutex<Vec<Arc<LiveChunk>>>>,
        single_progress: Arc<AtomicU64>,
    ) {
        let part_path = part_file_path(&item.file_path);

        let result: Result<(), String> = if item.supports_range && !item.chunks.is_empty() && item.total_size.is_some() {
            let total_size = item.total_size.unwrap();
            let file_res = OpenOptions::new()
                .create(true)
                .read(true)
                .write(true)
                .open(&part_path)
                .map_err(|e| format!("Failed to open file: {e}"));

            match file_res {
                Ok(file) => {
                    let existing_len = file.metadata().map(|m| m.len()).unwrap_or(0);
                    if existing_len != total_size {
                        if let Err(e) = file.set_len(total_size) {
                            Err(format!("Failed to preallocate disk space: {e}"))
                        } else {
                            self.download_chunks_dynamic(
                                Arc::new(file),
                                &item,
                                &stop_flag,
                                &live_chunks,
                            )
                            .await
                        }
                    } else {
                        self.download_chunks_dynamic(
                            Arc::new(file),
                            &item,
                            &stop_flag,
                            &live_chunks,
                        )
                        .await
                    }
                }
                Err(e) => Err(e),
            }
        } else {
            self.download_single_stream(&part_path, &item, &stop_flag, &single_progress)
                .await
        };

        let (remaining_active, remaining_speed) = {
            let mut controls = self.controls.lock().await;
            controls.remove(&item.id);
            let cnt = controls.len();
            let spd: u64 = controls
                .values()
                .map(|c| c.speed_bps.load(Ordering::Relaxed))
                .sum();
            (cnt, spd)
        };

        let was_stopped = stop_flag.load(Ordering::SeqCst);
        let was_paused = pause_mode.load(Ordering::SeqCst);

        let final_status_update: Result<(), String> = match result {
            Ok(()) if !was_stopped => {
                if Path::new(&item.file_path).exists() {
                    let _ = fs::remove_file(&item.file_path);
                }
                fs::rename(&part_path, &item.file_path)
                    .map_err(|e| format!("Failed to finalize file: {e}"))
            }
            Ok(()) => Ok(()),
            Err(e) => Err(e),
        };

        let mut just_completed = false;
        let final_chunks: Vec<ChunkState> = live_chunks
            .lock()
            .map(|vec| vec.iter().enumerate().map(|(i, lc)| lc.to_state(i)).collect())
            .unwrap_or_default();

        {
            let mut list = self.downloads.write().await;
            if let Some(entry) = list.iter_mut().find(|d| d.id == item.id) {
                if !final_chunks.is_empty() {
                    entry.downloaded = final_chunks.iter().map(|c| c.downloaded).sum();
                    entry.chunks = final_chunks;
                } else {
                    entry.downloaded = single_progress.load(Ordering::Relaxed);
                }
                entry.speed_bps = 0;
                entry.eta_secs = None;

                if was_stopped {
                    if was_paused {
                        entry.status = DownloadStatus::Paused;
                        entry.error = None;
                    }
                } else {
                    match final_status_update {
                        Ok(()) => {
                            if let Some(sz) = entry.total_size {
                                entry.downloaded = sz;
                            } else {
                                entry.total_size = Some(entry.downloaded);
                            }
                            entry.status = DownloadStatus::Completed;
                            entry.error = None;
                            just_completed = true;
                        }
                        Err(err) => {
                            entry.status = DownloadStatus::Error;
                            entry.error = Some(err);
                        }
                    }
                }
            }
            let payload = TickPayload {
                downloads: list.clone(),
                total_speed_bps: remaining_speed,
                active_count: remaining_active,
            };
            let _ = app.emit("download-tick", payload);
        }

        self.persist_state().await;
        self.schedule_queue(app.clone()).await;

        if just_completed {
            let still_active = self.controls.lock().await.len();
            let any_queued = self
                .downloads
                .read()
                .await
                .iter()
                .any(|d| d.status == DownloadStatus::Queued);
            if still_active == 0 && !any_queued {
                let action = self.settings.read().await.post_action.clone();
                if action != "none" {
                    if action == "sleep" || action == "shutdown" {
                        crate::system::show_main_window(&app);
                    }
                    let _ = app.emit("all-downloads-finished", action);
                }
            }
        }
    }

    async fn download_chunks_dynamic(
        &self,
        file: Arc<fs::File>,
        item: &DownloadItem,
        stop_flag: &Arc<AtomicBool>,
        live_chunks: &Arc<StdMutex<Vec<Arc<LiveChunk>>>>,
    ) -> Result<(), String> {
        let headers = self
            .headers_map
            .read()
            .await
            .get(&item.id)
            .cloned()
            .unwrap_or_default();

        let incomplete: Vec<Arc<LiveChunk>> = live_chunks
            .lock()
            .map(|v| v.iter().filter(|c| !c.done.load(Ordering::Acquire)).cloned().collect())
            .unwrap_or_default();

        if incomplete.is_empty() {
            return Ok(());
        }

        let target_workers = item.connections.clamp(1, 32).max(incomplete.len());
        let worker_count = target_workers as u64;
        let mut initial_assignments: Vec<Option<Arc<LiveChunk>>> = incomplete.into_iter().map(Some).collect();
        while initial_assignments.len() < target_workers {
            initial_assignments.push(None);
        }

        let mut handles = Vec::new();

        for first_opt in initial_assignments {
            let client = self.client.clone();
            let url = item.url.clone();
            let req_headers = headers.clone();
            let file_ref = Arc::clone(&file);
            let stop_ref = Arc::clone(stop_flag);
            let pool_ref = Arc::clone(live_chunks);
            let settings_ref = Arc::clone(&self.settings);

            let handle = tokio::spawn(async move {
                let mut current_opt = match first_opt {
                    Some(c) if !c.done.load(Ordering::Acquire) => Some(c),
                    _ => steal_chunk(&pool_ref),
                };

                while let Some(chunk) = current_opt {
                    if stop_ref.load(Ordering::Relaxed) {
                        return Ok(());
                    }

                    download_one_live_chunk(
                        &client,
                        &url,
                        &req_headers,
                        &file_ref,
                        &chunk,
                        &stop_ref,
                        &settings_ref,
                        worker_count,
                    )
                    .await?;

                    if stop_ref.load(Ordering::Relaxed) {
                        return Ok(());
                    }

                    current_opt = steal_chunk(&pool_ref);
                }
                Ok(())
            });
            handles.push(handle);
        }

        let mut first_err: Option<String> = None;
        for handle in handles {
            match handle.await {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    if first_err.is_none() {
                        first_err = Some(e);
                        stop_flag.store(true, Ordering::SeqCst);
                    }
                }
                Err(e) => {
                    if first_err.is_none() {
                        first_err = Some(format!("Worker panic: {e}"));
                        stop_flag.store(true, Ordering::SeqCst);
                    }
                }
            }
        }

        let _ = file.sync_data();
        if let Some(err) = first_err {
            Err(err)
        } else {
            Ok(())
        }
    }

    async fn download_single_stream(
        &self,
        part_path: &Path,
        item: &DownloadItem,
        stop_flag: &Arc<AtomicBool>,
        single_progress: &Arc<AtomicU64>,
    ) -> Result<(), String> {
        let headers = self
            .headers_map
            .read()
            .await
            .get(&item.id)
            .cloned()
            .unwrap_or_default();

        let resp = apply_request_headers(self.client.get(&item.url), &headers)
            .send()
            .await
            .map_err(|e| format!("Connection error: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Server error: HTTP {}", resp.status().as_u16()));
        }

        let file = Arc::new(
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(part_path)
                .map_err(|e| format!("Failed to open file: {e}"))?,
        );

        let mut stream = resp.bytes_stream();
        let mut offset = 0u64;
        let mut local_buf = Vec::with_capacity(WRITE_BUFFER_BYTES);
        let mut pace_window_start = Instant::now();
        let mut pace_window_bytes = 0u64;

        while let Some(next_chunk) = stream.next().await {
            if stop_flag.load(Ordering::Relaxed) {
                break;
            }
            let bytes = next_chunk.map_err(|e| format!("Stream error: {e}"))?;
            local_buf.extend_from_slice(&bytes);
            pace_window_bytes += bytes.len() as u64;

            if local_buf.len() >= WRITE_BUFFER_BYTES {
                let write_len = local_buf.len() as u64;
                let write_offset = offset;
                let buf_to_write = std::mem::replace(&mut local_buf, Vec::with_capacity(WRITE_BUFFER_BYTES));
                let f = Arc::clone(&file);
                tokio::task::spawn_blocking(move || write_all_at(&f, &buf_to_write, write_offset))
                    .await
                    .map_err(|e| format!("Write error: {e}"))??;
                offset += write_len;
                single_progress.store(offset, Ordering::Relaxed);
            }

            let limit_kbps = self.settings.read().await.speed_limit_kbps;
            if limit_kbps > 0 {
                let limit_bps = (limit_kbps * 1024).max(16 * 1024);
                let expected_secs = pace_window_bytes as f64 / limit_bps as f64;
                let elapsed = pace_window_start.elapsed().as_secs_f64();
                if expected_secs > elapsed {
                    tokio::time::sleep(Duration::from_secs_f64((expected_secs - elapsed).min(0.5))).await;
                }
                if elapsed > 1.0 {
                    pace_window_start = Instant::now();
                    pace_window_bytes = 0;
                }
            }
        }

        if !local_buf.is_empty() {
            let write_len = local_buf.len() as u64;
            let write_offset = offset;
            let f = Arc::clone(&file);
            tokio::task::spawn_blocking(move || write_all_at(&f, &local_buf, write_offset))
                .await
                .map_err(|e| format!("Write error: {e}"))??;
            offset += write_len;
            single_progress.store(offset, Ordering::Relaxed);
        }

        let _ = file.sync_data();
        Ok(())
    }

    async fn persist_state(&self) {
        let data = self.downloads.read().await.clone();
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            let _ = fs::write(&self.state_path, json);
        }
    }

    async fn persist_settings(&self) {
        let data = self.settings.read().await.clone();
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            let _ = fs::write(&self.settings_path, json);
        }
    }
}

fn steal_chunk(pool: &Arc<StdMutex<Vec<Arc<LiveChunk>>>>) -> Option<Arc<LiveChunk>> {
    let mut guard = pool.lock().ok()?;
    let mut best_idx: Option<usize> = None;
    let mut best_rem: u64 = 0;

    for (idx, ch) in guard.iter().enumerate() {
        if ch.done.load(Ordering::Acquire) {
            continue;
        }
        let end = ch.end.load(Ordering::Acquire);
        let safe_pos = ch.start + ch.downloaded.load(Ordering::Acquire) + WRITE_BUFFER_BYTES as u64;
        if end < safe_pos {
            continue;
        }
        let rem = (end + 1).saturating_sub(safe_pos);
        if rem >= 2 * MIN_STEAL_BYTES && rem > best_rem {
            best_rem = rem;
            best_idx = Some(idx);
        }
    }

    let idx = best_idx?;
    let victim = Arc::clone(&guard[idx]);
    let old_end = victim.end.load(Ordering::Acquire);
    let safe_pos = victim.start + victim.downloaded.load(Ordering::Acquire) + WRITE_BUFFER_BYTES as u64;
    if old_end < safe_pos {
        return None;
    }
    let rem = (old_end + 1).saturating_sub(safe_pos);
    if rem < 2 * MIN_STEAL_BYTES {
        return None;
    }

    let new_victim_end = safe_pos + (rem / 2) - 1;
    let new_start = new_victim_end + 1;
    if new_start > old_end {
        return None;
    }

    victim.end.store(new_victim_end, Ordering::Release);
    let fresh = Arc::new(LiveChunk {
        start: new_start,
        end: AtomicU64::new(old_end),
        downloaded: AtomicU64::new(0),
        done: AtomicBool::new(false),
    });
    guard.push(Arc::clone(&fresh));
    Some(fresh)
}

#[allow(clippy::too_many_arguments)]
async fn download_one_live_chunk(
    client: &Client,
    url: &str,
    req_headers: &RequestHeaders,
    file_ref: &Arc<fs::File>,
    chunk: &Arc<LiveChunk>,
    stop_ref: &Arc<AtomicBool>,
    settings_ref: &Arc<RwLock<AppSettings>>,
    worker_count: u64,
) -> Result<(), String> {
    let mut attempt = 0usize;
    loop {
        if stop_ref.load(Ordering::Relaxed) {
            return Ok(());
        }

        let current_done = chunk.downloaded.load(Ordering::Acquire);
        let remaining_start = chunk.start + current_done;
        let current_end = chunk.end.load(Ordering::Acquire);
        if remaining_start > current_end {
            chunk.done.store(true, Ordering::Release);
            return Ok(());
        }

        let range_header = format!("bytes={}-{}", remaining_start, current_end);
        let req = apply_request_headers(client.get(url).header(RANGE, range_header), req_headers)
            .send()
            .await;

        match req {
            Ok(resp) if resp.status().as_u16() == 206 || resp.status().is_success() => {
                let mut stream = resp.bytes_stream();
                let mut offset = remaining_start;
                let mut local_buf = Vec::with_capacity(WRITE_BUFFER_BYTES);
                let mut stream_err: Option<String> = None;
                let mut pace_window_start = Instant::now();
                let mut pace_window_bytes = 0u64;

                while let Some(next_chunk) = stream.next().await {
                    if stop_ref.load(Ordering::Relaxed) {
                        break;
                    }
                    let dyn_end = chunk.end.load(Ordering::Acquire);
                    if offset + local_buf.len() as u64 > dyn_end {
                        break;
                    }
                    match next_chunk {
                        Ok(bytes) => {
                            let len = bytes.len() as u64;
                            let remaining = (dyn_end + 1).saturating_sub(offset + local_buf.len() as u64);
                            let take = len.min(remaining) as usize;
                            if take > 0 {
                                local_buf.extend_from_slice(&bytes[..take]);
                                pace_window_bytes += take as u64;
                            }

                            if local_buf.len() >= WRITE_BUFFER_BYTES {
                                let flush_end = chunk.end.load(Ordering::Acquire);
                                let allowed = (flush_end + 1).saturating_sub(offset) as usize;
                                if local_buf.len() > allowed {
                                    local_buf.truncate(allowed);
                                }
                                if !local_buf.is_empty() {
                                    let write_len = local_buf.len() as u64;
                                    let write_offset = offset;
                                    let buf_to_write = std::mem::replace(
                                        &mut local_buf,
                                        Vec::with_capacity(WRITE_BUFFER_BYTES),
                                    );
                                    let f = Arc::clone(file_ref);
                                    tokio::task::spawn_blocking(move || write_all_at(&f, &buf_to_write, write_offset))
                                        .await
                                        .map_err(|e| format!("Write task failed: {e}"))??;
                                    offset += write_len;
                                    chunk.downloaded.store(offset - chunk.start, Ordering::Release);
                                }
                            }

                            let limit_kbps = settings_ref.read().await.speed_limit_kbps;
                            if limit_kbps > 0 {
                                let per_chunk_bps = ((limit_kbps * 1024) / worker_count).max(16 * 1024);
                                let expected_secs = pace_window_bytes as f64 / per_chunk_bps as f64;
                                let elapsed = pace_window_start.elapsed().as_secs_f64();
                                if expected_secs > elapsed {
                                    let sleep_dur = Duration::from_secs_f64((expected_secs - elapsed).min(0.5));
                                    tokio::time::sleep(sleep_dur).await;
                                }
                                if elapsed > 1.0 {
                                    pace_window_start = Instant::now();
                                    pace_window_bytes = 0;
                                }
                            }

                            if offset + local_buf.len() as u64 > chunk.end.load(Ordering::Acquire) {
                                break;
                            }
                        }
                        Err(e) => {
                            stream_err = Some(format!("Stream error: {e}"));
                            break;
                        }
                    }
                }

                if !local_buf.is_empty() {
                    let flush_end = chunk.end.load(Ordering::Acquire);
                    let allowed = (flush_end + 1).saturating_sub(offset) as usize;
                    if local_buf.len() > allowed {
                        local_buf.truncate(allowed);
                    }
                    if !local_buf.is_empty() {
                        let write_len = local_buf.len() as u64;
                        let write_offset = offset;
                        let f = Arc::clone(file_ref);
                        tokio::task::spawn_blocking(move || write_all_at(&f, &local_buf, write_offset))
                            .await
                            .map_err(|e| format!("Write task failed: {e}"))??;
                        offset += write_len;
                        chunk.downloaded.store(offset - chunk.start, Ordering::Release);
                    }
                }

                if stop_ref.load(Ordering::Relaxed) {
                    return Ok(());
                }

                if offset > chunk.end.load(Ordering::Acquire) {
                    chunk.done.store(true, Ordering::Release);
                    return Ok(());
                }

                attempt += 1;
                if attempt > MAX_CHUNK_RETRIES {
                    return Err(stream_err.unwrap_or_else(|| "Chunk ended unexpectedly".to_string()));
                }
                tokio::time::sleep(Duration::from_millis(400 * attempt as u64)).await;
            }
            Ok(resp) => {
                let status = resp.status();
                attempt += 1;
                if attempt > MAX_CHUNK_RETRIES || status.as_u16() == 403 || status.as_u16() == 404 || status.as_u16() == 410 {
                    return Err(format!("Server error: HTTP {}", status.as_u16()));
                }
                tokio::time::sleep(Duration::from_millis(500 * attempt as u64)).await;
            }
            Err(e) => {
                attempt += 1;
                if attempt > MAX_CHUNK_RETRIES {
                    return Err(format!("Connection error: {e}"));
                }
                tokio::time::sleep(Duration::from_millis(500 * attempt as u64)).await;
            }
        }
    }
}

pub fn category_subfolder(file_name: &str) -> Option<&'static str> {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|s| s.to_str())?
        .to_ascii_lowercase();
    match ext.as_str() {
        "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "iso" | "cab" => Some("Archives"),
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" | "wmv" | "m4v" => Some("Videos"),
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" | "opus" => Some("Music"),
        "exe" | "msi" | "msix" | "bat" | "cmd" | "ps1" | "dmg" | "appimage" | "deb" => Some("Programs"),
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "epub" | "csv" => Some("Documents"),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "psd" | "blend" => Some("Images"),
        _ => None,
    }
}

fn apply_category_folder(base_dir: &str, file_name: &str) -> String {
    if let Some(sub) = category_subfolder(file_name) {
        Path::new(base_dir).join(sub).to_string_lossy().to_string()
    } else {
        base_dir.to_string()
    }
}

fn apply_request_headers(mut builder: reqwest::RequestBuilder, headers: &RequestHeaders) -> reqwest::RequestBuilder {
    if let Some(ref r) = headers.referer {
        if !r.trim().is_empty() {
            builder = builder.header(REFERER, r.trim());
        }
    }
    if let Some(ref c) = headers.cookie {
        if !c.trim().is_empty() {
            builder = builder.header(COOKIE, c.trim());
        }
    }
    if let Some(ref ua) = headers.user_agent {
        if !ua.trim().is_empty() {
            builder = builder.header(USER_AGENT, ua.trim());
        }
    }
    builder
}

#[cfg(windows)]
fn write_all_at(file: &fs::File, mut buf: &[u8], mut offset: u64) -> Result<(), String> {
    while !buf.is_empty() {
        let written = file
            .seek_write(buf, offset)
            .map_err(|e| format!("Disk write error: {e}"))?;
        if written == 0 {
            return Err("Zero bytes written to disk".to_string());
        }
        buf = &buf[written..];
        offset += written as u64;
    }
    Ok(())
}

#[cfg(not(windows))]
fn write_all_at(file: &fs::File, mut buf: &[u8], mut offset: u64) -> Result<(), String> {
    use std::os::unix::fs::FileExt;
    while !buf.is_empty() {
        let written = file
            .write_at(buf, offset)
            .map_err(|e| format!("Disk write error: {e}"))?;
        if written == 0 {
            return Err("Zero bytes written to disk".to_string());
        }
        buf = &buf[written..];
        offset += written as u64;
    }
    Ok(())
}

fn part_file_path(final_path: &str) -> PathBuf {
    PathBuf::from(format!("{final_path}.ldmpart"))
}

fn build_chunks(total_size: Option<u64>, supports_range: bool, connections: usize) -> Vec<ChunkState> {
    let Some(size) = total_size else {
        return Vec::new();
    };
    if size == 0 {
        return Vec::new();
    }
    let count = if supports_range && size >= MIN_SPLIT_SIZE {
        let max_by_size = (size / (512 * 1024)).max(1) as usize;
        connections.clamp(1, 32).min(max_by_size)
    } else {
        1
    };

    let base = size / count as u64;
    let rem = size % count as u64;
    let mut chunks = Vec::with_capacity(count);
    let mut cursor = 0u64;

    for i in 0..count {
        let len = base + if (i as u64) < rem { 1 } else { 0 };
        let end = cursor + len - 1;
        chunks.push(ChunkState {
            index: i,
            start: cursor,
            end,
            downloaded: 0,
        });
        cursor = end + 1;
    }
    chunks
}

fn parse_content_range_total(header: &str) -> Option<u64> {
    let slash = header.rfind('/')?;
    let total_str = header[slash + 1..].trim();
    if total_str == "*" {
        return None;
    }
    total_str.parse::<u64>().ok()
}

fn extract_filename(content_disposition: Option<&str>, final_url: &str) -> String {
    if let Some(cd) = content_disposition {
        for part in cd.split(';') {
            let trimmed = part.trim();
            let lower = trimmed.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("filename*=") {
                let raw = &trimmed[trimmed.len() - rest.len()..];
                let cleaned = raw.trim().trim_matches('"');
                let val = if let Some(idx) = cleaned.find("''") {
                    &cleaned[idx + 2..]
                } else {
                    cleaned
                };
                let decoded = percent_decode(val);
                if !decoded.trim().is_empty() {
                    return sanitize_filename(&decoded);
                }
            }
        }
        for part in cd.split(';') {
            let trimmed = part.trim();
            let lower = trimmed.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("filename=") {
                let raw = &trimmed[trimmed.len() - rest.len()..];
                let cleaned = raw.trim().trim_matches('"');
                if !cleaned.is_empty() {
                    return sanitize_filename(&percent_decode(cleaned));
                }
            }
        }
    }

    if let Ok(parsed) = Url::parse(final_url) {
        if let Some(mut segs) = parsed.path_segments() {
            if let Some(last) = segs.next_back() {
                let decoded = percent_decode(last);
                if !decoded.trim().is_empty() {
                    return sanitize_filename(&decoded);
                }
            }
        }
    }

    "download.bin".to_string()
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        return "download.bin".to_string();
    }
    let stem = Path::new(trimmed)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(trimmed)
        .to_ascii_uppercase();
    let is_reserved = matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if is_reserved {
        format!("_{trimmed}")
    } else {
        trimmed.to_string()
    }
}

fn unique_file_path(dir: &Path, name: &str, reserved_lower: &[String]) -> PathBuf {
    let is_taken = |p: &Path| {
        let lower = p.to_string_lossy().to_ascii_lowercase();
        p.exists() || part_file_path(&p.to_string_lossy()).exists() || reserved_lower.contains(&lower)
    };

    let base = dir.join(name);
    if !is_taken(&base) {
        return base;
    }

    let path = Path::new(name);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    for n in 1..1000 {
        let candidate = dir.join(format!("{stem} ({n}){ext}"));
        if !is_taken(&candidate) {
            return candidate;
        }
    }
    dir.join(format!("{stem}_{}{ext}", Uuid::new_v4()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_range_server(
        payload: Arc<Vec<u8>>,
        slow_start_zero: bool,
    ) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let data = Arc::clone(&payload);
                tokio::spawn(async move {
                    let mut req_buf = [0u8; 4096];
                    let Ok(n) = socket.read(&mut req_buf).await else {
                        return;
                    };
                    let req_str = String::from_utf8_lossy(&req_buf[..n]);
                    let first_line = req_str.lines().next().unwrap_or("");
                    let is_head = first_line.starts_with("HEAD ");
                    let mut range_pair: Option<(usize, usize)> = None;
                    for line in req_str.lines() {
                        if let Some(rest) = line.strip_prefix("Range: bytes=").or_else(|| line.strip_prefix("range: bytes=")) {
                            let parts: Vec<&str> = rest.trim().split('-').collect();
                            if parts.len() == 2 {
                                if let (Ok(s), Ok(e)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) {
                                    range_pair = Some((s, e.min(data.len() - 1)));
                                }
                            }
                        }
                    }

                    if is_head {
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nContent-Disposition: attachment; filename=\"sample.bin\"\r\nConnection: close\r\n\r\n",
                            data.len()
                        );
                        let _ = socket.write_all(resp.as_bytes()).await;
                    } else if let Some((s, e)) = range_pair {
                        let slice = &data[s..=e];
                        let header = format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            s,
                            e,
                            data.len(),
                            slice.len()
                        );
                        let _ = socket.write_all(header.as_bytes()).await;
                        if slow_start_zero && s == 0 {
                            for block in slice.chunks(64 * 1024) {
                                if socket.write_all(block).await.is_err() {
                                    break;
                                }
                                tokio::time::sleep(Duration::from_millis(8)).await;
                            }
                        } else {
                            let _ = socket.write_all(slice).await;
                        }
                    } else {
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                            data.len()
                        );
                        let _ = socket.write_all(header.as_bytes()).await;
                        let _ = socket.write_all(&data).await;
                    }
                    let _ = socket.shutdown().await;
                });
            }
        });
        (addr, handle)
    }

    #[test]
    fn chunk_split_covers_entire_file() {
        let chunks = build_chunks(Some(10_000_003), true, 8);
        assert_eq!(chunks.len(), 8);
        assert_eq!(chunks[0].start, 0);
        assert_eq!(chunks.last().unwrap().end, 10_000_002);
        let sum: u64 = chunks.iter().map(|c| c.total()).sum();
        assert_eq!(sum, 10_000_003);
        for w in chunks.windows(2) {
            assert_eq!(w[0].end + 1, w[1].start);
        }
    }

    #[test]
    fn extracts_filename_from_disposition_and_url() {
        let cd = r#"attachment; filename="astro%20demo.zip""#;
        assert_eq!(extract_filename(Some(cd), "https://example.com/a"), "astro demo.zip");
        assert_eq!(extract_filename(None, "https://example.com/files/test_pack.7z?sig=1"), "test_pack.7z");
    }

    #[test]
    fn sanitizes_reserved_windows_names() {
        assert_eq!(sanitize_filename("CON.txt"), "_CON.txt");
        assert_eq!(sanitize_filename("nul"), "_nul");
        assert_eq!(sanitize_filename("a<b>c:d.zip"), "a_b_c_d.zip");
    }

    #[test]
    fn maps_categories_correctly() {
        assert_eq!(category_subfolder("game.7z"), Some("Archives"));
        assert_eq!(category_subfolder("clip.MP4"), Some("Videos"));
        assert_eq!(category_subfolder("setup.exe"), Some("Programs"));
        assert_eq!(category_subfolder("song.flac"), Some("Music"));
        assert_eq!(category_subfolder("notes.pdf"), Some("Documents"));
        assert_eq!(category_subfolder("model.blend"), Some("Images"));
        assert_eq!(category_subfolder("unknown.xyz"), None);
    }

    #[tokio::test]
    async fn parallel_range_download_matches_payload_exactly() {
        let payload: Arc<Vec<u8>> = Arc::new((0..(4 * 1024 * 1024 + 137)).map(|i| ((i * 31 + 7) % 251) as u8).collect());
        let (addr, server_task) = spawn_range_server(Arc::clone(&payload), false).await;

        let mgr = DownloadManager::new();
        let url = format!("http://{}/sample.bin", addr);
        let probe = mgr.probe_url_with_headers(&url, &RequestHeaders::default()).await.unwrap();
        assert_eq!(probe.file_name, "sample.bin");
        assert_eq!(probe.total_size, Some(payload.len() as u64));
        assert!(probe.supports_range);

        let chunks = build_chunks(probe.total_size, true, 8);
        let temp_file = std::env::temp_dir().join(format!("ldm_test_{}.bin", Uuid::new_v4()));
        let file = OpenOptions::new().create(true).read(true).write(true).open(&temp_file).unwrap();
        file.set_len(payload.len() as u64).unwrap();

        let item = DownloadItem {
            id: "test".to_string(),
            url,
            file_name: "sample.bin".to_string(),
            save_dir: std::env::temp_dir().to_string_lossy().to_string(),
            file_path: temp_file.to_string_lossy().to_string(),
            total_size: Some(payload.len() as u64),
            downloaded: 0,
            supports_range: true,
            connections: 8,
            status: DownloadStatus::Downloading,
            error: None,
            created_at: 0,
            chunks: chunks.clone(),
            speed_bps: 0,
            eta_secs: None,
        };

        let stop_flag = Arc::new(AtomicBool::new(false));
        let live_chunks = Arc::new(StdMutex::new(chunks.iter().map(LiveChunk::from_state).collect()));

        mgr.download_chunks_dynamic(Arc::new(file), &item, &stop_flag, &live_chunks).await.unwrap();
        server_task.abort();

        let written = fs::read(&temp_file).unwrap();
        let _ = fs::remove_file(&temp_file);
        assert_eq!(written.len(), payload.len());
        assert_eq!(written, *payload);
    }

    #[tokio::test]
    async fn dynamic_chunk_stealing_completes_byte_exact() {
        let payload: Arc<Vec<u8>> = Arc::new((0..(6 * 1024 * 1024 + 91)).map(|i| ((i * 19 + 11) % 239) as u8).collect());
        let (addr, server_task) = spawn_range_server(Arc::clone(&payload), true).await;

        let mgr = DownloadManager::new();
        let url = format!("http://{}/sample.bin", addr);
        let chunks = build_chunks(Some(payload.len() as u64), true, 2);
        assert_eq!(chunks.len(), 2);

        let temp_file = std::env::temp_dir().join(format!("ldm_steal_{}.bin", Uuid::new_v4()));
        let file = OpenOptions::new().create(true).read(true).write(true).open(&temp_file).unwrap();
        file.set_len(payload.len() as u64).unwrap();

        let item = DownloadItem {
            id: "steal-test".to_string(),
            url,
            file_name: "sample.bin".to_string(),
            save_dir: std::env::temp_dir().to_string_lossy().to_string(),
            file_path: temp_file.to_string_lossy().to_string(),
            total_size: Some(payload.len() as u64),
            downloaded: 0,
            supports_range: true,
            connections: 2,
            status: DownloadStatus::Downloading,
            error: None,
            created_at: 0,
            chunks: chunks.clone(),
            speed_bps: 0,
            eta_secs: None,
        };

        let stop_flag = Arc::new(AtomicBool::new(false));
        let live_chunks = Arc::new(StdMutex::new(chunks.iter().map(LiveChunk::from_state).collect()));

        mgr.download_chunks_dynamic(Arc::new(file), &item, &stop_flag, &live_chunks).await.unwrap();
        server_task.abort();

        let final_count = live_chunks.lock().unwrap().len();
        assert!(final_count > 2, "expected dynamic work stealing to split slow chunk, got {final_count}");

        let written = fs::read(&temp_file).unwrap();
        let _ = fs::remove_file(&temp_file);
        assert_eq!(written.len(), payload.len());
        assert_eq!(written, *payload);
    }

    #[tokio::test]
    async fn resume_from_partial_chunks_matches_payload_exactly() {
        let payload: Arc<Vec<u8>> = Arc::new((0..(2 * 1024 * 1024 + 55)).map(|i| ((i * 17 + 3) % 241) as u8).collect());
        let (addr, server_task) = spawn_range_server(Arc::clone(&payload), false).await;

        let mgr = DownloadManager::new();
        let url = format!("http://{}/sample.bin", addr);
        let mut chunks = build_chunks(Some(payload.len() as u64), true, 4);
        let temp_file = std::env::temp_dir().join(format!("ldm_resume_{}.bin", Uuid::new_v4()));
        let file = OpenOptions::new().create(true).read(true).write(true).open(&temp_file).unwrap();
        file.set_len(payload.len() as u64).unwrap();

        for ch in &mut chunks {
            let prefill = 100_000usize;
            let start = ch.start as usize;
            write_all_at(&file, &payload[start..start + prefill], ch.start).unwrap();
            ch.downloaded = prefill as u64;
        }

        let item = DownloadItem {
            id: "resume-test".to_string(),
            url,
            file_name: "sample.bin".to_string(),
            save_dir: std::env::temp_dir().to_string_lossy().to_string(),
            file_path: temp_file.to_string_lossy().to_string(),
            total_size: Some(payload.len() as u64),
            downloaded: 400_000,
            supports_range: true,
            connections: 4,
            status: DownloadStatus::Downloading,
            error: None,
            created_at: 0,
            chunks: chunks.clone(),
            speed_bps: 0,
            eta_secs: None,
        };

        let stop_flag = Arc::new(AtomicBool::new(false));
        let live_chunks = Arc::new(StdMutex::new(chunks.iter().map(LiveChunk::from_state).collect()));

        mgr.download_chunks_dynamic(Arc::new(file), &item, &stop_flag, &live_chunks).await.unwrap();
        server_task.abort();

        let written = fs::read(&temp_file).unwrap();
        let _ = fs::remove_file(&temp_file);
        assert_eq!(written.len(), payload.len());
        assert_eq!(written, *payload);
    }
}
