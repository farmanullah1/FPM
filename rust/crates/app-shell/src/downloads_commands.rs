// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri command wrappers for the Downloads page (card V10-R5-01).
#![allow(clippy::needless_pass_by_value)]

use serde_json::Value;

use crate::downloads_runtime::DownloadsState;

fn require_enabled() -> Result<(), String> {
    if crate::downloads_runtime::downloads_enabled() {
        Ok(())
    } else {
        Err("Downloads is turned off in Settings → Features.".to_owned())
    }
}

fn parse_request(raw: &str) -> Result<Value, String> {
    serde_json::from_str(raw).map_err(|error| format!("Invalid Downloads request: {error}"))
}

#[tauri::command]
pub fn downloads_state(state: tauri::State<'_, DownloadsState>) -> Result<String, String> {
    state.snapshot()
}

#[tauri::command]
pub fn downloads_refresh(state: tauri::State<'_, DownloadsState>) -> Result<String, String> {
    require_enabled()?;
    state.refresh()
}

#[tauri::command]
pub fn downloads_add(
    state: tauri::State<'_, DownloadsState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    let value = parse_request(&request)?;
    let url = value.get("url").and_then(Value::as_str).unwrap_or_default();
    let folder = value
        .get("folder")
        .and_then(Value::as_str)
        .unwrap_or_default();
    state.add(url, folder)
}

#[tauri::command]
pub fn downloads_pause(
    state: tauri::State<'_, DownloadsState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    let value = parse_request(&request)?;
    let id = value.get("id").and_then(Value::as_str).unwrap_or_default();
    state.queue_action("pause", id)
}

#[tauri::command]
pub fn downloads_resume(
    state: tauri::State<'_, DownloadsState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    let value = parse_request(&request)?;
    let id = value.get("id").and_then(Value::as_str).unwrap_or_default();
    state.queue_action("resume", id)
}

#[tauri::command]
pub fn downloads_cancel(
    state: tauri::State<'_, DownloadsState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    let value = parse_request(&request)?;
    let id = value.get("id").and_then(Value::as_str).unwrap_or_default();
    state.queue_action("cancel", id)
}

#[tauri::command]
pub fn downloads_integration_refresh(
    state: tauri::State<'_, DownloadsState>,
) -> Result<String, String> {
    require_enabled()?;
    state.refresh_integration()
}

#[tauri::command]
pub fn downloads_integration_install(
    state: tauri::State<'_, DownloadsState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    let value = parse_request(&request)?;
    let extension_id = value
        .get("extensionId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    state.install_integration(extension_id)
}

#[tauri::command]
pub fn downloads_integration_remove(
    state: tauri::State<'_, DownloadsState>,
) -> Result<String, String> {
    require_enabled()?;
    state.remove_integration()
}
