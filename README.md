# LDM (LymeXx Download Manager)

A lightweight, open-source parallel HTTP download manager for Windows built with **Rust** (`tokio`, `reqwest`, `rustls`) and **Tauri v2**.

## Features

- **Parallel HTTP Range engine:** Splits downloads into 1-32 concurrent chunks with 256 KB buffered lock-free offset writes (`FileExt::seek_write`).
- **Pause, resume, and link refresh:** Saves chunk progress locally (`.ldmpart`). If a download link expires (`403`/`410`), paste a fresh URL and continue from the last byte.
- **Speed limit & live telemetry:** Real-time throughput sparkline, per-chunk progress bars, and quick speed caps (`Off`, `10 MB/s`, `30 MB/s`, `50 MB/s`, or custom `KB/s`).
- **English & Turkish UI:** Instant language switching from the title bar or Settings.
- **GitHub Auto-Updater:** Checks `Agony270313/LDM` GitHub Releases, verifies SHA-256 checksums, and updates the Windows binary in place.
- **Zero telemetry:** No accounts, no tracking, no hardcoded private servers or API keys.

## Download

Grab the latest standalone `LDM-Windows-x64.exe` from [Releases](https://github.com/Agony270313/LDM/releases/latest). Requires Windows 10/11 (WebView2 is built in).

## Shortcuts

- `Ctrl + V` - Paste a URL from the clipboard directly into a new download
- `Ctrl + N` - Open New Download dialog
- `Ctrl + ,` - Open Settings
- `Ctrl + 1..4` - Switch filters (`All`, `Active`, `Paused`, `Done`)

## Build from Source

Prerequisites: Rust toolchain (stable) and Windows 10/11 with WebView2.

```powershell
cd src-tauri
cargo test
cargo build --release
```

The standalone binary is generated at `src-tauri/target/release/ldm.exe`.

## License

MIT
