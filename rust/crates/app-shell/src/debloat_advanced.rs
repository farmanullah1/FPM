// SPDX-License-Identifier: GPL-3.0-or-later
//! Advanced Debloat page commands: targets, preset files, apps and drift (card V10-R4-06).

use std::collections::BTreeSet;
use std::fs;

use fpm_debloat_win::page::{DebloatDriftItem, summarize_drift};
use fpm_debloat_win::preset_file;
use fpm_debloat_win::presets::CUSTOM_ID;
use fpm_debloat_win::view;
use serde_json::Value;

use crate::debloat::{parse_request_value, require_enabled, with_backend_engine};
use crate::debloat_payload::build_payload;
use crate::debloat_state::{DebloatState, initialize, journal_store, refresh_history};

/// Selects one typed target from the profile picker and clears applied flags.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the target is unknown or the lock fails.
pub fn debloat_set_target(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let token = value
        .get("token")
        .and_then(Value::as_str)
        .ok_or_else(|| "No debloat target was given.".to_owned())?;
    let dir = crate::shell::data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let Some(option) = view::find_target(&session.targets, token).cloned() else {
        return Err("Choose a local profile target from the list.".to_owned());
    };
    session.selected_target = option.token;
    session.target_warning = option.warning;
    for row in &mut session.rows {
        row.applied = false;
    }
    session.status_message = format!("Target: {}", option.display_name);
    Ok(build_payload(&session, flags))
}

/// Re-reads local profiles and resets the target to the signed-in account.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_refresh_targets(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = crate::shell::data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    crate::debloat_state::refresh_targets(&mut session);
    for row in &mut session.rows {
        row.applied = false;
    }
    "Target: This account".clone_into(&mut session.status_message);
    Ok(build_payload(&session, flags))
}

/// Selects or clears one catalog app for preset files.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the request is invalid or the lock fails.
pub fn debloat_toggle_app(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let app_id = value
        .get("appId")
        .and_then(Value::as_str)
        .ok_or_else(|| "No catalog app was given.".to_owned())?;
    let selected = value
        .get("selected")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No catalog app selection value was given.".to_owned())?;
    let dir = crate::shell::data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    if !session.catalog.apps.iter().any(|app| app.id == app_id) {
        return Err(format!("Unknown catalog app '{app_id}'."));
    }
    if selected {
        session.selected_apps.insert(app_id.to_owned());
    } else {
        session.selected_apps.remove(app_id);
    }
    Ok(build_payload(&session, flags))
}

/// Writes the selected tweak and app ids to a preset file.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the request is invalid or the lock fails.
pub fn debloat_export_preset(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let dir = crate::shell::data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let requested = value
        .get("path")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_owned);
    let path = requested.unwrap_or_else(|| session.preset_file_path.clone());
    let tweak_ids: Vec<String> = session
        .rows
        .iter()
        .filter(|row| row.selected && row.selectable)
        .map(|row| row.tweak_id.clone())
        .collect();
    let app_ids: Vec<String> = session.selected_apps.iter().cloned().collect();
    let selected_count = session.rows.iter().filter(|row| row.selected).count();
    let app_count = session.selected_apps.len();
    let result = (|| {
        let json = preset_file::serialize(&tweak_ids, &app_ids);
        let target = std::path::Path::new(&path);
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::write(target, json).map_err(|error| error.to_string())
    })();
    let message = match result {
        Ok(()) => {
            format!("Exported {selected_count} tweak id(s) and {app_count} app id(s) to {path}.")
        }
        Err(error) => format!("Export failed: {error}"),
    };
    message.clone_into(&mut session.preset_file_text);
    session.status_message = message;
    Ok(build_payload(&session, flags))
}

/// Imports tweak and app ids from a preset file and selects the known usable tweaks.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the request is invalid or the lock fails.
pub fn debloat_import_preset(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let dir = crate::shell::data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let requested = value
        .get("path")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_owned);
    let path = requested.unwrap_or_else(|| session.preset_file_path.clone());
    let parsed = fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|text| preset_file::parse(&text, &session.catalog));
    match parsed {
        Ok(import) => {
            let ids: BTreeSet<String> = import.tweak_ids.iter().cloned().collect();
            for row in &mut session.rows {
                row.selected = ids.contains(&row.tweak_id) && row.selectable;
            }
            session.selected_apps = import.app_ids.iter().cloned().collect();
            CUSTOM_ID.clone_into(&mut session.selected_preset);
            let warnings = if import.warnings.is_empty() {
                "All ids matched the catalog.".to_owned()
            } else {
                import.warnings.join(" ")
            };
            let message = format!(
                "Imported {} tweak id(s) and {} app id(s). {warnings}",
                import.tweak_ids.len(),
                import.app_ids.len()
            );
            message.clone_into(&mut session.preset_file_text);
            session.status_message = message;
            if session.selected_ids().is_empty() {
                session.review_open = false;
            }
        }
        Err(error) => {
            let message = format!("Import refused: {error}");
            message.clone_into(&mut session.preset_file_text);
            session.status_message = message;
        }
    }
    Ok(build_payload(&session, flags))
}

/// Re-detects the latest journaled run report-only; never reapplies anything.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_check_drift(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = crate::shell::data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let latest = journal_store(&dir).load_latest();
    let Some(latest) = latest.filter(|record| !record.entries.is_empty()) else {
        "No journaled tweak run to check.".clone_into(&mut session.drift_text);
        return Ok(build_payload(&session, flags));
    };
    let mut items = Vec::new();
    with_backend_engine(&dir, |engine| {
        for entry in &latest.entries {
            let outcome = engine.detect(&entry.tweak_id, &latest.target_user);
            items.push(DebloatDriftItem {
                tweak_id: entry.tweak_id.clone(),
                title: entry.title.clone(),
                still_applied: outcome.success && outcome.detected == Some(true),
            });
        }
    });
    let summary = summarize_drift(&items);
    summary.clone_into(&mut session.drift_text);
    session.status_message = summary;
    refresh_history(&mut session, &dir);
    Ok(build_payload(&session, flags))
}
