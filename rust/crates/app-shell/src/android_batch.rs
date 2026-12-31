// SPDX-License-Identifier: GPL-3.0-or-later
//! Android tab batch, snapshot and selection-file actions (card V10-R4-08).
#![allow(clippy::assigning_clones, clippy::map_unwrap_or)]

use std::path::{Path, PathBuf};
use std::process::Command;

use fpm_adb::catalog::FpmPackageLoadStatus;
use fpm_adb::engine::PackageListProvider;
use fpm_adb::package::{AndroidPackage, PackageApplyOptions};
use fpm_adb::view;
use serde_json::Value;

use crate::android_actions::{parse_request, payload_for};
use crate::android_state::{
    AndroidSession, AndroidState, backup_service, ensure_session, import_package_list,
    refresh_scan, with_engine,
};

fn confirmed(value: &Value) -> bool {
    value
        .get("confirmed")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn selected_packages(session: &AndroidSession) -> Vec<AndroidPackage> {
    session
        .scan
        .as_ref()
        .map(|scan| {
            scan.packages
                .iter()
                .filter(|package| session.selected_packages.contains(&package.id))
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Applies selected package changes and verifies them with a re-scan.
///
/// # Errors
/// Returns a message when the request or state lock fails.
#[allow(clippy::too_many_lines)]
pub fn android_apply(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    if !session.safety_acknowledged {
        return Ok(payload_for(session));
    }
    let Some(device) = session.selected_device().cloned() else {
        return Ok(payload_for(session));
    };
    let Some(user) = session.selected_user().cloned() else {
        return Ok(payload_for(session));
    };
    let selected = selected_packages(session);
    let blocked = selected
        .iter()
        .filter(|package| {
            view::package_blocked(package, session.expert_mode, &session.expert_confirmation)
        })
        .count();
    if blocked > 0 {
        session.review_text = view::APPLY_BLOCKED_MESSAGE.to_owned();
        return Ok(payload_for(session));
    }
    if !confirmed(&value) {
        session.result_text = view::BATCH_CANCELLED.to_owned();
        return Ok(payload_for(session));
    }
    let requests: Vec<_> = selected.iter().map(view::request_for_package).collect();
    let options = PackageApplyOptions {
        disable_instead_of_uninstall: session.disable_instead_of_uninstall,
        expert_mode: session.expert_mode,
        expert_confirmation: Some(session.expert_confirmation.clone()),
    };
    session.review_open = false;
    session.result_text = view::APPLYING_PACKAGE_ACTIONS.to_owned();
    let backup = backup_service();
    if let Some(scan) = session.scan.clone()
        && let Err(error) = backup.create_snapshot(&device, &user, &scan)
    {
        session.result_text = view::package_batch_failed_text(&error);
        return Ok(payload_for(session));
    }
    let result = with_engine(session, |engine| {
        engine.apply(&device, user.id, &requests, &options, &|| false)
    });
    session.last_applied.clone_from(&result.results);
    if let Err(error) = backup.append_log(&device, &user, &result.results) {
        session.result_text = view::package_batch_failed_text(&error);
        return Ok(payload_for(session));
    }
    session.result_text = view::apply_result_text(&result);
    refresh_scan(session);
    Ok(payload_for(session))
}

/// Undoes successful actions from the last batch after confirmation.
///
/// # Errors
/// Returns a message when the request or state lock fails.
pub fn android_undo(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    if session.last_applied.is_empty() {
        return Ok(payload_for(session));
    }
    let Some(device) = session.selected_device().cloned() else {
        return Ok(payload_for(session));
    };
    let Some(user) = session.selected_user().cloned() else {
        return Ok(payload_for(session));
    };
    let inverse = view::inverse_requests(&session.last_applied);
    if inverse.is_empty() {
        session.result_text = view::UNDO_NOTHING.to_owned();
        return Ok(payload_for(session));
    }
    if !confirmed(&value) {
        session.result_text = view::UNDO_CANCELLED.to_owned();
        return Ok(payload_for(session));
    }
    let options = PackageApplyOptions {
        expert_mode: session.expert_mode,
        expert_confirmation: Some(session.expert_confirmation.clone()),
        ..PackageApplyOptions::default()
    };
    let result = with_engine(session, |engine| {
        engine.apply(&device, user.id, &inverse, &options, &|| false)
    });
    session.result_text = view::undo_result_text(&result.message);
    refresh_scan(session);
    Ok(payload_for(session))
}

/// Creates a package snapshot for the selected device, user and scan.
///
/// # Errors
/// Returns a message when the state lock or snapshot write fails.
pub fn android_create_snapshot(state: &AndroidState) -> Result<String, String> {
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let (Some(device), Some(user), Some(scan)) = (
        session.selected_device().cloned(),
        session.selected_user().cloned(),
        session.scan.clone(),
    ) else {
        return Ok(payload_for(session));
    };
    let backup = backup_service();
    match backup.create_snapshot(&device, &user, &scan) {
        Ok(snapshot) => {
            if session.selected_snapshot.is_none() {
                session.selected_snapshot = backup
                    .list_snapshots()
                    .into_iter()
                    .next()
                    .map(|item| item.id);
            }
            session.result_text = view::snapshot_created_text(&snapshot.id);
        }
        Err(error) => {
            session.result_text = format!("Snapshot could not be created: {error}");
        }
    }
    Ok(payload_for(session))
}

fn snapshot_path(id: &str) -> Option<PathBuf> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return None;
    }
    let backup = backup_service();
    backup
        .list_snapshots()
        .iter()
        .find(|snapshot| snapshot.id == id)
        .map(|_| {
            crate::shell::data_dir()
                .join("android")
                .join("backups")
                .join(format!("{id}.json"))
        })
}

/// Restores a saved snapshot after confirmation and verifies the result.
///
/// # Errors
/// Returns a message when the request or state lock fails.
pub fn android_restore_snapshot(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let id = value
        .get("snapshotId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let Some(device) = session.selected_device().cloned() else {
        return Ok(payload_for(session));
    };
    let Some(user) = session.selected_user().cloned() else {
        return Ok(payload_for(session));
    };
    if id.is_empty() {
        return Ok(payload_for(session));
    }
    session.selected_snapshot = Some(id.clone());
    if !confirmed(&value) {
        session.result_text = view::SNAPSHOT_RESTORE_CANCELLED.to_owned();
        return Ok(payload_for(session));
    }
    let Some(path) = snapshot_path(&id) else {
        session.result_text = view::SNAPSHOT_UNAVAILABLE.to_owned();
        return Ok(payload_for(session));
    };
    let backup = backup_service();
    let Ok(snapshot) = backup.read_snapshot(&path) else {
        session.result_text = view::SNAPSHOT_UNAVAILABLE.to_owned();
        return Ok(payload_for(session));
    };
    match with_engine(session, |engine| {
        backup.restore_snapshot(engine, &device, &user, &snapshot, &|| false)
    }) {
        Ok(result) => {
            session.result_text = view::restore_result_text(&result);
            refresh_scan(session);
        }
        Err(error) => session.result_text = format!("Snapshot restore failed: {error}"),
    }
    Ok(payload_for(session))
}

/// Exports the current package selection to a typed path.
///
/// # Errors
/// Returns a message when the request or state lock fails.
pub fn android_export_selection(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let as_text = value
        .get("format")
        .and_then(Value::as_str)
        .is_some_and(|format| format.eq_ignore_ascii_case("text"));
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let ids: Vec<String> = selected_packages(session)
        .into_iter()
        .map(|package| package.id)
        .collect();
    match backup_service().export_selection(Path::new(path), &ids, as_text) {
        Ok(()) => {
            session.result_text = view::selection_exported_text(ids.len());
        }
        Err(error) => session.result_text = format!("Selection export failed: {error}"),
    }
    Ok(payload_for(session))
}

/// Imports a selection file and marks matching scanned packages.
///
/// # Errors
/// Returns a message when the request or state lock fails.
pub fn android_import_selection(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let load_result = session.lists.load_built_in();
    if load_result.status != FpmPackageLoadStatus::Ready || load_result.catalog.is_none() {
        session.result_text = view::package_list_load_error_text(&load_result.message);
        return Ok(payload_for(session));
    }
    let Some(catalog) = session.lists.current_catalog().cloned() else {
        session.result_text = view::package_list_load_error_text(&load_result.message);
        return Ok(payload_for(session));
    };
    match backup_service().import_selection(Path::new(path), &catalog) {
        Ok(result) => {
            session.selected_packages = session
                .scan
                .as_ref()
                .map(|scan| {
                    scan.packages
                        .iter()
                        .filter(|package| result.package_ids.contains(&package.id))
                        .map(|package| package.id.clone())
                        .collect()
                })
                .unwrap_or_default();
            session.result_text = result.message;
        }
        Err(error) => session.result_text = format!("Selection import failed: {error}"),
    }
    Ok(payload_for(session))
}

/// Imports a user-provided UAD/package list file.
///
/// # Errors
/// Returns a message when the request, state lock or list store fails.
pub fn android_import_list(state: &AndroidState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    import_package_list(session, path);
    Ok(payload_for(session))
}

/// Opens the action log in Explorer, creating the header first.
///
/// # Errors
/// Returns a message when the state lock fails.
pub fn android_open_log(state: &AndroidState) -> Result<String, String> {
    let mut guard = state.lock()?;
    let session = ensure_session(&mut guard);
    let path = crate::shell::data_dir()
        .join("android")
        .join("android_actions.log");
    let result = (|| -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        if !path.exists() {
            std::fs::write(&path, "FPM Android action log\r\n")
                .map_err(|error| error.to_string())?;
        }
        Command::new("explorer.exe")
            .arg(&path)
            .spawn()
            .map_err(|error| error.to_string())?;
        Ok(())
    })();
    if let Err(error) = result {
        session.result_text = view::open_log_error_text(&error);
    }
    Ok(payload_for(session))
}
