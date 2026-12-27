// SPDX-License-Identifier: GPL-3.0-or-later
//! Restore-page pure logic, ported from `RestoreViewModel` and `UndoTimelineService`.

use serde::{Deserialize, Serialize};

/// A restore timeline row shown by the Restore page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreTimelineEntry {
    /// Stable timeline id.
    pub id: String,
    /// Source kind.
    pub entry_type: String,
    /// Short title.
    pub title: String,
    /// Detail text.
    pub detail: String,
    /// Deterministic UTC epoch seconds.
    pub occurred_unix: i64,
    /// True when FPM can undo this row here.
    pub undo_available: bool,
    /// Visible action label.
    pub action_text: String,
    /// Reason an action is unavailable.
    pub reason: String,
    /// True when the row can route to the owner or system protection.
    pub can_act: bool,
}

/// Timeline filter values shown by the C# oracle.
pub const TIMELINE_TYPES: [&str; 7] = [
    "All",
    "Cleanup",
    "Debloat",
    "Android",
    "Startup",
    "Hosts",
    "Restore point",
];

/// Timeline date filter values shown by the C# oracle.
pub const TIMELINE_DATE_FILTERS: [&str; 3] = ["Any time", "Last 7 days", "Last 30 days"];

/// Filter timeline rows by the page's type and date selections.
#[must_use]
pub fn filter_timeline(
    entries: &[RestoreTimelineEntry],
    type_filter: &str,
    date_filter: &str,
    now_unix: i64,
) -> Vec<RestoreTimelineEntry> {
    let cutoff = match date_filter {
        "Last 7 days" => now_unix.checked_sub(7 * 24 * 60 * 60).unwrap_or(i64::MIN),
        "Last 30 days" => now_unix.checked_sub(30 * 24 * 60 * 60).unwrap_or(i64::MIN),
        _ => i64::MIN,
    };
    entries
        .iter()
        .filter(|entry| {
            (type_filter.eq_ignore_ascii_case("All")
                || entry.entry_type.eq_ignore_ascii_case(type_filter))
                && entry.occurred_unix >= cutoff
        })
        .cloned()
        .collect()
}

/// Summary for the default-settings report.
#[must_use]
pub fn default_settings_summary(captured_now: bool, changed_count: usize) -> String {
    if captured_now {
        "Baseline captured from this PC. Nothing is marked changed yet.".to_owned()
    } else if changed_count == 0 {
        "No default-setting drift from the accepted baseline.".to_owned()
    } else {
        format!("{changed_count} setting(s) differ from the accepted baseline.")
    }
}

/// Changed-row text shown below the summary.
#[must_use]
pub fn changed_rows_text(changed_count: usize) -> String {
    if changed_count == 0 {
        "No changed rows.".to_owned()
    } else {
        format!("{changed_count} row(s) need a decision.")
    }
}

/// Restore recommendation text shown below changed-row text.
#[must_use]
pub fn recommendation_text(changed_count: usize) -> String {
    if changed_count == 1 {
        "Recommend restoring 1 item".to_owned()
    } else {
        format!("Recommend restoring {changed_count} items")
    }
}
