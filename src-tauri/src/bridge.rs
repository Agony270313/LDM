use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use uuid::Uuid;

use crate::engine::{write_atomic, DownloadManager};
use crate::models::{BridgePairRequestPayload, BridgePrefillPayload, RequestHeaders};

pub const BRIDGE_PORT: u16 = 45821;
const MAX_REQUEST_BYTES: usize = 64 * 1024;
const TOKEN_HEADER: &str = "x-ldm-token";
const PAIR_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_PENDING_PAIRS: usize = 8;

#[derive(Debug, Deserialize)]
struct EnqueueRequest {
    url: String,
    file_name: Option<String>,
    referer: Option<String>,
    cookie: Option<String>,
    user_agent: Option<String>,
    #[serde(default = "default_auto_start")]
    auto_start: bool,
}

#[derive(Debug, Deserialize)]
struct PairStatusRequest {
    request_id: String,
}

fn default_auto_start() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PairDecision {
    Pending,
    Approved,
    Denied,
}

struct PendingPair {
    origin: String,
    created: Instant,
    decision: PairDecision,
}

#[derive(Serialize, Deserialize)]
struct StoredPairing {
    token: String,
}

/// Pairing between LDM and its browser extension.
///
/// The extension only learns the token after the user approves it in the LDM window.
/// Every `/enqueue` must carry the token, so other extensions and local programs cannot
/// queue downloads. And before it sends any cookies, the extension asks `/health` to
/// prove it knows the token (an HMAC of a fresh nonce), so a program that grabbed the
/// port while LDM was closed cannot collect the user's cookies.
pub struct BridgeState {
    token: StdMutex<String>,
    pending: StdMutex<HashMap<String, PendingPair>>,
    path: PathBuf,
}

impl BridgeState {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join("bridge.json");
        let token = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<StoredPairing>(&s).ok())
            .map(|p| p.token)
            .filter(|t| t.len() >= 32);
        let state = Self {
            token: StdMutex::new(token.clone().unwrap_or_default()),
            pending: StdMutex::new(HashMap::new()),
            path,
        };
        if token.is_none() {
            state.reset_token();
        }
        state
    }

    fn token(&self) -> String {
        self.token.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Makes a new token, which disconnects every paired browser.
    pub fn reset_token(&self) {
        let fresh = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let stored = StoredPairing { token: fresh.clone() };
        if let Ok(json) = serde_json::to_string(&stored) {
            let _ = write_atomic(&self.path, json.as_bytes());
        }
        *self.token.lock().unwrap_or_else(|e| e.into_inner()) = fresh;
    }

    fn token_matches(&self, presented: &str) -> bool {
        constant_time_eq(self.token().as_bytes(), presented.trim().as_bytes())
    }

    fn proof_for(&self, nonce: &str) -> String {
        hex(&hmac_sha256(self.token().as_bytes(), format!("ldm-health:{nonce}").as_bytes()))
    }

    fn prune(map: &mut HashMap<String, PendingPair>) {
        map.retain(|_, p| p.created.elapsed() < PAIR_TIMEOUT);
    }

    fn open_request(&self, origin: &str) -> Option<String> {
        let mut map = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut map);
        map.retain(|_, p| !(p.origin == origin && p.decision == PairDecision::Pending));
        if map.len() >= MAX_PENDING_PAIRS {
            return None;
        }
        let id = Uuid::new_v4().to_string();
        map.insert(
            id.clone(),
            PendingPair {
                origin: origin.to_string(),
                created: Instant::now(),
                decision: PairDecision::Pending,
            },
        );
        Some(id)
    }

    /// Called from the LDM window when the user answers the pairing prompt.
    pub fn respond(&self, request_id: &str, approve: bool) -> Result<(), String> {
        let mut map = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut map);
        let entry = map
            .get_mut(request_id)
            .ok_or_else(|| "This connection request has expired".to_string())?;
        entry.decision = if approve {
            PairDecision::Approved
        } else {
            PairDecision::Denied
        };
        Ok(())
    }

    /// Answers the extension's poll: (decision, token, request unknown or expired).
    /// The token is handed out once, and only to the origin that asked.
    fn poll(&self, request_id: &str, origin: &str) -> (PairDecision, Option<String>, bool) {
        let mut map = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune(&mut map);
        let Some(entry) = map.get(request_id) else {
            return (PairDecision::Denied, None, true);
        };
        if entry.origin != origin {
            return (PairDecision::Denied, None, false);
        }
        match entry.decision {
            PairDecision::Pending => (PairDecision::Pending, None, false),
            PairDecision::Approved => {
                map.remove(request_id);
                (PairDecision::Approved, Some(self.token()), false)
            }
            PairDecision::Denied => {
                map.remove(request_id);
                (PairDecision::Denied, None, false)
            }
        }
    }
}

pub fn spawn_bridge(app: AppHandle, manager: Arc<DownloadManager>, bridge: Arc<BridgeState>) {
    tauri::async_runtime::spawn(async move {
        let addr = format!("127.0.0.1:{BRIDGE_PORT}");
        let Ok(listener) = TcpListener::bind(&addr).await else {
            return;
        };

        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                continue;
            };
            let app_ref = app.clone();
            let mgr_ref = Arc::clone(&manager);
            let bridge_ref = Arc::clone(&bridge);

            tauri::async_runtime::spawn(async move {
                let Some(req) = read_request(&mut socket).await else {
                    return;
                };
                let resp = handle_request(&app_ref, &mgr_ref, &bridge_ref, &req).await;
                let _ = send_json(&mut socket, resp.status, &resp.cors_origin, &resp.body).await;
            });
        }
    });
}

struct HttpRequest {
    method: String,
    path: String,
    query: String,
    origin: Option<String>,
    token: Option<String>,
    body: Vec<u8>,
}

struct HttpResponse {
    status: u16,
    cors_origin: String,
    body: String,
}

impl HttpResponse {
    fn json(status: u16, cors_origin: &str, body: impl Into<String>) -> Self {
        Self {
            status,
            cors_origin: cors_origin.to_string(),
            body: body.into(),
        }
    }
}

async fn read_request(socket: &mut tokio::net::TcpStream) -> Option<HttpRequest> {
    let mut buf = Vec::with_capacity(4096);
    let mut temp = [0u8; 2048];
    let mut header_end: Option<usize> = None;
    let mut expected_body: usize = 0;

    loop {
        let n = socket.read(&mut temp).await.ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&temp[..n]);
        if buf.len() > MAX_REQUEST_BYTES {
            let _ = send_json(socket, 413, "", r#"{"ok":false,"error":"payload too large"}"#).await;
            return None;
        }
        if header_end.is_none() {
            if let Some(pos) = find_header_end(&buf) {
                header_end = Some(pos);
                let head_str = String::from_utf8_lossy(&buf[..pos]);
                for line in head_str.lines() {
                    if let Some((k, v)) = line.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("content-length") {
                            expected_body = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
            }
        }
        if let Some(pos) = header_end {
            if buf.len() >= pos + 4 + expected_body {
                break;
            }
        }
    }

    let Some(pos) = header_end else {
        let _ = send_json(socket, 400, "", r#"{"ok":false,"error":"malformed request"}"#).await;
        return None;
    };

    let head_str = String::from_utf8_lossy(&buf[..pos]).to_string();
    let body_start = pos + 4;
    let body_end = (body_start + expected_body).min(buf.len());

    let mut lines = head_str.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    let mut origin = None;
    let mut token = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            if key.eq_ignore_ascii_case("origin") {
                origin = Some(v.trim().to_string());
            } else if key.eq_ignore_ascii_case(TOKEN_HEADER) {
                token = Some(v.trim().to_string());
            }
        }
    }

    Some(HttpRequest {
        method,
        path: path.to_string(),
        query: query.to_string(),
        origin,
        token,
        body: buf[body_start..body_end].to_vec(),
    })
}

async fn handle_request(
    app: &AppHandle,
    manager: &Arc<DownloadManager>,
    bridge: &BridgeState,
    req: &HttpRequest,
) -> HttpResponse {
    if let Some(ref orig) = req.origin {
        if !is_allowed_origin(orig) {
            return HttpResponse::json(403, "", r#"{"ok":false,"error":"forbidden origin"}"#);
        }
    }
    let cors = req.origin.as_deref().unwrap_or("");

    if req.method == "OPTIONS" {
        return HttpResponse::json(204, cors, "");
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/health") => {
            let nonce = url::form_urlencoded::parse(req.query.as_bytes())
                .find(|(k, _)| k == "nonce")
                .map(|(_, v)| v.to_string())
                .filter(|n| is_valid_nonce(n));
            let mut body = serde_json::json!({
                "ok": true,
                "app": "LDM",
                "version": env!("CARGO_PKG_VERSION"),
                "port": BRIDGE_PORT,
                "pairing": 1,
            });
            if let Some(n) = nonce {
                body["proof"] = serde_json::Value::String(bridge.proof_for(&n));
            }
            HttpResponse::json(200, cors, body.to_string())
        }
        ("POST", "/pair") => {
            let Some(origin) = req.origin.as_deref() else {
                return HttpResponse::json(403, "", r#"{"ok":false,"error":"origin required"}"#);
            };
            let Some(request_id) = bridge.open_request(origin) else {
                return HttpResponse::json(429, cors, r#"{"ok":false,"error":"too many requests"}"#);
            };
            focus_main_window(app);
            let _ = app.emit(
                "bridge-pair-request",
                BridgePairRequestPayload {
                    request_id: request_id.clone(),
                    origin: origin.to_string(),
                },
            );
            let body = serde_json::json!({ "ok": true, "request_id": request_id });
            HttpResponse::json(200, cors, body.to_string())
        }
        ("POST", "/pair/status") => {
            let Some(origin) = req.origin.as_deref() else {
                return HttpResponse::json(403, "", r#"{"ok":false,"error":"origin required"}"#);
            };
            let Ok(parsed) = serde_json::from_slice::<PairStatusRequest>(&req.body) else {
                return HttpResponse::json(400, cors, r#"{"ok":false,"error":"invalid json"}"#);
            };
            let (decision, token, expired) = bridge.poll(&parsed.request_id, origin);
            let body = match decision {
                PairDecision::Pending => serde_json::json!({ "ok": true, "status": "pending" }),
                PairDecision::Approved => serde_json::json!({ "ok": true, "status": "approved", "token": token }),
                PairDecision::Denied if expired => serde_json::json!({ "ok": true, "status": "expired" }),
                PairDecision::Denied => serde_json::json!({ "ok": true, "status": "denied" }),
            };
            HttpResponse::json(200, cors, body.to_string())
        }
        ("POST", "/enqueue") => {
            if !req.token.as_deref().is_some_and(|t| bridge.token_matches(t)) {
                return HttpResponse::json(401, cors, r#"{"ok":false,"error":"unpaired"}"#);
            }
            let Ok(parsed) = serde_json::from_slice::<EnqueueRequest>(&req.body) else {
                return HttpResponse::json(400, cors, r#"{"ok":false,"error":"invalid json"}"#);
            };
            enqueue(app, manager, parsed, cors).await
        }
        _ => HttpResponse::json(404, cors, r#"{"ok":false,"error":"not found"}"#),
    }
}

async fn enqueue(app: &AppHandle, manager: &Arc<DownloadManager>, req: EnqueueRequest, cors: &str) -> HttpResponse {
    let url = req.url.trim().to_string();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return HttpResponse::json(400, cors, r#"{"ok":false,"error":"invalid url"}"#);
    }

    focus_main_window(app);

    if req.auto_start {
        let headers = RequestHeaders {
            referer: req.referer,
            cookie: req.cookie,
            user_agent: req.user_agent,
        };
        match manager
            .add_download_with_headers(app.clone(), url, None, req.file_name, None, headers)
            .await
        {
            Ok(item) => {
                let _ = app.emit("bridge-enqueued", &item.file_name);
                let body = serde_json::json!({
                    "ok": true,
                    "id": item.id,
                    "file_name": item.file_name
                });
                HttpResponse::json(200, cors, body.to_string())
            }
            Err(err) => {
                let body = serde_json::json!({ "ok": false, "error": err });
                HttpResponse::json(400, cors, body.to_string())
            }
        }
    } else {
        let payload = BridgePrefillPayload {
            url,
            file_name: req.file_name,
            referer: req.referer,
            cookie: req.cookie,
            user_agent: req.user_agent,
        };
        let _ = app.emit("bridge-prefill", payload);
        HttpResponse::json(200, cors, r#"{"ok":true,"mode":"prefill"}"#)
    }
}

fn focus_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

pub fn is_allowed_origin(origin: &str) -> bool {
    let lower = origin.trim().to_ascii_lowercase();
    lower.starts_with("chrome-extension://")
        || lower.starts_with("moz-extension://")
        || lower.starts_with("edge-extension://")
}

fn is_valid_nonce(nonce: &str) -> bool {
    (16..=128).contains(&nonce.len()) && nonce.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= block[i];
        opad[i] ^= block[i];
    }
    let inner = Sha256::new().chain_update(ipad).chain_update(msg).finalize();
    Sha256::new().chain_update(opad).chain_update(inner).finalize().into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn cors_header_lines(origin: &str) -> String {
    if origin.is_empty() {
        String::new()
    } else {
        format!(
            "Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, X-LDM-Token\r\n"
        )
    }
}

async fn send_json(
    socket: &mut tokio::net::TcpStream,
    status: u16,
    cors_origin: &str,
    body: &str,
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        _ => "Error",
    };
    let resp = if status == 204 {
        format!(
            "HTTP/1.1 204 No Content\r\n{}Connection: close\r\n\r\n",
            cors_header_lines(cors_origin)
        )
    } else {
        format!(
            "HTTP/1.1 {status} {reason}\r\n{}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            cors_header_lines(cors_origin),
            body.len(),
            body
        )
    };
    socket.write_all(resp.as_bytes()).await?;
    socket.shutdown().await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_state() -> (BridgeState, PathBuf) {
        let dir = std::env::temp_dir().join(format!("ldm_bridge_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        (BridgeState::load(&dir), dir)
    }

    #[test]
    fn origin_validation_blocks_web_csrf() {
        assert!(is_allowed_origin("chrome-extension://abcdefghijklmnop"));
        assert!(is_allowed_origin("moz-extension://1234-5678"));
        assert!(!is_allowed_origin("https://evil.example.com"));
        assert!(!is_allowed_origin("http://localhost:3000"));
        assert!(!is_allowed_origin("null"));
    }

    #[test]
    fn hmac_matches_rfc4231_vector() {
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(hex(&mac), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    }

    #[test]
    fn token_persists_and_reset_revokes_it() {
        let (state, dir) = temp_state();
        let first = state.token();
        assert!(first.len() >= 32);
        assert!(state.token_matches(&first));
        assert!(!state.token_matches(""));
        assert!(!state.token_matches("wrong"));

        let reloaded = BridgeState::load(&dir);
        assert_eq!(reloaded.token(), first);

        reloaded.reset_token();
        assert!(!reloaded.token_matches(&first));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn health_proof_depends_on_token_and_nonce() {
        let (state, dir) = temp_state();
        let p1 = state.proof_for("abcdefghijklmnop1234");
        assert_eq!(p1, state.proof_for("abcdefghijklmnop1234"));
        assert_ne!(p1, state.proof_for("abcdefghijklmnop9999"));
        let expected = hex(&hmac_sha256(state.token().as_bytes(), b"ldm-health:abcdefghijklmnop1234"));
        assert_eq!(p1, expected);
        assert!(is_valid_nonce("abcdefghijklmnop1234"));
        assert!(!is_valid_nonce("short"));
        assert!(!is_valid_nonce("abcdefghijklmnop-123"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pairing_hands_token_only_after_approval_and_only_once() {
        let (state, dir) = temp_state();
        let origin = "chrome-extension://abc";
        let id = state.open_request(origin).unwrap();

        assert_eq!(state.poll(&id, origin).0, PairDecision::Pending);
        // Another origin cannot pick up this request.
        assert_eq!(state.poll(&id, "chrome-extension://other").1, None);

        state.respond(&id, true).unwrap();
        assert_eq!(state.poll(&id, "chrome-extension://other").1, None);
        let (decision, token, _) = state.poll(&id, origin);
        assert_eq!(decision, PairDecision::Approved);
        assert_eq!(token.as_deref(), Some(state.token().as_str()));

        let (_, again, expired) = state.poll(&id, origin);
        assert!(again.is_none());
        assert!(expired);

        let denied = state.open_request(origin).unwrap();
        state.respond(&denied, false).unwrap();
        let (decision, token, _) = state.poll(&denied, origin);
        assert_eq!(decision, PairDecision::Denied);
        assert!(token.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
