// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri command entry points for the Protection page (card V10-R3-06).

/// Return the Protection page payload.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_state(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection::protection_state(&state)
}

/// Refresh Defender, Windows Update, hosts and browser state.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_refresh(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection::protection_refresh(&state)
}

/// Start or cancel a Defender quick scan (`request` JSON `{action}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_quick_scan(
    state: tauri::State<'_, crate::protection::ProtectionState>,
    request: String,
) -> Result<String, String> {
    crate::protection::protection_quick_scan(&state, &request)
}

/// Scan visible popup windows.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_popup_scan(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection_popup::protection_popup_scan(&state)
}

/// Allow or revoke an app in the popup allow list (`request` JSON `{process, allowed}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_popup_allow(
    state: tauri::State<'_, crate::protection::ProtectionState>,
    request: String,
) -> Result<String, String> {
    crate::protection_popup::protection_popup_allow(&state, &request)
}

/// Revoke an app from the popup allow list (`request` JSON `{process}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_popup_revoke(
    state: tauri::State<'_, crate::protection::ProtectionState>,
    request: String,
) -> Result<String, String> {
    crate::protection_popup::protection_popup_revoke(&state, &request)
}

/// Clear the local popup sighting history.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_popup_clear_history(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection_popup::protection_popup_clear_history(&state)
}

/// Validate and apply a hosts block (`request` JSON `{input}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_hosts_apply(
    state: tauri::State<'_, crate::protection::ProtectionState>,
    request: String,
) -> Result<String, String> {
    crate::protection_more::protection_hosts_apply(&state, &request)
}

/// Remove the hosts block.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_hosts_remove(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection_more::protection_hosts_remove(&state)
}

/// Report network diagnostics Unavailable (L26).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_network_diagnostics(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection_more::protection_network_diagnostics(&state)
}

/// Flush the DNS resolver cache.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_flush_dns(
    state: tauri::State<'_, crate::protection::ProtectionState>,
) -> Result<String, String> {
    crate::protection_more::protection_flush_dns(&state)
}

/// Validate and save the speed-test endpoint, then report Unavailable (L26).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_speed_test(
    state: tauri::State<'_, crate::protection::ProtectionState>,
    request: String,
) -> Result<String, String> {
    crate::protection_more::protection_speed_test(&state, &request)
}

/// Run one Protection action (`request` JSON `{action}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn protection_action(
    state: tauri::State<'_, crate::protection::ProtectionState>,
    request: String,
) -> Result<String, String> {
    crate::protection_more::protection_action(&state, &request)
}
