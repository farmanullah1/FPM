// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM Rust app shell (card V10-R1-06): Tauri 2 window with custom title bar,
//! design tokens from `data/design/tokens.json`, and reduced-motion support.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use fpm_ui::DESIGN_TOKENS_JSON;

/// Return the shipped design tokens JSON for the web front end.
#[tauri::command]
fn design_tokens() -> &'static str {
    DESIGN_TOKENS_JSON
}

/// Minimize the main window.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn minimize_window(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|err| err.to_string())
}

/// Toggle maximize/restore on the main window.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toggle_maximize(window: tauri::Window) -> Result<(), String> {
    let maximized = window.is_maximized().map_err(|err| err.to_string())?;
    if maximized {
        window.unmaximize().map_err(|err| err.to_string())
    } else {
        window.maximize().map_err(|err| err.to_string())
    }
}

/// Close the main window.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn close_window(window: tauri::Window) -> Result<(), String> {
    window.close().map_err(|err| err.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            design_tokens,
            minimize_window,
            toggle_maximize,
            close_window
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
