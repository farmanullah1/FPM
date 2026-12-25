// SPDX-License-Identifier: GPL-3.0-or-later
//! Storage page cleanup flow (cards V10-R2-02, V10-R2-03): read-only scan, explicit approval
//! through the command gate, review sheet data and typed execution through the executor.
//!
//! The shell holds the last scan and at most one pending approved plan. The executor accepts
//! only `fpm_cleanup::ApprovedPlan`, which the approval parser is the only constructor of.

use std::sync::{Mutex, MutexGuard};

use fpm_cleanup::{
    ApprovalKind, ApprovedPlan, CleanupHistoryService, CleanupItemResult, CleanupLog,
    CleanupReport, Executor, FileCleanupLog, MissingElevatedHelper, NoWhitelist, QuarantinePolicy,
    QuarantineService, RuleCatalog, SafetyGuard, ScanResult, scan_system,
};
use serde_json::{Value, json};

#[cfg(not(windows))]
use fpm_cleanup::{NoFreeSpaceProbe, NoProcessProbe, NoRecycleBinControl};
#[cfg(windows)]
use fpm_cleanup::{WindowsFreeSpaceProbe, WindowsProcessProbe, WindowsRecycleBinControl};

#[derive(Default)]
struct PendingPlan {
    plan: Option<ApprovedPlan>,
}

#[derive(Default)]
struct Session {
    scan: Option<ScanResult>,
    pending: Option<PendingPlan>,
}

/// Shell state shared by the cleanup commands: last scan and the one pending approval.
#[derive(Default)]
pub struct CleanupState {
    inner: Mutex<Session>,
}

impl CleanupState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The cleanup state is unavailable. Restart the app.".to_owned())
    }
}

/// Runs one read-only cleanup scan, remembers it for approval, and returns the page payload.
///
/// # Errors
///
/// Returns an `Unavailable` message when the bundled rule data cannot be loaded against this
/// machine. A failed scan is never shown as an empty result.
pub fn cleanup_scan(state: &CleanupState) -> Result<String, String> {
    let catalog = RuleCatalog::from_environment().map_err(|err| format!("Unavailable: {err}"))?;
    let result = scan_system(&catalog, &NoWhitelist);
    let payload = scan_json(&result);
    let mut session = state.lock()?;
    session.pending = None;
    session.scan = Some(result);
    Ok(payload)
}

/// Parses an approval command against the last scan and remembers the approved plan.
///
/// `request` is JSON `{command, selectedNumbers}` where optional `selectedNumbers` replaces the
/// ticked rows before the command is parsed, so the checkbox path and the command path share
/// one gate.
///
/// # Errors
///
/// Returns a message when no scan is held, the request JSON is invalid or the state lock fails.
pub fn cleanup_approve(state: &CleanupState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid approval request: {err}"))?;
    let command = request
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    let mut session = state.lock()?;
    let Some(scan) = session.scan.as_mut() else {
        return Ok(json!({
            "kind": "Clarification",
            "message": "There is nothing to approve. Scan first.",
        })
        .to_string());
    };
    if let Some(numbers) = request.get("selectedNumbers").and_then(Value::as_array) {
        let selected: Vec<usize> = numbers
            .iter()
            .filter_map(Value::as_u64)
            .filter_map(|value| usize::try_from(value).ok())
            .collect();
        for row in &mut scan.items {
            row.is_selected = selected.contains(&row.number);
        }
    }

    let result = fpm_cleanup::parse_approval(&command, &scan.items);
    match result.kind {
        ApprovalKind::Approved => {
            let Some(plan) = result.plan else {
                return Ok(clarification_json(&result.message));
            };
            let payload = approved_json(&plan, &result.message);
            session.pending = Some(PendingPlan { plan: Some(plan) });
            Ok(payload)
        }
        ApprovalKind::Clarification => {
            session.pending = None;
            Ok(clarification_json(&result.message))
        }
    }
}

/// Executes the pending approved plan as a dry run or for real.
///
/// `request` is JSON `{planId, dryRun}`. The plan is consumed, so a second call with the same id
/// is refused. Expired approvals are refused by the executor itself.
///
/// # Errors
///
/// Returns a message when the request is invalid, the approval is gone, or the safety guard
/// cannot load.
pub fn cleanup_execute(state: &CleanupState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid execute request: {err}"))?;
    let plan_id = request
        .get("planId")
        .and_then(Value::as_str)
        .ok_or_else(|| "No approved plan was named.".to_owned())?;
    let dry_run = request
        .get("dryRun")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let quarantine_requested = request
        .get("quarantine")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let plan = {
        let mut session = state.lock()?;
        let Some(pending) = session.pending.as_mut() else {
            return Err("The approval is no longer valid. Scan and approve again.".to_owned());
        };
        if pending
            .plan
            .as_ref()
            .is_none_or(|plan| plan.plan().plan_id != plan_id)
        {
            return Err("The approval is no longer valid. Scan and approve again.".to_owned());
        }
        pending.plan.take()
    };
    let Some(plan) = plan else {
        return Err("The approval is no longer valid. Scan and approve again.".to_owned());
    };

    let store = crate::shell::settings_store();
    let settings = store.load().settings;
    let data_dir = store.data_dir();
    let guard = SafetyGuard::new(NoWhitelist).map_err(|err| format!("Unavailable: {err}"))?;
    let log_folder = fpm_cleanup::log_folder(&data_dir);
    let mut log = FileCleanupLog::new(log_folder);
    #[cfg(windows)]
    let (recycle, processes, free_space) = (
        WindowsRecycleBinControl,
        WindowsProcessProbe,
        WindowsFreeSpaceProbe,
    );
    #[cfg(not(windows))]
    let (recycle, processes, free_space) = (NoRecycleBinControl, NoProcessProbe, NoFreeSpaceProbe);
    let elevation = MissingElevatedHelper;
    let mut executor = Executor::new(
        &guard,
        &mut log,
        &recycle,
        &processes,
        &free_space,
        &elevation,
    );
    let report = if quarantine_requested {
        let service = QuarantineService::new(&data_dir);
        let policy = QuarantinePolicy {
            retention_days: u32::try_from(settings.quarantine_retention_days.max(0))
                .unwrap_or(u32::MAX),
            max_bytes: u64::try_from(settings.quarantine_max_bytes.max(0)).unwrap_or(u64::MAX),
        };
        executor.execute_with_quarantine(&plan, dry_run, &service, policy)
    } else {
        executor.execute(&plan, dry_run)
    };
    log.write_line("SHELL_EXECUTE_DONE");
    if !report.expired {
        let _ = CleanupHistoryService::with_data_dir(&data_dir).add(&report);
    }
    Ok(report_json(&report))
}

fn clarification_json(message: &str) -> String {
    json!({ "kind": "Clarification", "message": message }).to_string()
}

fn approved_json(plan: &ApprovedPlan, message: &str) -> String {
    let plan = plan.plan();
    let items: Vec<Value> = plan
        .items
        .iter()
        .map(|item| {
            json!({
                "number": item.number,
                "ruleId": item.rule_id,
                "title": item.name,
                "category": item.category,
                "roots": item.roots,
                "pathText": if item.roots.is_empty() { "Recycle Bin".to_owned() } else { item.roots.join(" | ") },
                "bytes": item.bytes,
                "sizeText": fpm_cleanup::format_bytes(i64::try_from(item.bytes).unwrap_or(i64::MAX)),
                "tier": serde_json::to_value(item.tier).unwrap_or(Value::Null),
                "action": serde_json::to_value(item.action).unwrap_or(Value::Null),
                "actionText": match item.action {
                    fpm_cleanup::Action::EmptyRecycleBin => "Empty the Recycle Bin",
                    fpm_cleanup::Action::DeleteContents => "Delete old files inside the folders",
                },
            })
        })
        .collect();
    json!({
        "kind": "Approved",
        "message": message,
        "planId": plan.plan_id,
        "items": items,
        "totalBytes": plan.total_bytes(),
        "totalText": plan.total_text(),
    })
    .to_string()
}

fn scan_json(result: &ScanResult) -> String {
    let rows: Vec<Value> = result.items.iter().map(scan_row_json).collect();
    json!({
        "rows": rows,
        "notes": result.notes,
        "totalText": result.total_text(),
        "selectedBytes": result.selected_bytes(),
        "selectableCount": result.selectable_count(),
        "itemCount": result.items.len(),
    })
    .to_string()
}

fn scan_row_json(row: &fpm_cleanup::ScanCandidate) -> Value {
    json!({
        "number": row.number,
        "ruleId": row.rule.id,
        "title": row.title(),
        "category": row.rule.category,
        "application": row.rule.application,
        "tierText": row.tier_text(),
        "confidenceText": row.confidence_text(),
        "isOptIn": row.is_opt_in(),
        "isCaution": row.is_caution(),
        "sizeText": row.size_text(),
        "detailText": row.detail_text(),
        "pathText": row.path_text(),
        "safetyText": row.safety_text(),
        "rebuildText": row.rebuild_text(),
        "isSelected": row.is_selected,
        "isRunning": row.is_running,
        "bytes": row.bytes,
        "fileCount": row.file_count,
        "folderCount": row.folder_count,
    })
}

fn report_json(report: &CleanupReport) -> String {
    let items: Vec<Value> = report.items.iter().map(result_row_json).collect();
    let quarantine: Vec<Value> = report
        .quarantine_entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "name": entry.name(),
                "originalPath": entry.original_path,
                "sizeText": entry.size_text(),
                "detailText": entry.detail_text(),
            })
        })
        .collect();
    json!({
        "planId": report.plan_id,
        "summary": report.summary,
        "dryRun": report.dry_run,
        "expired": report.expired,
        "estimatedBytes": report.estimated_bytes,
        "bytesDeleted": report.bytes_deleted,
        "filesDeleted": report.files_deleted,
        "bytesQuarantined": report.bytes_quarantined,
        "filesQuarantined": report.files_quarantined,
        "filesSkipped": report.files_skipped,
        "measuredFreedBytes": report.measured_freed_bytes(),
        "hasMeasuredFreeSpace": report.has_measured_free_space(),
        "driveChanges": report.drive_changes,
        "quarantineEntries": quarantine,
        "canUndoQuarantine": !report.quarantine_entries.is_empty(),
        "items": items,
    })
    .to_string()
}

fn result_row_json(row: &CleanupItemResult) -> Value {
    json!({
        "number": row.number,
        "title": row.name,
        "pathText": row.path_text,
        "outcomeText": row.outcome_text(),
        "message": row.message,
        "bytesDeleted": row.bytes_deleted,
        "filesDeleted": row.files_deleted,
        "filesSkipped": row.files_skipped,
        "bytesRemaining": row.bytes_remaining,
        "sizeText": fpm_cleanup::format_bytes(i64::try_from(row.bytes_deleted).unwrap_or(i64::MAX)),
    })
}

#[cfg(test)]
mod tests {
    use super::CleanupState;

    #[test]
    fn approve_before_any_scan_is_a_clarification() {
        let state = CleanupState::default();
        let payload = super::cleanup_approve(&state, r#"{"command":"proceed"}"#).expect("approve");
        let value: serde_json::Value = serde_json::from_str(&payload).expect("json");
        assert_eq!(value["kind"], "Clarification");
        assert_eq!(value["message"], "There is nothing to approve. Scan first.");
    }

    #[test]
    fn execute_without_an_approval_is_refused() {
        let state = CleanupState::default();
        let error =
            super::cleanup_execute(&state, r#"{"planId":"x","dryRun":true}"#).expect_err("refused");
        assert!(error.contains("no longer valid"));
    }
}
