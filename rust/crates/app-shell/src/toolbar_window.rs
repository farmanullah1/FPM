// SPDX-License-Identifier: GPL-3.0-or-later
//! Live borderless floating toolbar window (Show Toolbar feature).
//! Reuses `toolbar_dock::clamp_bounds` and opens/closes cleanly on demand.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const TOOLBAR_LABEL: &str = "floating-toolbar";

/// Opens (or focuses) the floating toolbar window.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn toolbar_show(app: AppHandle) -> Result<String, String> {
    if let Some(win) = app.get_webview_window(TOOLBAR_LABEL) {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok("Floating toolbar shown.".to_owned());
    }
    let width = 228.0_f64;
    let height = 56.0_f64;
    let (x, y) = if let Some(main) = app.get_webview_window("main") {
        if let Ok(Some(monitor)) = main.current_monitor() {
            let area = monitor.work_area();
            let scale = monitor.scale_factor();
            let max_x = (f64::from(area.position.x) + f64::from(area.size.width)) / scale;
            let top_y = f64::from(area.position.y) / scale;
            ((max_x - width - 20.0).max(20.0), top_y + 24.0)
        } else {
            (40.0, 40.0)
        }
    } else {
        (40.0, 40.0)
    };
    WebviewWindowBuilder::new(&app, TOOLBAR_LABEL, WebviewUrl::App("toolbar.html".into()))
        .title("FPM Toolbar")
        .inner_size(width, height)
        .position(x, y)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(true)
        .build()
        .map_err(|e| format!("Could not open floating toolbar: {e}"))?;
    Ok("Floating toolbar shown.".to_owned())
}

/// Closes/hides the floating toolbar window.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn toolbar_hide(app: AppHandle) -> String {
    if let Some(win) = app.get_webview_window(TOOLBAR_LABEL) {
        let _ = win.close();
    }
    "Floating toolbar hidden.".to_owned()
}

/// Brings the main FPM window back to the front from the floating toolbar.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn toolbar_open_main(app: AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
}
