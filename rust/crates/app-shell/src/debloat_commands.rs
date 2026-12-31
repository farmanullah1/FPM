// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri command wrappers for the Debloat page (card V10-R4-06).
#![allow(clippy::needless_pass_by_value)]

use crate::debloat;
use crate::debloat_advanced;
use crate::debloat_state::DebloatState;

#[tauri::command]
pub fn debloat_state(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat::debloat_state(&state)
}

#[tauri::command]
pub fn debloat_refresh(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat::debloat_refresh(&state)
}

#[tauri::command]
pub fn debloat_set_filter(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat::debloat_set_filter(&state, &request)
}

#[tauri::command]
pub fn debloat_set_preset(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat::debloat_set_preset(&state, &request)
}

#[tauri::command]
pub fn debloat_toggle_tweak(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat::debloat_toggle_tweak(&state, &request)
}

#[tauri::command]
pub fn debloat_select_all(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat::debloat_select_all(&state)
}

#[tauri::command]
pub fn debloat_clear_selection(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat::debloat_clear_selection(&state)
}

#[tauri::command]
pub fn debloat_review(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat::debloat_review(&state)
}

#[tauri::command]
pub fn debloat_close_review(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat::debloat_close_review(&state)
}

#[tauri::command]
pub fn debloat_set_restore_point(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat::debloat_set_restore_point(&state, &request)
}

#[tauri::command]
pub fn debloat_detect(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    crate::debloat_runs::debloat_detect(&state)
}

#[tauri::command]
pub fn debloat_apply(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    crate::debloat_runs::debloat_apply(&state, &request)
}

#[tauri::command]
pub fn debloat_undo(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    crate::debloat_runs::debloat_undo(&state)
}

#[tauri::command]
pub fn debloat_set_target(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat_advanced::debloat_set_target(&state, &request)
}

#[tauri::command]
pub fn debloat_refresh_targets(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat_advanced::debloat_refresh_targets(&state)
}

#[tauri::command]
pub fn debloat_toggle_app(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat_advanced::debloat_toggle_app(&state, &request)
}

#[tauri::command]
pub fn debloat_export_preset(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat_advanced::debloat_export_preset(&state, &request)
}

#[tauri::command]
pub fn debloat_import_preset(
    state: tauri::State<'_, DebloatState>,
    request: String,
) -> Result<String, String> {
    debloat_advanced::debloat_import_preset(&state, &request)
}

#[tauri::command]
pub fn debloat_check_drift(state: tauri::State<'_, DebloatState>) -> Result<String, String> {
    debloat_advanced::debloat_check_drift(&state)
}
