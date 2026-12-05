# LDM (LymeXx Download Manager)

A lightweight, open-source parallel HTTP download manager for Windows built with **Rust** (`tokio`, `reqwest`, `rustls`) and **Tauri v2**, with a Manifest V3 browser extension for Chrome, Edge, Brave, and Thorium.

## Features

- **Dynamic parallel HTTP Range engine:** Splits downloads into 1-32 concurrent chunks with 256 KB buffered lock-free offset writes (`FileExt::seek_write`). Finished workers dynamically steal and split remaining work from slower chunks (IDM-style work stealing).
- **Browser integration:** Manifest V3 extension intercepts browser downloads, forwards session `Cookie` and `Referer` headers over a paired loopback bridge (`127.0.0.1:45821`), and adds a **Download with LDM** right-click menu. If LDM is closed, browser downloads resume normally.
- **Paired, verified bridge:** The extension must be approved once in the LDM window. Only a paired extension can queue downloads, and before sending any cookies the extension checks that it is talking to the real LDM (an HMAC challenge), so another program listening on the port cannot collect them. **Settings → Disconnect Browsers** revokes every pairing.
- **System tray & Windows startup:** Minimizes cleanly to the system tray on close so browser capture stays active, with optional silent Windows startup (`--minimized`).
- **Queue & batch links:** Configurable concurrent download limit (`1-10`) with automatic queueing and multi-line batch URL paste.
- **Auto-categorization & post-actions:** Optional automatic sorting into `Archives`, `Videos`, `Music`, `Programs`, `Documents`, and `Images`, plus completion chime, Sleep, or Shutdown (with a 30s cancelable countdown).
- **Native folder picker & safe pause/resume:** Native Windows folder browser (`Browse`), `.ldmpart` resume across restarts, and expired link replacement without restarting. Resumes send `If-Range` with the file's `ETag`/`Last-Modified` and check every range response, so if the file changed on the server LDM starts over instead of producing a corrupt file.
- **Crash-safe state:** Download list and settings are written atomically (temp file + rename), and progress of running downloads is saved every 10 seconds after flushing the data to disk.
- **Global speed limit:** The limit in Settings is the total for all downloads together.
- **English & Turkish UI:** Instant language switching from the title bar or Settings.
- **GitHub Auto-Updater:** Checks `Agony270313/LDM` GitHub Releases, verifies SHA-256 checksums, and updates both installed (NSIS) and portable builds automatically.

## Download & Install

Grab the latest release from [Releases](https://github.com/Agony270313/LDM/releases/latest):

- **Windows Installer (recommended):** `LDM_0.4.0_x64-setup.exe` (Start Menu shortcut & uninstaller)
- **Portable:** `LDM-Windows-x64.exe` (single standalone executable)
- **Browser Extension:** `LDM-Browser-Extension.zip` (Chrome, Thorium, Edge, Brave)

### Installing the Browser Extension

1. Download and extract `LDM-Browser-Extension.zip` (or select the `extension/` folder from source).
2. Open `chrome://extensions` (or `edge://extensions`).
3. Enable **Developer mode** in the top-right corner.
4. Click **Load unpacked** and select the extracted folder.
5. Open the LDM extension popup, click **Connect**, then click **Allow** in the LDM window.

> Upgrading from 0.3.x: the app and the extension must both be 0.4.0 or later. Reload the new extension and connect it once; until then browser downloads stay in the browser.

Firefox is not supported yet: the extension uses a Chrome-style Manifest V3 service worker.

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
