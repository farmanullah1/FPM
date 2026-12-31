// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri commands for the Windows Debloat page (card V10-R4-06).

use std::path::PathBuf;

use fpm_debloat_win::cli_text::DISABLED_MESSAGE;
use fpm_debloat_win::engine::{DebloatEngine, NullLogger};
use fpm_debloat_win::model::DebloatRunRecord;
use fpm_debloat_win::page::DebloatRunReport;
use fpm_debloat_win::presets::CUSTOM_ID;
use fpm_debloat_win::view;
use serde_json::Value;

use crate::debloat_helper::HelperBackend;
use crate::debloat_payload::{FeatureFlags, android_only_payload, build_payload, off_payload};
use crate::debloat_state::{
    DebloatState, ReportState, Session, apply_preset_selection, backup_path, initialize,
    journal_store, refresh_history,
};

pub(crate) fn feature_flags() -> FeatureFlags {
    let settings = crate::shell::settings_store().load().settings;
    FeatureFlags {
        windows: settings.windows_debloat_enabled,
        android: settings.android_debloat_enabled,
    }
}

pub(crate) fn data_dir() -> PathBuf {
    crate::shell::data_dir()
}

pub(crate) fn require_enabled() -> Result<FeatureFlags, String> {
    let flags = feature_flags();
    if flags.windows {
        Ok(flags)
    } else {
        Err(DISABLED_MESSAGE.to_owned())
    }
}

pub(crate) fn parse_request_value(request: &str) -> Result<Value, String> {
    serde_json::from_str(request).map_err(|error| format!("Invalid debloat request: {error}"))
}

fn recompute_status(session: &mut Session) {
    let count = session.selected_ids().len();
    session.status_message = if count == 0 {
        "Select at least one tweak, or choose a preset.".to_owned()
    } else {
        format!("{count} tweak(s) selected.")
    };
    if count == 0 {
        session.review_open = false;
    }
}

pub(crate) fn update_report(session: &mut Session, report: ReportState, status: &str) {
    session.report = Some(report);
    let headline = session
        .report
        .as_ref()
        .map_or(String::new(), |value| value.headline.clone());
    session.status_message = if status.is_empty() {
        headline
    } else {
        status.to_owned()
    };
}

pub(crate) fn with_backend_engine<T>(
    data_dir: &std::path::Path,
    action: impl FnOnce(&mut DebloatEngine<'_>) -> T,
) -> T {
    let backend = HelperBackend::live();
    let mut executor = backend.clone();
    let mut restore = backend;
    let mut logger = NullLogger;
    let mut engine = DebloatEngine::new(
        &mut executor,
        &mut restore,
        &mut logger,
        journal_store(data_dir),
        backup_path(data_dir),
    );
    action(&mut engine)
}

pub(crate) fn report_from_record(record: &DebloatRunRecord, selected: usize) -> ReportState {
    let report = DebloatRunReport::from_record(record, selected);
    ReportState {
        headline: report.headline,
        detail: report.detail,
        is_failure: report.is_failure,
        rolled_back: report.rolled_back,
        can_undo: report.can_undo,
    }
}

/// Returns the Debloat page state, or the feature-off payload when Windows debloat is off.
///
/// # Errors
///
/// Returns a message when the state lock or settings cannot be read.
pub fn debloat_state(state: &DebloatState) -> Result<String, String> {
    let flags = feature_flags();
    if !flags.windows && !flags.android {
        return Ok(off_payload(flags));
    }
    if !flags.windows {
        return Ok(android_only_payload(flags));
    }
    let mut session = state.lock()?;
    initialize(&mut session, &data_dir());
    Ok(build_payload(&session, flags))
}

/// Refreshes profiles and history without changing the selection.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the state lock fails.
pub fn debloat_refresh(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    crate::debloat_state::refresh_targets(&mut session);
    refresh_history(&mut session, &dir);
    "Profiles and history refreshed.".clone_into(&mut session.status_message);
    Ok(build_payload(&session, flags))
}

/// Updates category and search filters, matching `DebloatViewModel.RebuildTweaks`.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the request is invalid or the lock fails.
pub fn debloat_set_filter(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    if let Some(category) = value.get("category") {
        session.selected_category = match category.as_str() {
            Some(name) if !name.trim().is_empty() && !name.eq_ignore_ascii_case("All tweaks") => {
                Some(name.to_owned())
            }
            _ => None,
        };
    }
    if let Some(search) = value.get("search").and_then(Value::as_str) {
        search.clone_into(&mut session.search);
    }
    Ok(build_payload(&session, flags))
}

/// Applies one named preset or marks the current selection as custom.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the preset is unknown or the lock fails.
pub fn debloat_set_preset(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let preset_id = value
        .get("presetId")
        .and_then(Value::as_str)
        .ok_or_else(|| "No debloat preset was given.".to_owned())?;
    if !fpm_debloat_win::presets::all()
        .iter()
        .any(|preset| preset.id.eq_ignore_ascii_case(preset_id))
    {
        return Err(format!("Unknown debloat preset '{preset_id}'."));
    }
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    if preset_id.eq_ignore_ascii_case(CUSTOM_ID) {
        CUSTOM_ID.clone_into(&mut session.selected_preset);
    } else {
        apply_preset_selection(&mut session, &preset_id.to_ascii_lowercase());
    }
    Ok(build_payload(&session, flags))
}

/// Selects or clears one tweak row and switches the preset to Custom.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the request is invalid or the lock fails.
pub fn debloat_toggle_tweak(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let tweak_id = value
        .get("tweakId")
        .and_then(Value::as_str)
        .ok_or_else(|| "No debloat tweak was given.".to_owned())?;
    let selected = value
        .get("selected")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No debloat selection value was given.".to_owned())?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let Some(row) = session
        .rows
        .iter_mut()
        .find(|row| row.tweak_id == tweak_id && row.selectable)
    else {
        return Err(format!("Tweak '{tweak_id}' cannot be selected."));
    };
    if row.selected != selected {
        row.selected = selected;
        CUSTOM_ID.clone_into(&mut session.selected_preset);
    }
    recompute_status(&mut session);
    Ok(build_payload(&session, flags))
}

/// Selects every visible selectable tweak and marks the preset Custom.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_select_all(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let visible = session.visible_selectable_ids();
    for row in &mut session.rows {
        if row.selectable && visible.contains(&row.tweak_id) {
            row.selected = true;
        }
    }
    CUSTOM_ID.clone_into(&mut session.selected_preset);
    recompute_status(&mut session);
    Ok(build_payload(&session, flags))
}

/// Clears all tweak selections and marks the preset Custom.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_clear_selection(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    for row in &mut session.rows {
        row.selected = false;
    }
    CUSTOM_ID.clone_into(&mut session.selected_preset);
    recompute_status(&mut session);
    Ok(build_payload(&session, flags))
}

/// Opens the typed review with selected tweak titles and action descriptions.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_review(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let tweaks = session.selected_tweaks();
    session.review_items = view::review_lines(&tweaks);
    session.review_open = !session.review_items.is_empty();
    session.status_message = if session.review_open {
        "Review the typed changes, then apply. The helper captures the current values first."
            .to_owned()
    } else {
        "Nothing selected can be applied.".to_owned()
    };
    Ok(build_payload(&session, flags))
}

/// Closes the review card.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_close_review(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    session.review_open = false;
    Ok(build_payload(&session, flags))
}

/// Stores the restore-point toggle for the next apply.
///
/// # Errors
///
/// Returns a message when Windows debloat is off, the request is invalid or the lock fails.
pub fn debloat_set_restore_point(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request)?;
    let enabled = value
        .get("enabled")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No restore point setting was given.".to_owned())?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    session.create_restore_point = enabled;
    Ok(build_payload(&session, flags))
}
