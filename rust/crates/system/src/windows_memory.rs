// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows Memory and Boost backend built on the audited wrappers in `fpm-win` (card V10-R3-03).

use std::collections::HashMap;

use fpm_win::{CloseResult, MemoryProcessEntry};

use crate::boost_coordinator::{BoostBackend, BoostRunError};
use crate::memory::{
    MemoryReliefPlan, MemoryReliefResult, MemorySnapshot, MemoryTrimResult, ProcessMemoryItem,
    is_protected_process,
};
use crate::memory_texts::{EMPTY_PLAN_SUMMARY, relief_summary};
use crate::temp_clean::clean_safe_user_temp;

/// Reads the current physical and commit memory snapshot.
///
/// # Errors
///
/// Returns an error text when Windows refuses `GlobalMemoryStatusEx`.
pub fn read_memory_snapshot() -> Result<MemorySnapshot, String> {
    let status = fpm_win::memory_status().map_err(|error| error.to_string())?;
    Ok(from_status(status))
}

fn snapshot_or_default() -> MemorySnapshot {
    fpm_win::memory_status().map_or_else(|_| MemorySnapshot::default(), from_status)
}

fn from_status(status: fpm_win::MemoryStatus) -> MemorySnapshot {
    MemorySnapshot {
        total_physical_bytes: status.total_physical,
        available_bytes: status.available,
        load_percent: status.load_percent,
        committed_bytes: status.committed,
        commit_limit_bytes: status.commit_limit,
    }
}

fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Eligible Memory page processes, matching `MemoryDiagnosticsService.GetEligibleProcesses`.
///
/// # Errors
///
/// Returns an error text when the `ToolHelp` process snapshot cannot be read.
pub fn eligible_processes(own_pid: u32) -> Result<Vec<ProcessMemoryItem>, String> {
    let entries = fpm_win::memory_process_snapshot().map_err(|error| error.to_string())?;
    Ok(entries
        .into_iter()
        .filter(|entry| entry.process_id > 4 && entry.session_id != 0)
        .map(|entry| to_item(entry, own_pid))
        .collect())
}

fn to_item(entry: MemoryProcessEntry, own_pid: u32) -> ProcessMemoryItem {
    let protected = is_protected_process(&entry.name, entry.process_id, own_pid);
    ProcessMemoryItem {
        process_id: entry.process_id,
        process_name: entry.name,
        working_set_bytes: to_i64(entry.working_set),
        private_bytes: to_i64(entry.private_bytes),
        is_protected: protected,
        can_relieve: !protected && entry.has_main_window,
    }
}

/// Executes a confirmed relief plan, matching `MemoryDiagnosticsService.ExecuteReliefPlanAsync`.
#[must_use]
pub fn execute_relief_plan(plan: &MemoryReliefPlan, own_pid: u32) -> MemoryReliefResult {
    if plan.process_ids_to_close.is_empty() {
        return MemoryReliefResult {
            attempted: 0,
            succeeded: 0,
            failed: 0,
            estimated_bytes_freed: 0,
            closed_processes: Vec::new(),
            summary: EMPTY_PLAN_SUMMARY.to_owned(),
        };
    }
    let entries: HashMap<u32, MemoryProcessEntry> = match fpm_win::memory_process_snapshot() {
        Ok(list) => list
            .into_iter()
            .map(|entry| (entry.process_id, entry))
            .collect(),
        Err(_) => HashMap::new(),
    };
    let mut attempted = 0_u32;
    let mut succeeded = 0_u32;
    let mut failed = 0_u32;
    let mut bytes_freed = 0_i64;
    let mut closed_names = Vec::new();
    for &process_id in &plan.process_ids_to_close {
        attempted = attempted.saturating_add(1);
        let Some(entry) = entries.get(&process_id) else {
            failed = failed.saturating_add(1);
            continue;
        };
        if is_protected_process(&entry.name, process_id, own_pid) {
            failed = failed.saturating_add(1);
            continue;
        }
        let mut closed = false;
        if plan.graceful_close_first && entry.has_main_window {
            closed = matches!(
                fpm_win::request_close_process(process_id, 3_000),
                Ok(CloseResult::Closed | CloseResult::Gone)
            );
        }
        if !closed {
            closed = fpm_win::terminate_process_and_wait(process_id, 2_000);
        }
        if closed {
            succeeded = succeeded.saturating_add(1);
            bytes_freed = bytes_freed.saturating_add(to_i64(entry.working_set));
            closed_names.push(entry.name.clone());
        } else {
            failed = failed.saturating_add(1);
        }
    }
    MemoryReliefResult {
        attempted,
        succeeded,
        failed,
        estimated_bytes_freed: bytes_freed,
        closed_processes: closed_names,
        summary: relief_summary(succeeded, attempted, bytes_freed),
    }
}

/// Trims eligible process working sets, matching `MemoryOptimizer.Optimize`.
#[must_use]
pub fn optimize_memory(own_pid: u32) -> MemoryTrimResult {
    optimize_inner(own_pid, &|| false).unwrap_or_else(|_| MemoryTrimResult {
        before: snapshot_or_default(),
        after: snapshot_or_default(),
        working_sets_trimmed: 0,
    })
}

fn optimize_inner(
    own_pid: u32,
    cancelled: &dyn Fn() -> bool,
) -> Result<MemoryTrimResult, BoostRunError> {
    let before = snapshot_or_default();
    let mut trimmed = 0_u32;
    let entries = fpm_win::memory_process_snapshot().unwrap_or_default();
    for entry in entries {
        if cancelled() {
            return Err(BoostRunError::Cancelled);
        }
        if entry.process_id <= 4
            || entry.session_id == 0
            || is_protected_process(&entry.name, entry.process_id, own_pid)
        {
            continue;
        }
        if fpm_win::trim_working_set(entry.process_id) {
            trimmed = trimmed.saturating_add(1);
        }
    }
    Ok(MemoryTrimResult {
        before,
        after: snapshot_or_default(),
        working_sets_trimmed: trimmed,
    })
}

/// Real Windows Boost backend used by the shell.
pub struct WindowsBoostBackend {
    own_pid: u32,
}

impl WindowsBoostBackend {
    /// Creates a backend for the current process id.
    #[must_use]
    pub const fn new(own_pid: u32) -> Self {
        Self { own_pid }
    }
}

impl BoostBackend for WindowsBoostBackend {
    fn memory_snapshot(&mut self) -> MemorySnapshot {
        snapshot_or_default()
    }

    fn optimize(
        &mut self,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<MemoryTrimResult, BoostRunError> {
        optimize_inner(self.own_pid, cancelled)
    }

    fn clean_safe_temp_files(
        &mut self,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i64, BoostRunError> {
        if cancelled() {
            return Err(BoostRunError::Cancelled);
        }
        Ok(clean_safe_user_temp())
    }
}
