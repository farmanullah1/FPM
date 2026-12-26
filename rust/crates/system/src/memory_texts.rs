// SPDX-License-Identifier: GPL-3.0-or-later
//! Memory page and relief texts ported from C# `MemoryViewModel` and `MemoryView` (card
//! V10-R3-03). Kept separate from the page state so each file stays under the line limit.

use std::fmt::Write as _;

use fpm_core::format_bytes;

use crate::memory::{MemorySnapshot, delta_bytes};

/// Page title, matching `MemoryView` and `MemoryViewModel`.
pub const PAGE_TITLE: &str = "Memory Care";
/// Page subtitle, matching `MemoryView`.
pub const PAGE_SUBTITLE: &str =
    "Real diagnostics, memory pressure metrics, and non-destructive per-application relief.";
/// Refresh button label.
pub const REFRESH_LABEL: &str = "Refresh";
/// System memory section heading.
pub const SYSTEM_MEMORY_HEADING: &str = "System Memory";
/// Pressure label shown before the pressure text.
pub const PRESSURE_LABEL: &str = "Pressure Level:";
/// Relief section heading.
pub const RELIEF_HEADING: &str = "Applications & Memory Relief";
/// Relief section subtitle.
pub const RELIEF_SUBTITLE: &str =
    "Select user applications to close gracefully. Saves unsaved work first.";
/// Select-safe button label.
pub const SELECT_SAFE_LABEL: &str = "Select Safe";
/// Clear selection button label.
pub const CLEAR_LABEL: &str = "Clear";
/// Close selected button label.
pub const CLOSE_SELECTED_LABEL: &str = "Close Selected";
/// Working-set column tooltip.
pub const WORKING_SET_TOOLTIP: &str = "Working set (physical RAM used)";
/// Private-bytes column tooltip.
pub const PRIVATE_BYTES_TOOLTIP: &str = "Private committed bytes";
/// Note about protected processes.
pub const PROTECTED_NOTE: &str =
    "System and security processes are protected and cannot be closed.";
/// Status while a relief plan is running.
pub const COMPLETED_STATUS: &str = "Closing selected applications safely...";
/// Status when diagnostics fail to refresh.
pub const REFRESH_FAILED_STATUS: &str = "Failed to refresh memory diagnostics.";
/// Default pressure description before the first snapshot.
pub const DEFAULT_PRESSURE_DESCRIPTION: &str = "Memory load is within safe operational limits.";
/// Healthy pressure description after a snapshot.
pub const HEALTHY_DESCRIPTION: &str = "Memory load is within optimal limits. No action needed.";
/// Moderate pressure description.
pub const MODERATE_DESCRIPTION: &str =
    "Memory load is above 70%. Applications are operating normally.";
/// High pressure description.
pub const HIGH_DESCRIPTION: &str =
    "System memory usage exceeds 85%. Consider closing heavy background applications.";
/// Status when the user asks to relieve nothing.
pub const NONE_STATUS: &str = "No eligible applications selected to close.";
/// Confirmation dialog title.
pub const CONFIRM_TITLE: &str = "Close Selected Applications";

/// Confirmation message for the selected application names, matching `RelieveSelectedAsync`.
#[must_use]
pub fn relief_confirm_message(names: &[String]) -> String {
    let shown: Vec<&str> = names.iter().take(5).map(String::as_str).collect();
    let mut app_list = shown.join(", ");
    if names.len() > 5 {
        let _ = write!(app_list, " and {} more", names.len() - 5);
    }
    format!(
        "Are you sure you want to close {} application(s) ({app_list})?\n\nPlease save any unsaved work in these applications before proceeding.",
        names.len()
    )
}

/// Relief report text, matching `RelieveSelectedAsync` with the observed memory delta.
#[must_use]
pub fn relief_report_text(
    succeeded: u32,
    before: &MemorySnapshot,
    after: &MemorySnapshot,
) -> String {
    let delta = delta_bytes(before.available_bytes, after.available_bytes);
    let freed = if delta > 0 {
        format_bytes(delta)
    } else {
        "0 B".to_owned()
    };
    format!(
        "Relief complete: Closed {succeeded} app(s). Memory load changed from {}% to {}%. Observed available memory increase: {freed}.",
        before.load_percent, after.load_percent
    )
}

/// Summary logged after a relief plan, matching `MemoryDiagnosticsService`.
#[must_use]
pub fn relief_summary(succeeded: u32, attempted: u32, bytes_freed: i64) -> String {
    format!(
        "Closed {succeeded} of {attempted} applications, releasing ~{} MB of memory.",
        bytes_freed / (1024 * 1024)
    )
}

/// Summary for an empty relief plan, matching `MemoryDiagnosticsService`.
pub const EMPTY_PLAN_SUMMARY: &str = "No processes selected for relief.";
