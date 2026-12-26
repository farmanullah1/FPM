// SPDX-License-Identifier: GPL-3.0-or-later
//! Memory diagnostics and relief logic ported from C# `MemoryViewModel`,
//! `MemoryDiagnosticsService`, `MemoryOptimizer` and the Memory page texts (card V10-R3-03).
//! The Win32 calls live in `fpm-win`; this module holds the pure rules and page state.

use fpm_core::{AppInfo, format_bytes, format_delta};

use crate::memory_texts::{
    COMPLETED_STATUS, DEFAULT_PRESSURE_DESCRIPTION, HEALTHY_DESCRIPTION, HIGH_DESCRIPTION,
    MODERATE_DESCRIPTION, NONE_STATUS, REFRESH_FAILED_STATUS, relief_report_text,
};

/// Memory pressure buckets, matching C# `MemoryPressureLevel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressureLevel {
    /// Load below 70 percent.
    Healthy,
    /// Load from 70 to 84 percent.
    Moderate,
    /// Load of 85 percent or more.
    High,
}

impl MemoryPressureLevel {
    /// Text shown on the page, matching `MemoryViewModel.ApplySnapshot`.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::High => "High Pressure",
            Self::Moderate => "Moderate Pressure",
            Self::Healthy => "Healthy",
        }
    }

    /// Description shown under the pressure text.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::High => HIGH_DESCRIPTION,
            Self::Moderate => MODERATE_DESCRIPTION,
            Self::Healthy => HEALTHY_DESCRIPTION,
        }
    }
}

/// Pressure bucket for a Windows load percentage (`>= 85` high, `>= 70` moderate).
#[must_use]
pub const fn pressure_for_load(load_percent: u32) -> MemoryPressureLevel {
    if load_percent >= 85 {
        MemoryPressureLevel::High
    } else if load_percent >= 70 {
        MemoryPressureLevel::Moderate
    } else {
        MemoryPressureLevel::Healthy
    }
}

/// Physical and commit memory snapshot, matching C# `MemorySnapshot` and
/// `ExtendedMemorySnapshot` fields used by Memory and Boost.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemorySnapshot {
    /// Installed physical memory in bytes.
    pub total_physical_bytes: u64,
    /// Available physical memory in bytes.
    pub available_bytes: u64,
    /// Memory load percentage (`0..=100`).
    pub load_percent: u32,
    /// Committed bytes.
    pub committed_bytes: u64,
    /// Commit limit in bytes.
    pub commit_limit_bytes: u64,
}

/// One process on the Memory page, matching C# `ProcessMemoryItem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessMemoryItem {
    /// Process id.
    pub process_id: u32,
    /// Process name without `.exe`.
    pub process_name: String,
    /// Working set in bytes.
    pub working_set_bytes: i64,
    /// Private committed bytes.
    pub private_bytes: i64,
    /// True for protected processes and FPM itself.
    pub is_protected: bool,
    /// True when the process is not protected and owns a window.
    pub can_relieve: bool,
}

/// Outcome of one working-set trim, matching C# `MemoryTrimResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryTrimResult {
    /// Snapshot taken before trimming.
    pub before: MemorySnapshot,
    /// Snapshot taken after trimming.
    pub after: MemorySnapshot,
    /// Processes whose working-set trim request succeeded.
    pub working_sets_trimmed: u32,
}

impl MemoryTrimResult {
    /// Signed change in available physical memory, matching `AvailableDeltaBytes`.
    #[must_use]
    pub fn available_delta_bytes(&self) -> i64 {
        delta_bytes(self.before.available_bytes, self.after.available_bytes)
    }

    /// Signed delta text, e.g. `+4 GB`, matching `AvailableDeltaText`.
    #[must_use]
    pub fn available_delta_text(&self) -> String {
        format_delta(self.available_delta_bytes())
    }
}

/// Relief plan matching C# `MemoryReliefPlan`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryReliefPlan {
    /// Process ids selected for relief.
    pub process_ids_to_close: Vec<u32>,
    /// Ask windows to close before terminating.
    pub graceful_close_first: bool,
}

/// Relief result matching C# `MemoryReliefResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryReliefResult {
    /// Processes the plan tried to close.
    pub attempted: u32,
    /// Processes that exited.
    pub succeeded: u32,
    /// Processes that could not be closed.
    pub failed: u32,
    /// Sum of working sets of closed processes.
    pub estimated_bytes_freed: i64,
    /// Names of the processes that closed.
    pub closed_processes: Vec<String>,
    /// Summary text shown in logs.
    pub summary: String,
}

/// One Memory page row with its selection state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryRow {
    /// Process values from the last refresh.
    pub item: ProcessMemoryItem,
    /// True when the row is ticked for relief.
    pub selected: bool,
}

impl MemoryRow {
    /// Formatted working set, matching `SelectableProcessMemoryItem.FormattedWorkingSet`.
    #[must_use]
    pub fn working_set_text(&self) -> String {
        format_bytes(self.item.working_set_bytes)
    }

    /// Formatted private bytes, matching `FormattedPrivateBytes`.
    #[must_use]
    pub fn private_bytes_text(&self) -> String {
        format_bytes(self.item.private_bytes)
    }
}

/// Memory page state ported from C# `MemoryViewModel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryPage {
    /// Total physical memory text.
    pub total_physical_text: String,
    /// Available memory text with load percentage.
    pub available_physical_text: String,
    /// Commit charge text.
    pub commit_charge_text: String,
    /// Last load percentage.
    pub load_percent: u32,
    /// Pressure text.
    pub pressure_text: String,
    /// Pressure description.
    pub pressure_description: String,
    /// Status line.
    pub status_message: String,
    /// Relief report text.
    pub relief_report_text: String,
    /// True when a relief report exists.
    pub has_relief_report: bool,
    /// True while a relief plan or refresh runs.
    pub is_busy: bool,
    rows: Vec<MemoryRow>,
}

impl Default for MemoryPage {
    fn default() -> Self {
        Self {
            total_physical_text: "-".to_owned(),
            available_physical_text: "-".to_owned(),
            commit_charge_text: "-".to_owned(),
            load_percent: 0,
            pressure_text: MemoryPressureLevel::Healthy.text().to_owned(),
            pressure_description: DEFAULT_PRESSURE_DESCRIPTION.to_owned(),
            status_message: String::new(),
            relief_report_text: String::new(),
            has_relief_report: false,
            is_busy: false,
            rows: Vec::new(),
        }
    }
}

impl MemoryPage {
    /// Creates the initial page before the first refresh.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Current process rows, sorted by working set descending.
    #[must_use]
    pub fn rows(&self) -> &[MemoryRow] {
        &self.rows
    }

    /// Applies one snapshot, matching `MemoryViewModel.ApplySnapshot`.
    pub fn apply_snapshot(&mut self, snapshot: &MemorySnapshot) {
        let total = to_i64(snapshot.total_physical_bytes);
        let available = to_i64(snapshot.available_bytes);
        let committed = to_i64(snapshot.committed_bytes);
        let limit = to_i64(snapshot.commit_limit_bytes);
        self.total_physical_text = format!("{} installed", format_bytes(total));
        self.available_physical_text = format!(
            "{} available ({}% used)",
            format_bytes(available),
            snapshot.load_percent
        );
        self.commit_charge_text = format!(
            "{} / {} committed",
            format_bytes(committed),
            format_bytes(limit)
        );
        self.load_percent = snapshot.load_percent;
        let pressure = pressure_for_load(snapshot.load_percent);
        pressure.text().clone_into(&mut self.pressure_text);
        pressure
            .description()
            .clone_into(&mut self.pressure_description);
    }

    /// Replaces the process rows sorted by working set descending, clearing selection.
    pub fn load_processes(&mut self, items: &[ProcessMemoryItem]) {
        let mut sorted = items.to_vec();
        sorted.sort_by_key(|row| std::cmp::Reverse(row.working_set_bytes));
        self.rows = sorted
            .into_iter()
            .map(|item| MemoryRow {
                item,
                selected: false,
            })
            .collect();
    }

    /// Applies a full refresh: snapshot then rows, matching `RefreshAsync` success.
    pub fn refresh(&mut self, snapshot: &MemorySnapshot, items: &[ProcessMemoryItem]) {
        self.apply_snapshot(snapshot);
        self.load_processes(items);
        self.is_busy = false;
    }

    /// Records the refresh failure status, matching `RefreshAsync` catch.
    pub fn refresh_failed(&mut self) {
        REFRESH_FAILED_STATUS.clone_into(&mut self.status_message);
        self.is_busy = false;
    }

    /// Ticks every relievable row, matching `SelectAllSafe`.
    pub fn select_all_safe(&mut self) {
        for row in &mut self.rows {
            if row.item.can_relieve {
                row.selected = true;
            }
        }
    }

    /// Clears every selection, matching `DeselectAll`.
    pub fn deselect_all(&mut self) {
        for row in &mut self.rows {
            row.selected = false;
        }
    }

    /// Sets one row's selection; rows that cannot be relieved stay unticked.
    pub fn set_selected(&mut self, process_id: u32, selected: bool) {
        if let Some(row) = self
            .rows
            .iter_mut()
            .find(|row| row.item.process_id == process_id)
        {
            row.selected = selected && row.item.can_relieve;
        }
    }

    /// Names of ticked, relievable rows in display order.
    #[must_use]
    pub fn selected_names(&self) -> Vec<String> {
        self.rows
            .iter()
            .filter(|row| row.selected && row.item.can_relieve)
            .map(|row| row.item.process_name.clone())
            .collect()
    }

    /// Builds the relief plan for ticked, relievable rows; sets the oracle empty status when
    /// nothing is selected.
    pub fn plan_relief(&mut self) -> Option<MemoryReliefPlan> {
        let ids: Vec<u32> = self
            .rows
            .iter()
            .filter(|row| row.selected && row.item.can_relieve)
            .map(|row| row.item.process_id)
            .collect();
        if ids.is_empty() {
            NONE_STATUS.clone_into(&mut self.status_message);
            return None;
        }
        Some(MemoryReliefPlan {
            process_ids_to_close: ids,
            graceful_close_first: true,
        })
    }

    /// Marks the page busy with the oracle relief status.
    pub fn begin_relief(&mut self) {
        self.is_busy = true;
        COMPLETED_STATUS.clone_into(&mut self.status_message);
    }

    /// Stores the relief report and clears the busy flag.
    pub fn finish_relief(
        &mut self,
        succeeded: u32,
        before: &MemorySnapshot,
        after: &MemorySnapshot,
    ) {
        self.relief_report_text = relief_report_text(succeeded, before, after);
        self.has_relief_report = true;
        self.is_busy = false;
    }

    /// Records a relief failure, matching `RelieveSelectedAsync` catch.
    pub fn relief_failed(&mut self, message: &str) {
        self.status_message = format!("Memory relief failed: {message}");
        self.is_busy = false;
    }
}

/// True for protected process names or FPM's own process id, matching `MemoryDiagnosticsService`.
#[must_use]
pub fn is_protected_process(name: &str, process_id: u32, own_pid: u32) -> bool {
    AppInfo::is_protected_process_name(Some(name)) || process_id == own_pid
}

/// Returns the readable delta between two unsigned available-memory values.
#[must_use]
pub fn delta_bytes(before: u64, after: u64) -> i64 {
    let before = to_i64(before);
    let after = to_i64(after);
    after.saturating_sub(before)
}

fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}
