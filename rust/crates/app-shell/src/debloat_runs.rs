// SPDX-License-Identifier: GPL-3.0-or-later
//! Debloat run commands: detect, apply and undo (card V10-R4-06).

use serde_json::Value;

use crate::debloat::{
    data_dir, parse_request_value, report_from_record, require_enabled, update_report,
    with_backend_engine,
};
use crate::debloat_payload::{build_payload, mark_applied};
use crate::debloat_state::{DebloatState, ReportState, initialize, refresh_history};

/// Detects selected tweaks through the elevated helper; never writes.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_detect(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let count = session.selected_ids().len();
    if count == 0 {
        return Ok(build_payload(&session, flags));
    }
    let target = session.selected_target.clone();
    let mut applied = 0_usize;
    let mut failure: Option<String> = None;
    with_backend_engine(&dir, |engine| {
        for row in &mut session.rows {
            if !row.selected || !row.selectable {
                continue;
            }
            let outcome = engine.detect(&row.tweak_id, &target);
            if !outcome.success {
                failure = Some(outcome.message);
                break;
            }
            row.applied = outcome.detected == Some(true);
            if outcome.detected == Some(true) {
                applied += 1;
            }
        }
    });
    session.review_open = false;
    if let Some(message) = failure {
        update_report(
            &mut session,
            ReportState {
                headline: "Detection stopped".to_owned(),
                detail: message.clone(),
                is_failure: true,
                ..ReportState::default()
            },
            &message,
        );
    } else {
        update_report(
            &mut session,
            ReportState {
                headline: "Detection finished".to_owned(),
                detail: format!(
                    "{applied} of {count} selected tweak(s) are already applied. Apply leaves those untouched."
                ),
                ..ReportState::default()
            },
            "",
        );
    }
    Ok(build_payload(&session, flags))
}

/// Applies the selected tweaks through the elevated helper and journals the truth.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
pub fn debloat_apply(state: &DebloatState, request: &str) -> Result<String, String> {
    let flags = require_enabled()?;
    let value = parse_request_value(request).unwrap_or(Value::Null);
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    if let Some(create) = value.get("createRestorePoint").and_then(Value::as_bool) {
        session.create_restore_point = create;
    }
    let ids = session.selected_ids();
    if ids.is_empty() {
        return Ok(build_payload(&session, flags));
    }
    session.review_open = false;
    let build = session.os_build;
    let is_windows11 = session.is_windows11;
    let create_restore_point = session.create_restore_point;
    let target = session.selected_target.clone();
    let record = with_backend_engine(&dir, |engine| {
        engine.apply(&ids, build, is_windows11, create_restore_point, &target)
    });
    let applied_ids: Vec<String> = record
        .entries
        .iter()
        .map(|entry| entry.tweak_id.clone())
        .collect();
    mark_applied(&mut session, &applied_ids);
    let report = report_from_record(&record, ids.len());
    update_report(&mut session, report, &record.failure_message);
    refresh_history(&mut session, &dir);
    Ok(build_payload(&session, flags))
}

/// Undoes the latest journaled run in reverse order through the elevated helper.
///
/// # Errors
///
/// Returns a message when Windows debloat is off or the lock fails.
#[allow(clippy::redundant_closure_for_method_calls)]
pub fn debloat_undo(state: &DebloatState) -> Result<String, String> {
    let flags = require_enabled()?;
    let dir = data_dir();
    let mut session = state.lock()?;
    initialize(&mut session, &dir);
    let outcome = with_backend_engine(&dir, |engine| engine.undo());
    if outcome.success {
        for row in &mut session.rows {
            row.applied = false;
        }
    }
    session.review_open = false;
    update_report(
        &mut session,
        ReportState {
            headline: if outcome.success {
                "Last run undone".to_owned()
            } else {
                "Undo failed".to_owned()
            },
            detail: outcome.message.clone(),
            is_failure: !outcome.success,
            ..ReportState::default()
        },
        &outcome.message,
    );
    refresh_history(&mut session, &dir);
    Ok(build_payload(&session, flags))
}
