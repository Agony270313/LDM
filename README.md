# LDM (LymeXx Download Manager)

A lightweight, open-source parallel HTTP download manager for Windows built with **Rust** (`tokio`, `reqwest`, `rustls`) and **Tauri v2**, with a Manifest V3 browser extension for Chrome, Edge, Brave, and Thorium.

## Features

- **Parallel HTTP Range engine:** Splits downloads into 1-32 concurrent chunks with 256 KB buffered lock-free offset writes (`FileExt::seek_write`).
- **Browser integration (IDM-style):** Manifest V3 extension intercepts browser downloads, forwards session `Cookie` and `Referer` headers over a local loopback bridge (`127.0.0.1:45821`), and adds a **Download with LDM** right-click menu. If LDM is closed, browser downloads continue normally.
- **Pause, resume, and link refresh:** Saves chunk progress locally (`.ldmpart`). If a download link expires (`403`/`410`), paste a fresh URL and continue from the last byte.
- **Speed limit & live telemetry:** Real-time throughput sparkline, per-chunk progress bars, and quick speed caps (`Off`, `10 MB/s`, `30 MB/s`, `50 MB/s`, or custom `KB/s`).
- **English & Turkish UI:** Instant language switching from the title bar or Settings.
- **GitHub Auto-Updater:** Checks `Agony270313/LDM` GitHub Releases, verifies SHA-256 checksums, and updates installed or portable builds automatically.
- **Zero telemetry:** No accounts, no tracking, no hardcoded private servers or API keys.

## Download & Install

Grab the latest release from [Releases](https://github.com/Agony270313/LDM/releases/latest):

- **Windows Installer (recommended):** `LDM_0.2.0_x64-setup.exe` (Start Menu shortcut & uninstaller)
- **Portable:** `LDM-Windows-x64.exe` (single standalone executable)
- **Browser Extension:** `LDM-Browser-Extension.zip` (Chrome, Thorium, Edge, Brave)

### Installing the Browser Extension

1. Download and extract `LDM-Browser-Extension.zip` (or point directly to the `extension/` folder if building from source).
2. Open `chrome://extensions` (or `edge://extensions`).
3. Enable **Developer mode** in the top-right corner.
4. Click **Load unpacked** and select the extracted extension folder.
5. Make sure LDM is running; the extension popup will show `Connected · LDM v0.2.0`.

## Shortcuts

- `Ctrl + V` - Paste a URL from the clipboard directly into a new download
- `Ctrl + N` - Open New Download dialog
- `Ctrl + ,` - Open Settings
- `Ctrl + 1..4` - Switch filters (`All`, `Active`, `Paused`, `Done`)

## Build from Source

Prerequisites: Rust toolchain (stable), Node.js (for NSIS installer bundling), and Windows 10/11 with WebView2.

```powershell
cd src-tauri
cargo test
cd ..
npx @tauri-apps/cli@2 build --bundles nsis
```

## License

MIT
