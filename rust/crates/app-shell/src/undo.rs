// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo Center, quarantine restore and restore-point commands (card V10-R2-04).
//!
//! The shell reads the same files the C# build writes (`quarantine/manifest.json`,
//! `cleanup_history.json`, `whitelist.json`, `settings.json`) and returns one JSON payload for
//! the Storage page. Restore moves a quarantined file back to its original path; the restore
//! point request reports the missing elevated helper honestly instead of claiming success.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_cleanup::{
    CleanupHistoryService, QuarantineService, build_timeline, build_undo_center,
    format_local_minute, format_utc_time, parse_utc_time, restore_many_message,
};
use fpm_debloat_win::engine::RestorePointService;
use serde_json::{Value, json};

fn data_dir() -> PathBuf {
    crate::shell::settings_store().data_dir()
}

fn whitelist_paths(data_dir: &Path) -> Vec<String> {
    let Ok(json) = fs::read_to_string(data_dir.join("whitelist.json")) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&json) else {
        return Vec::new();
    };
    let list = value
        .get("paths")
        .or_else(|| value.get("Paths"))
        .and_then(Value::as_array);
    let mut out: Vec<String> = Vec::new();
    for entry in list.into_iter().flatten().filter_map(Value::as_str) {
        let trimmed = entry.trim().trim_end_matches(['\\', '/']);
        if trimmed.is_empty()
            || out
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(trimmed))
        {
            continue;
        }
        out.push(trimmed.to_owned());
    }
    out
}

fn recycle_bin_size() -> Result<u64, String> {
    #[cfg(windows)]
    {
        fpm_win::recycle_bin_size().map_err(|error| error.to_string())
    }
    #[cfg(not(windows))]
    {
        Ok(0)
    }
}

fn entry_json(entry: &fpm_cleanup::QuarantineEntry) -> Value {
    json!({
        "id": entry.id,
        "name": entry.name(),
        "originalPath": entry.original_path,
        "storedPath": entry.stored_path,
        "sizeText": entry.size_text(),
        "quarantinedText": entry.quarantined_text(),
        "hashText": entry.hash_text(),
        "detailText": entry.detail_text(),
        "bytes": entry.bytes,
        "reason": entry.reason,
    })
}

/// Returns the Undo Center, quarantine and restore-point payload for the page.
#[must_use]
pub fn cleanup_overview() -> String {
    let store = crate::shell::settings_store();
    let settings = store.load().settings;
    let dir = store.data_dir();
    let quarantine = QuarantineService::new(&dir);
    let entries = quarantine.get_entries();
    let history = CleanupHistoryService::with_data_dir(&dir).get_recent(10);
    let whitelist = whitelist_paths(&dir);
    let recycle = recycle_bin_size();
    let state = build_undo_center(&entries, &whitelist, &history, recycle);
    let last_restore_point = settings
        .extra
        .get("LastRestorePointUtc")
        .and_then(Value::as_str)
        .and_then(parse_utc_time);
    let timeline = build_timeline(&entries, &history, last_restore_point);

    let quarantine_rows: Vec<Value> = state.quarantine_entries.iter().map(entry_json).collect();
    let runs: Vec<Value> = state
        .recent_runs
        .iter()
        .map(|run| {
            json!({
                "planId": run.plan_id,
                "completedText": run.completed_text(),
                "modeText": run.mode_text(),
                "sizeText": run.size_text(),
                "displayText": run.display_text(),
                "summary": run.summary,
                "dryRun": run.dry_run,
                "bytesDeleted": run.bytes_deleted,
                "filesDeleted": run.files_deleted,
                "filesSkipped": run.files_skipped,
            })
        })
        .collect();
    let timeline_rows: Vec<Value> = timeline
        .iter()
        .map(|row| {
            json!({
                "id": row.id,
                "type": row.entry_type,
                "title": row.title,
                "detail": row.detail,
                "occurredText": format_local_minute(row.occurred_utc),
                "occurredUnix": row
                    .occurred_utc
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .and_then(|duration| i64::try_from(duration.as_secs()).ok())
                    .unwrap_or(0),
                "undoAvailable": row.undo_available,
                "actionText": row.action_text,
                "reason": row.reason,
                "canAct": row.can_act,
            })
        })
        .collect();
    let last_text = last_restore_point.map_or_else(
        || "No restore point created through FPM.".to_owned(),
        |time| {
            format!(
                "Last FPM restore point request: {}",
                format_local_minute(time)
            )
        },
    );

    json!({
        "quarantineSummary": state.quarantine_summary,
        "hasQuarantineEntries": state.has_quarantine_entries,
        "quarantine": quarantine_rows,
        "protectedPaths": state.protected_paths,
        "protectedSummary": state.protected_summary,
        "recentRuns": runs,
        "historySummary": state.history_summary,
        "recycleBinSummary": state.recycle_bin_summary,
        "statusMessage": state.status_message,
        "timeline": timeline_rows,
        "lastRestorePointText": last_text,
        "restorePointAvailable": crate::helper_bridge::available(),
    })
    .to_string()
}

/// Restores one quarantine entry. `request` is JSON `{entryId}`.
///
/// # Errors
///
/// Returns an error text for invalid request JSON.
pub fn quarantine_restore(request: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid restore request: {error}"))?;
    let entry_id = value.get("entryId").and_then(Value::as_str).unwrap_or("");
    if entry_id.trim().is_empty() {
        return Ok(json!({
            "success": false,
            "message": "No quarantine entry was selected.",
        })
        .to_string());
    }
    let service = QuarantineService::new(&data_dir());
    let result = service.restore(entry_id);
    Ok(json!({ "success": result.success, "message": result.message }).to_string())
}

/// Restores every listed quarantine entry. `request` is JSON `{entryIds: [...]}`.
///
/// # Errors
///
/// Returns an error text for invalid request JSON.
pub fn quarantine_restore_many(request: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid restore request: {error}"))?;
    let ids: Vec<String> =
        value
            .get("entryIds")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            });
    if ids.is_empty() {
        return Ok(json!({
            "success": false,
            "message": "This cleanup did not move any files to quarantine.",
        })
        .to_string());
    }
    let service = QuarantineService::new(&data_dir());
    let total = ids.len();
    let mut restored = 0_usize;
    for id in &ids {
        if service.restore(id).success {
            restored += 1;
        }
    }
    Ok(json!({
        "success": restored > 0,
        "message": restore_many_message(restored, total),
        "restored": restored,
        "total": total,
    })
    .to_string())
}

/// Requests one System Restore point through the elevated helper. Until the typed Rust helper
/// exists, the request reports that the helper is not available and changes nothing.
///
/// # Errors
///
/// Returns an error text when the settings file cannot be saved after a real success.
pub fn restore_point_create() -> Result<String, String> {
    let mut backend = crate::debloat_helper::HelperBackend::live();
    match backend.create() {
        Ok(result) if result.success => {
            let store = crate::shell::settings_store();
            let loaded = store.load();
            let mut settings = loaded.settings;
            settings.extra.insert(
                "LastRestorePointUtc".to_owned(),
                Value::String(format_utc_time(SystemTime::now())),
            );
            store.save(&settings).map_err(|error| error.to_string())?;
            Ok(json!({ "success": true, "message": result.message }).to_string())
        }
        Ok(result) => Ok(json!({ "success": false, "message": result.message }).to_string()),
        Err(message) => Ok(json!({ "success": false, "message": message }).to_string()),
    }
}
