use std::sync::Arc;

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::engine::DownloadManager;
use crate::models::{BridgePrefillPayload, RequestHeaders};

pub const BRIDGE_PORT: u16 = 45821;
const MAX_REQUEST_BYTES: usize = 64 * 1024;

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

fn default_auto_start() -> bool {
    true
}

pub fn spawn_bridge(app: AppHandle, manager: Arc<DownloadManager>) {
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

            tauri::async_runtime::spawn(async move {
                let mut buf = Vec::with_capacity(4096);
                let mut temp = [0u8; 2048];
                let mut header_end: Option<usize> = None;
                let mut expected_body: usize = 0;

                loop {
                    let Ok(n) = socket.read(&mut temp).await else {
                        return;
                    };
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&temp[..n]);
                    if buf.len() > MAX_REQUEST_BYTES {
                        let _ = send_json(&mut socket, 413, "", r#"{"ok":false,"error":"payload too large"}"#).await;
                        return;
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
                    let _ = send_json(&mut socket, 400, "", r#"{"ok":false,"error":"malformed request"}"#).await;
                    return;
                };

                let head_str = String::from_utf8_lossy(&buf[..pos]).to_string();
                let body_start = pos + 4;
                let body_end = (body_start + expected_body).min(buf.len());
                let body_bytes = &buf[body_start..body_end];

                let mut lines = head_str.lines();
                let request_line = lines.next().unwrap_or("");
                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("");
                let path = parts.next().unwrap_or("");

                let mut origin: Option<String> = None;
                for line in lines {
                    if let Some((k, v)) = line.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("origin") {
                            origin = Some(v.trim().to_string());
                        }
                    }
                }

                if let Some(ref orig) = origin {
                    if !is_allowed_origin(orig) {
                        let _ = send_json(&mut socket, 403, "", r#"{"ok":false,"error":"forbidden origin"}"#).await;
                        return;
                    }
                }

                let cors_origin = origin.as_deref().unwrap_or("");

                if method == "OPTIONS" {
                    let resp = format!(
                        "HTTP/1.1 204 No Content\r\n{}Access-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n",
                        cors_header_line(cors_origin)
                    );
                    let _ = socket.write_all(resp.as_bytes()).await;
                    let _ = socket.shutdown().await;
                    return;
                }

                if method == "GET" && path == "/health" {
                    let body = format!(
                        r#"{{"ok":true,"app":"LDM","version":"{}","port":{}}}"#,
                        env!("CARGO_PKG_VERSION"),
                        BRIDGE_PORT
                    );
                    let _ = send_json(&mut socket, 200, cors_origin, &body).await;
                    return;
                }

                if method == "POST" && path == "/enqueue" {
                    let parsed: Result<EnqueueRequest, _> = serde_json::from_slice(body_bytes);
                    match parsed {
                        Ok(req) => {
                            let url = req.url.trim().to_string();
                            if !url.starts_with("http://") && !url.starts_with("https://") {
                                let _ = send_json(&mut socket, 400, cors_origin, r#"{"ok":false,"error":"invalid url"}"#).await;
                                return;
                            }

                            focus_main_window(&app_ref);

                            if req.auto_start {
                                let headers = RequestHeaders {
                                    referer: req.referer,
                                    cookie: req.cookie,
                                    user_agent: req.user_agent,
                                };
                                match mgr_ref
                                    .add_download_with_headers(app_ref.clone(), url, None, req.file_name, None, headers)
                                    .await
                                {
                                    Ok(item) => {
                                        let _ = app_ref.emit("bridge-enqueued", &item.file_name);
                                        let body = serde_json::json!({
                                            "ok": true,
                                            "id": item.id,
                                            "file_name": item.file_name
                                        })
                                        .to_string();
                                        let _ = send_json(&mut socket, 200, cors_origin, &body).await;
                                    }
                                    Err(err) => {
                                        let body = serde_json::json!({ "ok": false, "error": err }).to_string();
                                        let _ = send_json(&mut socket, 400, cors_origin, &body).await;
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
                                let _ = app_ref.emit("bridge-prefill", payload);
                                let _ = send_json(&mut socket, 200, cors_origin, r#"{"ok":true,"mode":"prefill"}"#).await;
                            }
                        }
                        Err(_) => {
                            let _ = send_json(&mut socket, 400, cors_origin, r#"{"ok":false,"error":"invalid json"}"#).await;
                        }
                    }
                    return;
                }

                let _ = send_json(&mut socket, 404, cors_origin, r#"{"ok":false,"error":"not found"}"#).await;
            });
        }
    });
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

fn cors_header_line(origin: &str) -> String {
    if origin.is_empty() {
        String::new()
    } else {
        format!("Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\n")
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
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\n{}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        cors_header_line(cors_origin),
        body.len(),
        body
    );
    socket.write_all(resp.as_bytes()).await?;
    socket.shutdown().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_validation_blocks_web_csrf() {
        assert!(is_allowed_origin("chrome-extension://abcdefghijklmnop"));
        assert!(is_allowed_origin("moz-extension://1234-5678"));
        assert!(!is_allowed_origin("https://evil.example.com"));
        assert!(!is_allowed_origin("http://localhost:3000"));
        assert!(!is_allowed_origin("null"));
    }
}
