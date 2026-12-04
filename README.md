# LDM (LymeXx Download Manager)

A lightweight, open-source parallel HTTP download manager for Windows built with **Rust** (`tokio`, `reqwest`, `rustls`) and **Tauri v2**, with a Manifest V3 browser extension for Chrome, Edge, Brave, and Thorium.

## Features

- **Dynamic parallel HTTP Range engine:** Splits downloads into 1-32 concurrent chunks with 256 KB buffered lock-free offset writes (`FileExt::seek_write`). Finished workers dynamically steal and split remaining work from slower chunks (IDM-style work stealing).
- **Browser integration:** Manifest V3 extension intercepts browser downloads, forwards session `Cookie` and `Referer` headers over a CSRF-protected loopback bridge (`127.0.0.1:45821`), and adds a **Download with LDM** right-click menu. If LDM is closed, browser downloads resume normally.
- **System tray & Windows startup:** Minimizes cleanly to the system tray on close so browser capture stays active, with optional silent Windows startup (`--minimized`).
- **Queue & batch links:** Configurable concurrent download limit (`1-10`) with automatic queueing and multi-line batch URL paste.
- **Auto-categorization & post-actions:** Optional automatic sorting into `Archives`, `Videos`, `Music`, `Programs`, `Documents`, and `Images`, plus completion chime, Sleep, or Shutdown (with a 30s cancelable countdown).
- **Native folder picker & pause/resume:** Native Windows folder browser (`Browse`), `.ldmpart` resume across restarts, and expired link replacement without restarting.
- **English & Turkish UI:** Instant language switching from the title bar or Settings.
- **GitHub Auto-Updater:** Checks `Agony270313/LDM` GitHub Releases, verifies SHA-256 checksums, and updates both installed (NSIS) and portable builds automatically.

## Download & Install

Grab the latest release from [Releases](https://github.com/Agony270313/LDM/releases/latest):

- **Windows Installer (recommended):** `LDM_0.3.0_x64-setup.exe` (Start Menu shortcut & uninstaller)
- **Portable:** `LDM-Windows-x64.exe` (single standalone executable)
- **Browser Extension:** `LDM-Browser-Extension.zip` (Chrome, Thorium, Edge, Brave)

### Installing the Browser Extension

1. Download and extract `LDM-Browser-Extension.zip` (or select the `extension/` folder from source).
2. Open `chrome://extensions` (or `edge://extensions`).
3. Enable **Developer mode** in the top-right corner.
4. Click **Load unpacked** and select the extracted folder.

## Shortcuts

- `Ctrl + V` - Paste one or multiple URLs directly into a new download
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
