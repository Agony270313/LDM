use std::process::Command;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

pub fn setup_tray(app: &AppHandle) -> Result<(), String> {
    let show_item = MenuItem::with_id(app, "tray_show", "Show LDM", true, None::<&str>)
        .map_err(|e| format!("Tray menu error: {e}"))?;
    let new_item = MenuItem::with_id(app, "tray_new", "New Download", true, None::<&str>)
        .map_err(|e| format!("Tray menu error: {e}"))?;
    let quit_item = MenuItem::with_id(app, "tray_quit", "Quit", true, None::<&str>)
        .map_err(|e| format!("Tray menu error: {e}"))?;

    let menu = Menu::with_items(app, &[&show_item, &new_item, &quit_item])
        .map_err(|e| format!("Tray menu build error: {e}"))?;

    let mut builder = TrayIconBuilder::with_id("ldm-tray")
        .menu(&menu)
        .tooltip("LDM - LymeXx Download Manager")
        .show_menu_on_left_click(false)
        .on_menu_event(|app_handle, event| match event.id().as_ref() {
            "tray_show" => show_main_window(app_handle),
            "tray_new" => {
                show_main_window(app_handle);
                let _ = app_handle.emit("tray-open-add", ());
            }
            "tray_quit" => {
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder
        .build(app)
        .map_err(|e| format!("Tray build error: {e}"))?;
    Ok(())
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

#[cfg(windows)]
pub fn set_launch_on_startup(enabled: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

    if enabled {
        let exe = std::env::current_exe().map_err(|e| format!("Failed to locate executable: {e}"))?;
        let val = format!("\"{}\" --minimized", exe.to_string_lossy());
        let status = Command::new("reg")
            .args(["add", RUN_KEY, "/v", "LDM", "/t", "REG_SZ", "/d", &val, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("Failed to update startup registry: {e}"))?;
        if !status.success() {
            return Err("Registry update failed".to_string());
        }
    } else {
        let _ = Command::new("reg")
            .args(["delete", RUN_KEY, "/v", "LDM", "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set_launch_on_startup(_enabled: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn execute_power_action(action: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    match action {
        "sleep" => {
            Command::new("rundll32.exe")
                .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| format!("Sleep command failed: {e}"))?;
            Ok(())
        }
        "shutdown" => {
            Command::new("shutdown")
                .args(["/s", "/t", "0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| format!("Shutdown command failed: {e}"))?;
            Ok(())
        }
        _ => Ok(()),
    }
}

#[cfg(not(windows))]
pub fn execute_power_action(_action: &str) -> Result<(), String> {
    Ok(())
}
