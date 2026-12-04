use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

use futures_util::StreamExt;
use reqwest::header::ACCEPT;
use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tauri::AppHandle;
use url::Url;

use crate::models::UpdateInfo;

pub const GITHUB_REPO: &str = "Agony270313/LDM";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

fn is_installed_mode() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("uninstall.exe").exists()))
        .unwrap_or(false)
}

fn pick_best_asset<'a>(assets: &'a [GithubAsset], prefer_setup: bool) -> Option<&'a GithubAsset> {
    let is_setup = |a: &GithubAsset| {
        let lower = a.name.to_ascii_lowercase();
        lower.ends_with(".exe") && lower.contains("setup")
    };
    let is_portable = |a: &GithubAsset| {
        let lower = a.name.to_ascii_lowercase();
        lower.ends_with(".exe") && !lower.contains("setup")
    };

    if prefer_setup {
        assets.iter().find(|a| is_setup(a)).or_else(|| assets.iter().find(|a| is_portable(a)))
    } else {
        assets.iter().find(|a| is_portable(a)).or_else(|| assets.iter().find(|a| is_setup(a)))
    }
}

pub async fn check_for_updates(client: &Client) -> Result<UpdateInfo, String> {
    let api_url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let resp = client
        .get(&api_url)
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Update check failed: {e}"))?;

    if resp.status().as_u16() == 404 {
        return Ok(UpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            has_update: false,
            release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
            download_url: None,
            sha256_url: None,
            asset_name: None,
            asset_size: None,
            notes: String::new(),
        });
    }

    if !resp.status().is_success() {
        return Err(format!("GitHub API error: HTTP {}", resp.status().as_u16()));
    }

    let body_text = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read release response: {e}"))?;
    let release: GithubRelease = serde_json::from_str(&body_text)
        .map_err(|e| format!("Invalid release response: {e}"))?;

    let latest_clean = release.tag_name.trim().trim_start_matches('v').to_string();
    let has_update = is_newer_version(&latest_clean, CURRENT_VERSION);

    let exe_asset = pick_best_asset(&release.assets, is_installed_mode());

    let sha_asset = exe_asset.and_then(|exe| {
        let target = format!("{}.sha256", exe.name.to_ascii_lowercase());
        release
            .assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase() == target)
    });

    Ok(UpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: latest_clean,
        has_update,
        release_url: release.html_url,
        download_url: exe_asset.map(|a| a.browser_download_url.clone()),
        sha256_url: sha_asset.map(|a| a.browser_download_url.clone()),
        asset_name: exe_asset.map(|a| a.name.clone()),
        asset_size: exe_asset.map(|a| a.size),
        notes: release.body,
    })
}

pub async fn install_update(
    app: AppHandle,
    client: &Client,
    download_url: String,
    sha256_url: Option<String>,
) -> Result<(), String> {
    if !is_trusted_release_url(&download_url) {
        return Err("Untrusted update download URL".to_string());
    }
    if let Some(ref s_url) = sha256_url {
        if !is_trusted_release_url(s_url) {
            return Err("Untrusted checksum URL".to_string());
        }
    }

    let expected_hash = if let Some(s_url) = sha256_url {
        let resp = client
            .get(&s_url)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch checksum: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Checksum HTTP {}", resp.status().as_u16()));
        }
        let text = resp
            .text()
            .await
            .map_err(|e| format!("Failed to read checksum: {e}"))?;
        text.split_whitespace()
            .next()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit()))
    } else {
        None
    };

    let resp = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| format!("Update download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Update HTTP {}", resp.status().as_u16()));
    }

    let is_installer = download_url.to_ascii_lowercase().contains("setup");
    let temp_dir = std::env::temp_dir();
    let new_exe_path = temp_dir.join(format!(
        "ldm-update-{}{}.exe",
        if is_installer { "setup-" } else { "" },
        uuid::Uuid::new_v4()
    ));
    let mut file = fs::File::create(&new_exe_path)
        .map_err(|e| format!("Failed to create temp file: {e}"))?;

    let mut hasher = Sha256::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("Update stream error: {e}"))?;
        hasher.update(&bytes);
        file.write_all(&bytes)
            .map_err(|e| format!("Failed to write update file: {e}"))?;
    }
    let _ = file.sync_all();
    drop(file);

    if let Some(expected) = expected_hash {
        let actual = hex_encode(&hasher.finalize());
        if actual != expected {
            let _ = fs::remove_file(&new_exe_path);
            return Err("SHA-256 checksum mismatch".to_string());
        }
    }

    apply_windows_update(&new_exe_path, is_installer)?;
    app.exit(0);
    Ok(())
}

#[cfg(windows)]
fn apply_windows_update(new_exe: &PathBuf, is_installer: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to resolve current executable: {e}"))?;
    let pid = std::process::id();
    let script_path = std::env::temp_dir().join(format!("ldm-apply-{pid}.cmd"));

    let cur_str = current_exe.to_string_lossy().replace('"', "");
    let new_str = new_exe.to_string_lossy().replace('"', "");
    let script = if is_installer {
        format!(
            "@echo off\r\n:wait\r\ntasklist /FI \"PID eq {pid}\" 2>NUL | find /I \"{pid}\" >NUL\r\nif not errorlevel 1 (\r\n  timeout /t 1 /nobreak >NUL\r\n  goto wait\r\n)\r\n\"{new_str}\" /S\r\ndel \"{new_str}\" >NUL 2>&1\r\nstart \"\" \"{cur_str}\"\r\ndel \"%~f0\" >NUL 2>&1\r\n"
        )
    } else {
        format!(
            "@echo off\r\n:wait\r\ntasklist /FI \"PID eq {pid}\" 2>NUL | find /I \"{pid}\" >NUL\r\nif not errorlevel 1 (\r\n  timeout /t 1 /nobreak >NUL\r\n  goto wait\r\n)\r\nmove /Y \"{new_str}\" \"{cur_str}\" >NUL\r\nstart \"\" \"{cur_str}\"\r\ndel \"%~f0\" >NUL 2>&1\r\n"
        )
    };

    fs::write(&script_path, script)
        .map_err(|e| format!("Failed to create updater script: {e}"))?;

    Command::new("cmd")
        .args(["/C", &script_path.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to launch updater script: {e}"))?;

    Ok(())
}

#[cfg(not(windows))]
fn apply_windows_update(_new_exe: &PathBuf, _is_installer: bool) -> Result<(), String> {
    Err("Self-update is only supported on Windows".to_string())
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u64, u64, u64) {
        let clean = s.trim().trim_start_matches('v');
        let core = clean.split('-').next().unwrap_or(clean);
        let mut parts = core.split('.');
        let major = parts.next().and_then(|p| p.parse::<u64>().ok()).unwrap_or(0);
        let minor = parts.next().and_then(|p| p.parse::<u64>().ok()).unwrap_or(0);
        let patch = parts.next().and_then(|p| p.parse::<u64>().ok()).unwrap_or(0);
        (major, minor, patch)
    };
    parse(latest) > parse(current)
}

pub fn is_trusted_release_url(raw: &str) -> bool {
    let Ok(parsed) = Url::parse(raw) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let lower = host.to_ascii_lowercase();
    lower == "github.com"
        || lower == "objects.githubusercontent.com"
        || lower == "release-assets.githubusercontent.com"
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("0.2.0", "0.1.0"));
        assert!(is_newer_version("v1.0.0", "0.9.9"));
        assert!(is_newer_version("0.1.1", "0.1.0"));
        assert!(!is_newer_version("0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
    }

    #[test]
    fn validates_trusted_github_urls_only() {
        assert!(is_trusted_release_url("https://github.com/Agony270313/LDM/releases/download/v0.2.0/LDM_0.2.0_x64-setup.exe"));
        assert!(is_trusted_release_url("https://objects.githubusercontent.com/some/file.exe"));
        assert!(!is_trusted_release_url("http://github.com/Agony270313/LDM/releases/download/v0.2.0/a.exe"));
        assert!(!is_trusted_release_url("https://evil.example.com/a.exe"));
    }

    #[test]
    fn picks_matching_asset_for_installed_or_portable() {
        let assets = vec![
            GithubAsset {
                name: "LDM-Windows-x64.exe".to_string(),
                size: 100,
                browser_download_url: "https://github.com/a".to_string(),
            },
            GithubAsset {
                name: "LDM_0.2.0_x64-setup.exe".to_string(),
                size: 200,
                browser_download_url: "https://github.com/b".to_string(),
            },
        ];
        assert_eq!(pick_best_asset(&assets, true).unwrap().name, "LDM_0.2.0_x64-setup.exe");
        assert_eq!(pick_best_asset(&assets, false).unwrap().name, "LDM-Windows-x64.exe");
    }
}
