// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM Rust app shell (cards V10-R1-06, V10-R1-07): Tauri 2 window with custom title bar,
//! design tokens from `data/design/tokens.json`, reduced motion, navigation rail, command
//! palette, keyboard shortcuts sheet and contextual help.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use fpm_nav::{PAGES, SHORTCUTS, default_palette, help_topic};
use fpm_ui::DESIGN_TOKENS_JSON;
use serde_json::{Value, json};

/// Return the shipped design tokens JSON for the web front end.
#[tauri::command]
fn design_tokens() -> &'static str {
    DESIGN_TOKENS_JSON
}

/// Return navigation data for the web front end: rail items, palette entries for the default
/// feature gates (debloat and Audio Guard off), shortcut catalog and help topics.
#[tauri::command]
fn shell_data() -> String {
    let pages: Vec<Value> = PAGES
        .iter()
        .map(|page| {
            json!({
                "key": page.key,
                "title": page.title,
                "subtitle": page.subtitle,
                "pinned": page.pinned,
                "visible": page.default_visible
            })
        })
        .collect();
    let help: Vec<_> = PAGES.iter().map(|page| help_topic(page.key)).collect();
    json!({
        "pages": pages,
        "palette": default_palette(false, false),
        "shortcuts": SHORTCUTS,
        "help": help
    })
    .to_string()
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
            shell_data,
            minimize_window,
            toggle_maximize,
            close_window
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
