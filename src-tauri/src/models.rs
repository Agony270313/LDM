use serde::{Deserialize, Serialize};

fn default_language() -> String {
    "en".to_string()
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

fn default_max_concurrent() -> usize {
    3
}

fn default_post_action() -> String {
    "sound".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RequestHeaders {
    pub referer: Option<String>,
    pub cookie: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Paused,
    Completed,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkState {
    pub index: usize,
    pub start: u64,
    pub end: u64,
    pub downloaded: u64,
}

impl ChunkState {
    pub fn total(&self) -> u64 {
        if self.end >= self.start {
            self.end - self.start + 1
        } else {
            0
        }
    }

    pub fn is_done(&self) -> bool {
        self.downloaded >= self.total()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: String,
    pub url: String,
    pub file_name: String,
    pub save_dir: String,
    pub file_path: String,
    pub total_size: Option<u64>,
    pub downloaded: u64,
    pub supports_range: bool,
    pub connections: usize,
    pub status: DownloadStatus,
    pub error: Option<String>,
    pub created_at: u64,
    pub chunks: Vec<ChunkState>,
    #[serde(default)]
    pub speed_bps: u64,
    #[serde(default)]
    pub eta_secs: Option<u64>,
    /// Server validators captured when the download was probed. Used with `If-Range`
    /// so a resume never stitches bytes from two different versions of a file.
    #[serde(default)]
    pub etag: Option<String>,
    #[serde(default)]
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub default_dir: String,
    pub default_connections: usize,
    pub speed_limit_kbps: u64,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default = "default_false")]
    pub launch_on_startup: bool,
    #[serde(default = "default_max_concurrent")]
    pub max_concurrent: usize,
    #[serde(default = "default_false")]
    pub categorize_by_type: bool,
    #[serde(default = "default_post_action")]
    pub post_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeResult {
    pub final_url: String,
    pub file_name: String,
    pub total_size: Option<u64>,
    pub supports_range: bool,
    #[serde(default)]
    pub etag: Option<String>,
    #[serde(default)]
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub download_url: Option<String>,
    pub sha256_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BridgePrefillPayload {
    pub url: String,
    pub file_name: Option<String>,
    pub referer: Option<String>,
    pub cookie: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TickPayload {
    pub downloads: Vec<DownloadItem>,
    pub total_speed_bps: u64,
    pub active_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BridgePairRequestPayload {
    pub request_id: String,
    pub origin: String,
}
