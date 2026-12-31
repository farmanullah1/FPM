// SPDX-License-Identifier: GPL-3.0-or-later
//! Android tab actions: device refresh, identity/users, filters and selection
//! (card V10-R4-08). Package batch, snapshot and selection-file actions live in
//! `android_batch`.
#![allow(clippy::assigning_clones, clippy::map_unwrap_or)]

use fpm_adb::model::{AdbOnboarding, AdbStatusKind};
use fpm_adb::package::AndroidPackage;
use fpm_adb::view;
use serde_json::Value;

use crate::android_payload::build_payload;
use crate::android_runtime;
use crate::android_state::{
    AndroidSession, AndroidState, backup_service, can_refresh, ensure_package_list_loaded,
    ensure_session, load_selected_device, refresh_scan, refresh_session, snapshot_state,
};

pub(crate) fn parse_request(request: &str) -> Result<Value, String> {
    serde_json::from_str(request).map_err(|error| format!("Invalid Android request: {error}"))
}

/// Builds a payload from the current session and snapshot folder.
pub(crate) fn payload_for(session: &AndroidSession) -> String {
    let backup = backup_service();
    let (snapshots, selected) = snapshot_state(&backup, session.selected_snapshot.as_deref());
    build_payload(session, &snapshots, selected.as_deref())
}

/// Returns the Android tab state. Package list loading mirrors
/// `PackageListViewModel.LoadAsync` invoked when the tab becomes visible.
///
/// # Errors
/// Returns a message when the state lock or settings cannot be read.
pub fn android_state(state: &AndroidState) -> Result<String, String> {
    if !crate::android_state::android_enabled() {
        return Ok(crate::android_payload::disabled_payload());
    }
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    ensure_package_list_loaded(session);
    Ok(payload_for(session))
}

/// Refreshes ADB, devices and the selected device.
///
/// # Errors
/// Returns a message when the state lock fails.
pub fn android_refresh(state: &AndroidState) -> Result<String, String> {
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    ensure_package_list_loaded(session);
    session.adb_path_override = android_runtime::configured_path();
    view::ADB_STATUS_CHECKING.clone_into(&mut session.adb_status_text);
    refresh_session(session);
    Ok(payload_for(session))
}

/// Saves a configured `adb.exe` path and locates ADB.
///
/// # Errors
/// Returns a message when the request, settings or lock fails.
pub fn android_use_path(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .map_or_default(str::trim)
        .to_owned();
    android_runtime::save_adb_path(&path)?;
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    session.adb_path_override = path;
    let mut service = android_runtime::new_service(Some(session.adb_path_override.clone()));
    let locate = service.locate();
    if locate.kind == AdbStatusKind::Ready {
        refresh_session(session);
    } else {
        session.adb_status_text = view::adb_kind_status_text(locate.kind);
        session.adb_path_text = view::adb_path_text(locate.executable_path.as_deref());
        AdbOnboarding::text(locate.kind).clone_into(&mut session.onboarding);
    }
    Ok(payload_for(session))
}

/// Selects a device by serial and loads its identity and users.
///
/// # Errors
/// Returns a message when the request or lock fails.
pub fn android_select_device(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let serial = value
        .get("serial")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    if session.devices.iter().any(|device| device.serial == serial)
        && session.selected_serial.as_deref() != Some(serial)
    {
        session.selected_serial = Some(serial.to_owned());
        load_selected_device(session);
    }
    Ok(payload_for(session))
}

/// Selects an Android user and refreshes packages when allowed.
///
/// # Errors
/// Returns a message when the request or lock fails.
pub fn android_select_user(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let Some(id) = value.get("id").and_then(Value::as_i64) else {
        return Err("No Android user id was given.".to_owned());
    };
    let id = i32::try_from(id).map_err(|_| "Android user id is out of range.".to_owned())?;
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    if session.users.iter().any(|user| user.id == id) && session.selected_user_id != Some(id) {
        session.selected_user_id = Some(id);
        session.scan = None;
        session.selected_packages.clear();
        session.review_open = false;
        if can_refresh(session) {
            refresh_scan(session);
        } else {
            view::DEVICE_SELECTED_REFRESH.clone_into(&mut session.status_text);
        }
    }
    Ok(payload_for(session))
}

/// Scans the selected device and user; mirrors `AndroidPackageViewModel.RefreshCommand`.
///
/// # Errors
/// Returns a message when the state lock fails.
pub fn android_refresh_packages(state: &AndroidState) -> Result<String, String> {
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    refresh_scan(session);
    Ok(payload_for(session))
}

/// Sets package filters and safety/expert options. Filters are applied to the payload only,
/// like `ApplyFilters` in `AndroidPackageViewModel`; no device command runs.
///
/// # Errors
/// Returns a message when the request, settings or lock fails.
pub fn android_set_options(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    if let Some(search) = value.get("searchText").and_then(Value::as_str) {
        search.clone_into(&mut session.search_text);
    }
    for (key, target) in [
        ("selectedList", &mut session.list_filter),
        ("selectedRemoval", &mut session.removal_filter),
        ("selectedState", &mut session.state_filter),
    ] {
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            text.clone_into(target);
        }
    }
    if let Some(flag) = value.get("selectedOnly").and_then(Value::as_bool) {
        session.selected_only = flag;
    }
    if let Some(flag) = value
        .get("disableInsteadOfUninstall")
        .and_then(Value::as_bool)
    {
        session.disable_instead_of_uninstall = flag;
    }
    if let Some(flag) = value.get("expertMode").and_then(Value::as_bool) {
        session.expert_mode = flag;
    }
    if let Some(text) = value.get("expertConfirmation").and_then(Value::as_str) {
        text.clone_into(&mut session.expert_confirmation);
    }
    if let Some(flag) = value.get("safetyAcknowledged").and_then(Value::as_bool) {
        android_runtime::save_safety_acknowledged(flag)?;
        session.safety_acknowledged = flag;
    }
    if let Some(id) = value.get("snapshotId").and_then(Value::as_str) {
        let exists = backup_service()
            .list_snapshots()
            .iter()
            .any(|snapshot| snapshot.id == id);
        session.selected_snapshot = exists.then(|| id.to_owned());
    }
    Ok(payload_for(session))
}

/// Toggles one package selection.
///
/// # Errors
/// Returns a message when the request or lock fails.
pub fn android_toggle_package(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let id = value.get("id").and_then(Value::as_str).unwrap_or_default();
    let selected = value
        .get("selected")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let exists = session
        .scan
        .as_ref()
        .is_some_and(|scan| scan.find(id).is_some());
    if exists {
        if selected {
            session.selected_packages.insert(id.to_owned());
        } else {
            session.selected_packages.remove(id);
        }
    }
    Ok(payload_for(session))
}

/// Applies a bulk selection action (`SelectAll`, `Clear`, `Invert`, `RecommendedPreset`).
///
/// # Errors
/// Returns a message when the request or state lock fails.
pub fn android_selection_action(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let action = value
        .get("action")
        .and_then(Value::as_str)
        .and_then(view::SelectionAction::parse);
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let Some(action) = action else {
        return Err("Unknown Android selection action.".to_owned());
    };
    let packages = session
        .scan
        .as_ref()
        .map_or_default(|scan| scan.packages.clone());
    let visible = visible_ids(session);
    view::apply_selection_action(action, &packages, &visible, &mut session.selected_packages);
    if action == view::SelectionAction::Recommended {
        view::SAFE_PRESET_MESSAGE.clone_into(&mut session.result_text);
    }
    Ok(payload_for(session))
}

/// Opens the review card for the current selection; mirrors `ReviewCommand`.
///
/// # Errors
/// Returns a message when the state lock fails.
pub fn android_review(state: &AndroidState) -> Result<String, String> {
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let selected: Vec<AndroidPackage> = session.scan.as_ref().map_or_default(|scan| {
        scan.packages
            .iter()
            .filter(|package| session.selected_packages.contains(&package.id))
            .cloned()
            .collect()
    });
    if selected.is_empty() {
        view::REVIEW_NOTHING_SELECTED.clone_into(&mut session.review_text);
        session.review_open = false;
    } else {
        session.review_text = view::review_text(&selected);
        session.review_open = true;
    }
    Ok(payload_for(session))
}

/// Closes the review card without changing the selection.
///
/// # Errors
/// Returns a message when the state lock fails.
pub fn android_close_review(state: &AndroidState) -> Result<String, String> {
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    session.review_open = false;
    Ok(payload_for(session))
}

pub(crate) fn visible_ids(session: &AndroidSession) -> Vec<String> {
    session.scan.as_ref().map_or_default(|scan| {
        scan.packages
            .iter()
            .filter(|package| package_matches(session, package))
            .map(|package| package.id.clone())
            .collect()
    })
}

pub(crate) fn package_matches(session: &AndroidSession, package: &AndroidPackage) -> bool {
    view::matches_filters(
        package,
        &session.search_text,
        &session.list_filter,
        &session.removal_filter,
        &session.state_filter,
        session.selected_only,
        session.selected_packages.contains(&package.id),
    )
}
