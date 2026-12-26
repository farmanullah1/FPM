// SPDX-License-Identifier: GPL-3.0-or-later
//! Memory page shell commands (card V10-R3-03): real memory snapshot and process rows, safe
//! selection, the explicit close confirmation and the measured relief report. Protected processes
//! are refused by `fpm-system` before any action; no fake rows are shown.

use std::sync::{Mutex, MutexGuard};

use fpm_system::{
    CLEAR_LABEL, CLOSE_SELECTED_LABEL, CONFIRM_TITLE, MemoryPage, MemoryReliefPlan, MemorySnapshot,
    PAGE_SUBTITLE, PAGE_TITLE, PRESSURE_LABEL, PRIVATE_BYTES_TOOLTIP, PROTECTED_NOTE,
    REFRESH_LABEL, RELIEF_HEADING, RELIEF_SUBTITLE, SELECT_SAFE_LABEL, SYSTEM_MEMORY_HEADING,
    WORKING_SET_TOOLTIP, relief_confirm_message,
};
use serde_json::{Value, json};

struct Session {
    page: MemoryPage,
    pending: Option<MemoryReliefPlan>,
}

/// Shell state shared by the Memory page commands.
pub struct MemoryState {
    inner: Mutex<Session>,
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                page: MemoryPage::new(),
                pending: None,
            }),
        }
    }
}

impl MemoryState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The memory state is unavailable. Restart the app.".to_owned())
    }
}

fn read_snapshot() -> Result<MemorySnapshot, String> {
    #[cfg(windows)]
    {
        fpm_system::read_memory_snapshot()
    }
    #[cfg(not(windows))]
    {
        Err("Unavailable: memory diagnostics are only available on Windows.".to_owned())
    }
}

fn read_processes() -> Result<Vec<fpm_system::ProcessMemoryItem>, String> {
    #[cfg(windows)]
    {
        fpm_system::eligible_processes(std::process::id())
    }
    #[cfg(not(windows))]
    {
        Err("Unavailable: the process memory list is only available on Windows.".to_owned())
    }
}

fn execute_plan(plan: &MemoryReliefPlan) -> fpm_system::MemoryReliefResult {
    #[cfg(windows)]
    {
        fpm_system::execute_relief_plan(plan, std::process::id())
    }
    #[cfg(not(windows))]
    {
        let _ = plan;
        fpm_system::MemoryReliefResult {
            attempted: 0,
            succeeded: 0,
            failed: 0,
            estimated_bytes_freed: 0,
            closed_processes: Vec::new(),
            summary: "Unavailable: closing applications is only available on Windows.".to_owned(),
        }
    }
}

fn rows_json(page: &MemoryPage) -> Vec<Value> {
    page.rows()
        .iter()
        .map(|row| {
            json!({
                "processId": row.item.process_id,
                "processName": row.item.process_name,
                "pidText": format!("PID {}", row.item.process_id),
                "workingSetText": row.working_set_text(),
                "privateBytesText": row.private_bytes_text(),
                "isProtected": row.item.is_protected,
                "canRelieve": row.item.can_relieve,
                "selected": row.selected
            })
        })
        .collect()
}

fn payload_value(session: &Session, notice: &str) -> Value {
    let page = &session.page;
    json!({
        "title": PAGE_TITLE,
        "subtitle": PAGE_SUBTITLE,
        "totalPhysicalText": page.total_physical_text,
        "availablePhysicalText": page.available_physical_text,
        "commitChargeText": page.commit_charge_text,
        "loadPercent": page.load_percent,
        "pressureText": page.pressure_text,
        "pressureDescription": page.pressure_description,
        "statusMessage": page.status_message,
        "reliefReportText": page.relief_report_text,
        "hasReliefReport": page.has_relief_report,
        "isBusy": page.is_busy,
        "rows": rows_json(page),
        "labels": {
            "refresh": REFRESH_LABEL,
            "systemMemory": SYSTEM_MEMORY_HEADING,
            "pressure": PRESSURE_LABEL,
            "relief": RELIEF_HEADING,
            "reliefSubtitle": RELIEF_SUBTITLE,
            "selectSafe": SELECT_SAFE_LABEL,
            "clear": CLEAR_LABEL,
            "closeSelected": CLOSE_SELECTED_LABEL,
            "workingSetTooltip": WORKING_SET_TOOLTIP,
            "privateBytesTooltip": PRIVATE_BYTES_TOOLTIP,
            "protectedNote": PROTECTED_NOTE
        },
        "notice": notice
    })
}

fn payload(session: &Session, notice: &str) -> String {
    payload_value(session, notice).to_string()
}

fn reload(session: &mut Session) {
    match (read_snapshot(), read_processes()) {
        (Ok(snapshot), Ok(items)) => session.page.refresh(&snapshot, &items),
        _ => session.page.refresh_failed(),
    }
}

/// Reads the memory snapshot and the eligible process list, matching `MemoryViewModel.RefreshAsync`.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn memory_refresh(state: &MemoryState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.pending = None;
    reload(&mut session);
    Ok(payload(&session, ""))
}

/// Selects all safe rows, clears the selection or toggles one row.
///
/// `request` is JSON `{action: "safe" | "clear" | "toggle", processId?, selected?}`.
///
/// # Errors
///
/// Returns a message for invalid request JSON or an unknown action.
pub fn memory_select(state: &MemoryState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid memory request: {err}"))?;
    let action = request
        .get("action")
        .and_then(Value::as_str)
        .ok_or_else(|| "No memory selection action was given.".to_owned())?;
    let mut session = state.lock()?;
    match action {
        "safe" => session.page.select_all_safe(),
        "clear" => session.page.deselect_all(),
        "toggle" => {
            let pid = request
                .get("processId")
                .and_then(Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| "No process id was given.".to_owned())?;
            let selected = request
                .get("selected")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            session.page.set_selected(pid, selected);
        }
        _ => return Err(format!("Unknown memory selection action {action}.")),
    }
    Ok(payload(&session, ""))
}

/// Builds the relief plan for the ticked rows and asks for confirmation, matching
/// `RelieveSelectedAsync` before the confirm dialog.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn memory_close_selected(state: &MemoryState) -> Result<String, String> {
    let mut session = state.lock()?;
    let names = session.page.selected_names();
    let Some(plan) = session.page.plan_relief() else {
        return Ok(json!({
            "needsConfirm": false,
            "payload": payload_value(&session, "")
        })
        .to_string());
    };
    let confirm = json!({
        "title": CONFIRM_TITLE,
        "message": relief_confirm_message(&names)
    });
    session.pending = Some(plan);
    Ok(json!({
        "needsConfirm": true,
        "confirm": confirm,
        "payload": payload_value(&session, "")
    })
    .to_string())
}

/// Executes the confirmed relief plan: graceful close first, terminate only as the fallback.
///
/// # Errors
///
/// Returns a message when the state lock fails or no plan is waiting for confirmation.
pub fn memory_confirm(state: &MemoryState) -> Result<String, String> {
    let mut session = state.lock()?;
    let Some(plan) = session.pending.take() else {
        return Err("No memory relief is waiting for confirmation.".to_owned());
    };
    let before = read_snapshot().unwrap_or_default();
    session.page.begin_relief();
    let result = execute_plan(&plan);
    let after = read_snapshot().unwrap_or_default();
    session
        .page
        .finish_relief(result.succeeded, &before, &after);
    reload(&mut session);
    Ok(json!({
        "success": true,
        "reportText": session.page.relief_report_text,
        "summary": result.summary,
        "payload": payload_value(&session, "")
    })
    .to_string())
}

/// Cancels the pending relief plan and leaves the selection as it was.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn memory_cancel(state: &MemoryState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.pending = None;
    Ok(payload(
        &session,
        "The selected applications were not closed.",
    ))
}

#[cfg(test)]
mod tests {
    use super::{MemoryState, memory_cancel, memory_confirm, memory_select};

    #[test]
    fn select_action_requires_a_known_name() {
        let state = MemoryState::default();
        let error =
            memory_select(&state, r#"{"action":"nope"}"#).expect_err("unknown action is refused");
        assert!(error.contains("Unknown memory selection action"));
    }

    #[test]
    fn confirm_without_a_pending_plan_is_refused() {
        let state = MemoryState::default();
        let error = memory_confirm(&state).expect_err("refused");
        assert!(error.contains("No memory relief is waiting"));
    }

    #[test]
    fn cancel_after_no_plan_is_reported() {
        let state = MemoryState::default();
        let payload = memory_cancel(&state).expect("cancel");
        assert!(payload.contains("The selected applications were not closed."));
    }
}
