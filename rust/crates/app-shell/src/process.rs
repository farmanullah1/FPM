// SPDX-License-Identifier: GPL-3.0-or-later
//! Process page shell commands (card V10-R3-01): live process refresh, search/sort, graceful
//! close request and the explicit confirmed End Task. Protected processes are refused by
//! `fpm-system` before any action; no fake rows are shown.

use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(not(windows))]
use fpm_system::ProcessBackend;
use fpm_system::{
    ProcessInfo, ProcessManager, background, filter_and_sort, footprint_text, foreground, suggested,
};
use serde_json::{Value, json};

#[cfg(not(windows))]
struct UnavailableBackend;

#[cfg(not(windows))]
impl ProcessBackend for UnavailableBackend {
    fn snapshot(&mut self) -> Result<Vec<fpm_system::ProcessSample>, String> {
        Err("Unavailable: the process list is only available on Windows.".to_owned())
    }

    fn request_close(
        &mut self,
        _process_id: u32,
        _wait_ms: u32,
    ) -> Result<fpm_system::CloseOutcome, String> {
        Err("Unavailable: closing processes is only available on Windows.".to_owned())
    }

    fn terminate(&mut self, _process_id: u32) -> fpm_system::TerminateOutcome {
        fpm_system::TerminateOutcome::Other(
            "Unavailable: ending processes is only available on Windows.".to_owned(),
        )
    }
}

#[cfg(windows)]
type Backend = fpm_system::WindowsProcessBackend;
#[cfg(not(windows))]
type Backend = UnavailableBackend;

struct Session {
    manager: ProcessManager<Backend>,
    foreground: Vec<ProcessInfo>,
    background: Vec<ProcessInfo>,
    pending: Option<(u32, String)>,
}

/// Shell state shared by the Process page commands.
pub struct ProcessState {
    inner: Mutex<Session>,
}

impl Default for ProcessState {
    fn default() -> Self {
        #[cfg(windows)]
        let backend = fpm_system::WindowsProcessBackend;
        #[cfg(not(windows))]
        let backend = UnavailableBackend;
        Self {
            inner: Mutex::new(Session {
                manager: ProcessManager::new(backend, std::process::id(), "FPM".to_owned()),
                foreground: Vec::new(),
                background: Vec::new(),
                pending: None,
            }),
        }
    }
}

impl ProcessState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The process state is unavailable. Restart the app.".to_owned())
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

fn processors() -> u32 {
    std::thread::available_parallelism()
        .ok()
        .and_then(|count| u32::try_from(count.get()).ok())
        .unwrap_or(1)
}

fn row_json(row: &ProcessInfo) -> Value {
    json!({
        "processId": row.process_id,
        "name": row.name,
        "pidText": row.pid_text(),
        "memoryLine": row.memory_line(),
        "cpuText": row.cpu_text(),
        "memoryText": row.memory_text(),
        "isSystem": row.is_system
    })
}

fn rows_json(rows: &[ProcessInfo]) -> Vec<Value> {
    rows.iter().map(row_json).collect()
}

fn list_json(apps: &[ProcessInfo], background_rows: &[ProcessInfo], summary: &str) -> Value {
    json!({
        "summary": summary,
        "apps": rows_json(apps),
        "suggested": rows_json(&suggested(apps)),
        "background": rows_json(background_rows)
    })
}

/// Reads all processes and returns the Apps, suggested and Background lists.
///
/// # Errors
///
/// Returns a message when the process snapshot cannot be read.
pub fn process_refresh(state: &ProcessState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.pending = None;
    let rows = session.manager.refresh(now_ms(), processors())?;
    session.foreground = foreground(&rows);
    session.background = background(&rows);
    let summary = footprint_text(&session.foreground);
    Ok(list_json(&session.foreground, &session.background, &summary).to_string())
}

/// Applies search and sort to the held process lists without reading the process table again.
///
/// `request` is JSON `{search, sort}` where sort is `Memory`, `CPU` or `Name`.
///
/// # Errors
///
/// Returns a message when the request JSON is invalid or no refresh has run yet.
pub fn process_query(state: &ProcessState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid process query: {err}"))?;
    let search = request.get("search").and_then(Value::as_str);
    let sort = request.get("sort").and_then(Value::as_str);
    let session = state.lock()?;
    if session.foreground.is_empty() && session.background.is_empty() {
        return Err("Refresh the process list first.".to_owned());
    }
    let apps = filter_and_sort(&session.foreground, search, sort);
    let background_rows = filter_and_sort(&session.background, search, sort);
    let summary = footprint_text(&session.foreground);
    Ok(list_json(&apps, &background_rows, &summary).to_string())
}

/// First End step: asks the app to close and waits. When it is still running (or has no window),
/// the response asks the page for the explicit second confirm.
///
/// `request` is JSON `{processId}`.
///
/// # Errors
///
/// Returns a message when the request JSON is invalid or the refusal/backend error text.
pub fn process_end(state: &ProcessState, request: &str) -> Result<String, String> {
    let pid = pid_from(request)?;
    let mut session = state.lock()?;
    session.pending = None;
    match session.manager.request_close(pid, 5_000) {
        Ok(outcome) => {
            if outcome.needs_confirm {
                let name = session
                    .foreground
                    .iter()
                    .chain(session.background.iter())
                    .find(|row| row.process_id == pid)
                    .map_or_else(|| format!("PID {pid}"), |row| row.name.clone());
                session.pending = Some((pid, name.clone()));
                Ok(json!({
                    "success": false,
                    "message": outcome.message,
                    "needsConfirm": true,
                    "processId": pid,
                    "name": name,
                    "prompt": fpm_system::end_prompt(&name)
                })
                .to_string())
            } else {
                if outcome.success {
                    remove_row(&mut session.foreground, pid);
                    remove_row(&mut session.background, pid);
                }
                Ok(json!({
                    "success": outcome.success,
                    "message": outcome.message,
                    "needsConfirm": false
                })
                .to_string())
            }
        }
        Err(message) => Ok(json!({
            "success": false,
            "message": message,
            "needsConfirm": false
        })
        .to_string()),
    }
}

/// Second End step: terminates the process after the explicit confirm.
///
/// `request` is JSON `{processId}`.
///
/// # Errors
///
/// Returns a message when the request JSON is invalid or the refusal/backend error text.
pub fn process_confirm(state: &ProcessState, request: &str) -> Result<String, String> {
    let pid = pid_from(request)?;
    let mut session = state.lock()?;
    let Some((pending_pid, _)) = session.pending.take() else {
        return Err("No End task is waiting for confirmation.".to_owned());
    };
    if pending_pid != pid {
        return Err("No End task is waiting for confirmation.".to_owned());
    }
    match session.manager.confirm_end(pid) {
        Ok(outcome) => {
            if outcome.success {
                remove_row(&mut session.foreground, pid);
                remove_row(&mut session.background, pid);
            }
            Ok(json!({
                "success": outcome.success,
                "message": outcome.message
            })
            .to_string())
        }
        Err(message) => Ok(json!({
            "success": false,
            "message": message
        })
        .to_string()),
    }
}

/// Clears the waiting End task after the user keeps the app running.
pub fn process_cancel(state: &ProcessState) -> Result<String, String> {
    state.lock()?.pending = None;
    Ok(json!({ "message": fpm_system::CANCEL_STATUS }).to_string())
}

fn remove_row(rows: &mut Vec<ProcessInfo>, pid: u32) {
    rows.retain(|row| row.process_id != pid);
}

fn pid_from(request: &str) -> Result<u32, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid process request: {err}"))?;
    let pid = request
        .get("processId")
        .and_then(Value::as_u64)
        .ok_or_else(|| "No process id was given.".to_owned())?;
    u32::try_from(pid).map_err(|_| "The process id is out of range.".to_owned())
}

#[cfg(test)]
mod tests {
    use fpm_system::ProcessInfo;

    #[test]
    fn list_payload_carries_rows_and_suggested_subset() {
        let rows: Vec<ProcessInfo> = (1..=10)
            .map(|index| {
                ProcessInfo::new(
                    index,
                    format!("app{index}"),
                    0.0,
                    i64::from(index) * 100,
                    false,
                    true,
                )
            })
            .collect();
        let apps = fpm_system::foreground(&rows);
        let payload = super::list_json(&apps, &[], &fpm_system::footprint_text(&apps));
        assert_eq!(payload["apps"].as_array().expect("apps").len(), 10);
        assert_eq!(payload["suggested"].as_array().expect("suggested").len(), 8);
        assert_eq!(payload["suggested"][0]["name"], "app10");
        assert_eq!(payload["suggested"][0]["pidText"], "PID 10");
        assert_eq!(payload["summary"], "10 apps · 5.37 KB in use");
    }

    #[test]
    fn cancel_after_no_end_task_is_allowed() {
        let state = super::ProcessState::default();
        let payload = super::process_cancel(&state).expect("cancel");
        assert!(payload.contains("The app was left running."));
    }

    #[test]
    fn confirm_without_a_pending_task_is_refused() {
        let state = super::ProcessState::default();
        let error = super::process_confirm(&state, r#"{"processId":7}"#).expect_err("refused");
        assert!(error.contains("No End task"));
    }
}
