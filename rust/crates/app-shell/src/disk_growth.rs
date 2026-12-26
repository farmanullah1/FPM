// SPDX-License-Identifier: GPL-3.0-or-later
//! Growth watch shell commands (card V10-R3-04), ported from `GrowthWatchViewModel`: snapshots,
//! limits, retention, alerts text and the local JSON export. Only FPM's own history is written.

use fpm_system::{
    GROWTH_CLEAR_BODY, GROWTH_CLEAR_TITLE, GROWTH_HISTORY_CLEARED, GROWTH_INITIAL_SNAPSHOT,
    GROWTH_LIMITS_INVALID, GROWTH_NO_ALERTS, GROWTH_PAUSED, GROWTH_REFRESHED, GROWTH_RESUMED,
    GROWTH_RETENTION_UNLIMITED, SnapshotRetention, StorageGrowthReport, VolumeGrowthRow,
    VolumeLimits, format_one_decimal, growth_export_failed, growth_export_folder_unavailable,
    growth_exported, growth_limits_saved, growth_retention_days, growth_unavailable,
};
use serde_json::{Value, json};

use crate::disk::{DiskState, Session, drive_snapshots, now_secs, open_folder};

fn limits_texts(limits: &VolumeLimits) -> (String, String) {
    (
        format_one_decimal(limits.minimum_free_gb),
        format_one_decimal(limits.budget_used_gb),
    )
}

fn selected_row(session: &Session) -> Option<&VolumeGrowthRow> {
    let name = session.selected_volume.as_deref()?;
    session
        .report
        .as_ref()?
        .volumes
        .iter()
        .find(|row| row.name == name)
}

fn ensure_selected(session: &mut Session) {
    let names: Vec<String> = session.report.as_ref().map_or_else(Vec::new, |report| {
        report.volumes.iter().map(|row| row.name.clone()).collect()
    });
    let valid = session
        .selected_volume
        .as_ref()
        .is_some_and(|name| names.contains(name));
    if !valid {
        session.selected_volume = names.into_iter().next();
    }
}

/// Growth card payload from the held report and service settings.
pub(crate) fn growth_json(session: &mut Session) -> Value {
    let (minimum, budget) = selected_row(session).map_or_else(
        || ("10".to_owned(), "0".to_owned()),
        |row| limits_texts(&row.limits),
    );
    let export_folder_text = session.export_folder.as_deref().map_or_else(
        || "Exports stay in the data folder.".to_owned(),
        str::to_owned,
    );
    let paused = session.growth.is_paused();
    let retention = session.growth.retention() as i32;

    let Some(report) = &session.report else {
        return json!({
            "statusMessage": session.growth_status,
            "snapshotText": GROWTH_INITIAL_SNAPSHOT,
            "alertsText": GROWTH_NO_ALERTS,
            "hasAlerts": false,
            "exportFolderText": export_folder_text,
            "isPaused": paused,
            "retention": retention,
            "volumeNames": [],
            "volumes": [],
            "selectedVolume": session.selected_volume,
            "minimumFreeText": minimum,
            "budgetUsedText": budget,
            "clearTitle": GROWTH_CLEAR_TITLE,
            "clearBody": GROWTH_CLEAR_BODY
        });
    };
    let snapshot_text = if report.is_available {
        report.message.clone()
    } else {
        growth_unavailable(report.unavailable_reason.as_deref().unwrap_or_default())
    };
    let alerts = report.alerts();
    let alerts_text = if alerts.is_empty() {
        GROWTH_NO_ALERTS.to_owned()
    } else {
        alerts.join("\n")
    };
    let volumes: Vec<Value> = report
        .volumes
        .iter()
        .map(|row| {
            let (min_text, budget_text) = limits_texts(&row.limits);
            json!({
                "name": row.name,
                "totalBytes": row.total_bytes,
                "freeBytes": row.free_bytes,
                "freeText": row.free_text(),
                "usedText": row.used_text(),
                "changeText": row.change_text(),
                "confidenceText": row.confidence_text(),
                "availability": row.availability,
                "confidence": row.confidence,
                "lowSpaceDate": row.low_space_date,
                "message": row.message,
                "sampleCount": row.sample_count,
                "alerts": row.alerts,
                "hasAlerts": row.has_alerts(),
                "minimumFreeGb": row.limits.minimum_free_gb,
                "budgetUsedGb": row.limits.budget_used_gb,
                "minimumFreeText": min_text,
                "budgetUsedText": budget_text
            })
        })
        .collect();
    json!({
        "statusMessage": session.growth_status,
        "snapshotText": snapshot_text,
        "alertsText": alerts_text,
        "hasAlerts": report.has_alerts(),
        "exportFolderText": export_folder_text,
        "isPaused": paused,
        "retention": retention,
        "volumeNames": report.volumes.iter().map(|row| row.name.clone()).collect::<Vec<_>>(),
        "volumes": volumes,
        "selectedVolume": session.selected_volume,
        "minimumFreeText": minimum,
        "budgetUsedText": budget,
        "clearTitle": GROWTH_CLEAR_TITLE,
        "clearBody": GROWTH_CLEAR_BODY
    })
}

fn apply_refresh(session: &mut Session, record_snapshot: bool) {
    let now = now_secs();
    let report = match drive_snapshots() {
        Ok(drives) => session.growth.get_report(record_snapshot, now, &drives),
        Err(message) => {
            let reason = format!("Drive space could not be read: {message}");
            StorageGrowthReport {
                is_available: false,
                message: reason.clone(),
                volumes: Vec::new(),
                snapshot_count: 0,
                unavailable_reason: Some(reason),
            }
        }
    };
    session.growth_status = if report.is_available {
        GROWTH_REFRESHED.to_owned()
    } else {
        growth_unavailable(report.unavailable_reason.as_deref().unwrap_or_default())
    };
    session.report = Some(report);
    ensure_selected(session);
}

/// Reads drives and refreshes the growth report.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_growth_refresh(state: &DiskState, request: &str) -> Result<String, String> {
    let record_snapshot = serde_json::from_str::<Value>(request)
        .ok()
        .and_then(|value| value.get("recordSnapshot").and_then(Value::as_bool))
        .unwrap_or(false);
    let mut session = state.lock()?;
    apply_refresh(&mut session, record_snapshot);
    Ok(growth_json(&mut session).to_string())
}

/// Selects the volume whose limits are edited.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_growth_select(state: &DiskState, request: &str) -> Result<String, String> {
    let request = parse_request(request)?;
    let volume = request
        .get("volume")
        .and_then(Value::as_str)
        .ok_or_else(|| "No volume was given.".to_owned())?;
    let mut session = state.lock()?;
    session.selected_volume = Some(volume.to_owned());
    Ok(growth_json(&mut session).to_string())
}

/// Pauses or resumes snapshot recording.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_growth_set_paused(state: &DiskState, request: &str) -> Result<String, String> {
    let request = parse_request(request)?;
    let paused = request
        .get("paused")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No paused flag was given.".to_owned())?;
    let mut session = state.lock()?;
    session.growth.set_paused(paused);
    let message = if paused {
        GROWTH_PAUSED
    } else {
        GROWTH_RESUMED
    };
    message.clone_into(&mut session.growth_status);
    Ok(growth_json(&mut session).to_string())
}

/// Sets snapshot retention and refreshes the report.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_growth_set_retention(state: &DiskState, request: &str) -> Result<String, String> {
    let request = parse_request(request)?;
    let days = request
        .get("days")
        .and_then(Value::as_i64)
        .ok_or_else(|| "No retention was given.".to_owned())?;
    let retention = match days {
        0 => SnapshotRetention::Unlimited,
        7 => SnapshotRetention::Days7,
        90 => SnapshotRetention::Days90,
        _ => SnapshotRetention::Days30,
    };
    let mut session = state.lock()?;
    session.growth.set_retention(retention, now_secs());
    apply_refresh(&mut session, false);
    session.growth_status = if retention == SnapshotRetention::Unlimited {
        GROWTH_RETENTION_UNLIMITED.to_owned()
    } else {
        growth_retention_days(days)
    };
    Ok(growth_json(&mut session).to_string())
}

/// Saves per-volume limits and refreshes the report.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_growth_set_limits(state: &DiskState, request: &str) -> Result<String, String> {
    let request = parse_request(request)?;
    let volume = request
        .get("volume")
        .and_then(Value::as_str)
        .ok_or_else(|| "No volume was given.".to_owned())?;
    let minimum = request.get("minimumFreeGb").and_then(Value::as_f64);
    let budget = request.get("budgetUsedGb").and_then(Value::as_f64);
    let mut session = state.lock()?;
    let (Some(minimum), Some(budget)) = (minimum, budget) else {
        GROWTH_LIMITS_INVALID.clone_into(&mut session.growth_status);
        return Ok(growth_json(&mut session).to_string());
    };
    if minimum < 0.0 || budget < 0.0 {
        GROWTH_LIMITS_INVALID.clone_into(&mut session.growth_status);
        return Ok(growth_json(&mut session).to_string());
    }
    session.selected_volume = Some(volume.to_owned());
    session.growth.set_limits(volume, minimum, budget);
    apply_refresh(&mut session, false);
    session.growth_status = growth_limits_saved(volume);
    Ok(growth_json(&mut session).to_string())
}

/// Clears the stored growth snapshots and refreshes the report.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_growth_clear_history(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.growth.clear_history();
    apply_refresh(&mut session, false);
    GROWTH_HISTORY_CLEARED.clone_into(&mut session.growth_status);
    Ok(growth_json(&mut session).to_string())
}

/// Exports the stored growth history into the data folder's exports directory.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_growth_export(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    match session.growth.export(now_secs()) {
        Ok(path) => {
            session.export_folder = path
                .parent()
                .map(|folder| folder.to_string_lossy().into_owned());
            session.growth_status = growth_exported(&path.to_string_lossy());
        }
        Err(message) => session.growth_status = growth_export_failed(&message),
    }
    Ok(growth_json(&mut session).to_string())
}

/// Opens the export folder; exports first when no export exists yet.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_growth_open_export(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    if session.export_folder.is_none() {
        match session.growth.export(now_secs()) {
            Ok(path) => {
                session.export_folder = path
                    .parent()
                    .map(|folder| folder.to_string_lossy().into_owned());
            }
            Err(message) => {
                session.growth_status = growth_export_folder_unavailable(&message);
                return Ok(growth_json(&mut session).to_string());
            }
        }
    }
    if let Some(folder) = session.export_folder.clone() {
        open_folder(&folder);
    }
    Ok(growth_json(&mut session).to_string())
}

fn parse_request(request: &str) -> Result<Value, String> {
    serde_json::from_str(request).map_err(|err| format!("Invalid growth request: {err}"))
}
