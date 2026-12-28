// SPDX-License-Identifier: GPL-3.0-or-later
//! Storage page cleanup flow (cards V10-R2-02 … V10-R2-05): read-only scan, mode chooser,
//! explicit approval through the command gate, review sheet data and typed execution through
//! the executor.
//!
//! The shell holds the last scan and at most one pending approved plan. The executor accepts
//! only `fpm_cleanup::ApprovedPlan`, which the approval parser is the only constructor of.

use std::sync::{Mutex, MutexGuard};

use fpm_cleanup::{
    ApprovalKind, ApprovedPlan, CleanupHistoryService, CleanupLog, Executor, FileCleanupLog,
    MissingElevatedHelper, NoWhitelist, QuarantinePolicy, QuarantineService, RuleCatalog,
    SafetyGuard, ScanResult, apply_mode, delete_button_text, find_mode, mode_message, scan_system,
    summarize_all,
};
use serde_json::{Value, json};

use crate::cleanup_json::{
    approved_json, clarification_json, report_json, scan_json, scan_row_json,
};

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

/// Applies one mode preset to the held scan and returns the updated rows and selection text.
///
/// `request` is JSON `{modeId}`.
///
/// # Errors
///
/// Returns a message when no scan is held, the mode is unknown or the request JSON is invalid.
pub fn cleanup_apply_mode(state: &CleanupState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid mode request: {err}"))?;
    let mode_id = request
        .get("modeId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(mode) = find_mode(Some(mode_id)).filter(|mode| mode.is_selectable) else {
        return Err("That cleanup mode is not available.".to_owned());
    };
    let mut session = state.lock()?;
    let Some(scan) = session.scan.as_mut() else {
        return Err("There is nothing to select. Scan first.".to_owned());
    };
    let ticked = apply_mode(&mode, &mut scan.items);
    let rows: Vec<Value> = scan.items.iter().map(scan_row_json).collect();
    let selection = summarize_all(&scan.items);
    Ok(json!({
        "modeId": mode.id,
        "statusMessage": mode_message(mode.label, ticked),
        "rows": rows,
        "selectionText": selection.summary_text(),
        "deleteButtonText": delete_button_text(selection.count, &selection.size_text()),
    })
    .to_string())
}

/// Applies a health-check cleanup handoff to the held scan and returns the ticked rows.
///
/// `request` is the `HealthCleanupRequest` JSON (`{stages, cards, bytes}`).
///
/// # Errors
///
/// Returns a message when no scan is held, the request JSON is invalid or the lock fails.
pub fn cleanup_apply_health_request(state: &CleanupState, request: &str) -> Result<String, String> {
    let request: fpm_cleanup::HealthCleanupRequest = serde_json::from_str(request)
        .map_err(|err| format!("Invalid health cleanup request: {err}"))?;
    let mut session = state.lock()?;
    let Some(scan) = session.scan.as_mut() else {
        return Err("There is nothing to select. Scan first.".to_owned());
    };
    let ticked = fpm_cleanup::health_apply_request(&request, &mut scan.items);
    let rows: Vec<Value> = scan.items.iter().map(scan_row_json).collect();
    let selection = summarize_all(&scan.items);
    Ok(json!({
        "statusMessage": format!("Health check selection applied: {ticked} row(s) ticked."),
        "rows": rows,
        "selectionText": selection.summary_text(),
        "deleteButtonText": delete_button_text(selection.count, &selection.size_text()),
    })
    .to_string())
}

/// Applies an Agents cache handoff to the held scan and returns the ticked rows.
///
/// `request` is JSON `{RuleId, Application, CachePath}` from the Agents page. Only rows whose
/// rule id matches are ticked; approval and execution still run through the normal cleanup gate.
///
/// # Errors
///
/// Returns a message when no scan is held, the request JSON is invalid or the lock fails.
pub fn cleanup_apply_agent_request(state: &CleanupState, request: &str) -> Result<String, String> {
    let request: Value = serde_json::from_str(request)
        .map_err(|err| format!("Invalid agent cleanup request: {err}"))?;
    let rule_id = request
        .get("ruleId")
        .or_else(|| request.get("RuleId"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut session = state.lock()?;
    let Some(scan) = session.scan.as_mut() else {
        return Err("There is nothing to select. Scan first.".to_owned());
    };
    let mut ticked = 0_usize;
    for row in &mut scan.items {
        let matches = !rule_id.is_empty() && row.rule.id.eq_ignore_ascii_case(rule_id);
        row.is_selected = matches;
        if matches {
            ticked += 1;
        }
    }
    let rows: Vec<Value> = scan.items.iter().map(scan_row_json).collect();
    let selection = summarize_all(&scan.items);
    Ok(json!({
        "statusMessage": format!("Agent cache selection applied: {ticked} row(s) ticked."),
        "rows": rows,
        "selectionText": selection.summary_text(),
        "deleteButtonText": delete_button_text(selection.count, &selection.size_text()),
    })
    .to_string())
}

/// Summarizes the ticked rows for the sticky bar without changing the scan.
///
/// `request` is JSON `{selectedNumbers}`.
///
/// # Errors
///
/// Returns a message when no scan is held or the request JSON is invalid.
pub fn cleanup_selection(state: &CleanupState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid selection request: {err}"))?;
    let selected: Vec<usize> = match request.get("selectedNumbers").and_then(Value::as_array) {
        Some(numbers) => numbers
            .iter()
            .filter_map(Value::as_u64)
            .filter_map(|value| usize::try_from(value).ok())
            .collect(),
        None => Vec::new(),
    };
    let mut session = state.lock()?;
    let Some(scan) = session.scan.as_mut() else {
        return Err("There is nothing to select. Scan first.".to_owned());
    };
    for row in &mut scan.items {
        row.is_selected = selected.contains(&row.number);
    }
    let selection = summarize_all(&scan.items);
    Ok(json!({
        "selectionText": selection.summary_text(),
        "deleteButtonText": delete_button_text(selection.count, &selection.size_text()),
    })
    .to_string())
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
        return Ok(clarification_json(
            "There is nothing to approve. Scan first.",
        ));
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
    let payload = report_json(&report);
    if !dry_run
        && !report.expired
        && let Ok(value) = serde_json::from_str::<Value>(&payload)
    {
        let freed = value["freedText"].as_str().unwrap_or("0 B");
        let skipped = value["skippedText"].as_str().unwrap_or("");
        let message = format!("{freed} reclaimed · {skipped}. Open the report for details.");
        let _ = crate::notifications_page::push_notification(
            fpm_system::NotificationKind::Cleanup,
            "Deep cleanup finished",
            &message,
        );
    }
    Ok(payload)
}

/// Known selectable mode ids, used by tests to prove the page list stays in sync.
#[cfg(test)]
#[must_use]
pub fn selectable_mode_ids() -> Vec<&'static str> {
    fpm_cleanup::modes()
        .into_iter()
        .filter(|mode| mode.is_selectable)
        .map(|mode| mode.id)
        .collect()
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

    #[test]
    fn selectable_modes_match_the_deep_cleanup_chooser() {
        assert_eq!(
            super::selectable_mode_ids(),
            vec!["one-click", "developer", "browsers", "windows", "custom"]
        );
    }

    #[test]
    fn apply_mode_before_scan_is_refused() {
        let state = CleanupState::default();
        let error =
            super::cleanup_apply_mode(&state, r#"{"modeId":"one-click"}"#).expect_err("refused");
        assert!(error.contains("Scan first"));
    }
}
