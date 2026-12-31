// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri command wrappers for the Android tab (card V10-R4-08).
#![allow(clippy::needless_pass_by_value)]

use crate::android_actions;
use crate::android_batch;
use crate::android_state::AndroidState;

fn require_enabled() -> Result<(), String> {
    if crate::android_state::android_enabled() {
        Ok(())
    } else {
        Err("Android extras is turned off in Settings → Features.".to_owned())
    }
}

#[tauri::command]
pub fn android_state(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    android_actions::android_state(&state)
}

#[tauri::command]
pub fn android_refresh(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_refresh(&state)
}

#[tauri::command]
pub fn android_use_path(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_use_path(&state, &request)
}

#[tauri::command]
pub fn android_select_device(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_select_device(&state, &request)
}

#[tauri::command]
pub fn android_select_user(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_select_user(&state, &request)
}

#[tauri::command]
pub fn android_set_options(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_set_options(&state, &request)
}

#[tauri::command]
pub fn android_toggle_package(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_toggle_package(&state, &request)
}

#[tauri::command]
pub fn android_refresh_packages(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_refresh_packages(&state)
}

#[tauri::command]
pub fn android_selection_action(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_selection_action(&state, &request)
}

#[tauri::command]
pub fn android_review(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_review(&state)
}

#[tauri::command]
pub fn android_close_review(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    require_enabled()?;
    android_actions::android_close_review(&state)
}

#[tauri::command]
pub fn android_apply(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_apply(&state, &request)
}

#[tauri::command]
pub fn android_undo(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_undo(&state, &request)
}

#[tauri::command]
pub fn android_create_snapshot(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_create_snapshot(&state)
}

#[tauri::command]
pub fn android_restore_snapshot(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_restore_snapshot(&state, &request)
}

#[tauri::command]
pub fn android_export_selection(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_export_selection(&state, &request)
}

#[tauri::command]
pub fn android_import_selection(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_import_selection(&state, &request)
}

#[tauri::command]
pub fn android_import_list(
    state: tauri::State<'_, AndroidState>,
    request: String,
) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_import_list(&state, &request)
}

#[tauri::command]
pub fn android_open_log(state: tauri::State<'_, AndroidState>) -> Result<String, String> {
    require_enabled()?;
    android_batch::android_open_log(&state)
}
