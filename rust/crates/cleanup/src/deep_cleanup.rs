// SPDX-License-Identifier: GPL-3.0-or-later
//! Deep cleanup window text and step logic (card V10-R2-05), ported from C#
//! `DeepCleanupViewModel` and `DeepCleanupItems` (`Scan`, `Review`, `Report`, `Sheet`).
//!
//! These are the pure pieces of the window: the five-step header, mode result text, sticky-bar
//! selection, review sheet copy, row labels and report labels. The page only formats data from
//! these functions so it cannot drift from the C# oracle.

use crate::format::format_bytes;
use crate::text::group_digits;

/// The five-step header labels in C# order.
pub const STEP_LABELS: [&str; 5] = ["Scan", "Review", "Confirm", "Clean", "Report"];
/// Sticky-bar hint after cancelling the review sheet.
pub const REVIEW_CANCEL_HINT: &str =
    "Review cancelled. The ticked rows are unchanged; scan again to refresh sizes.";

/// Drive chip text for the window header; `None` means no fixed drive was reported.
#[must_use]
pub fn drive_chip_text(name: Option<&str>, used: &str, total: &str) -> String {
    match name {
        None => "No fixed drive reported".to_owned(),
        Some(name) => format!(
            "Local Disk ({}) · {used} used of {total}",
            name.trim_end_matches('\\')
        ),
    }
}

/// Report text: summary, with the restore note ahead of it when there is one.
#[must_use]
pub fn report_text(restore_note: &str, summary: &str) -> String {
    if restore_note.trim().is_empty() {
        summary.to_owned()
    } else {
        format!("{restore_note}\n{summary}")
    }
}

/// One step in the Scan → Review → Confirm → Clean → Report header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepView {
    /// Display label.
    pub label: &'static str,
    /// True for the current step.
    pub current: bool,
    /// True for an earlier, finished step.
    pub done: bool,
}

/// Builds the step header; `current` is `None` before any step is active.
#[must_use]
pub fn steps(current: Option<usize>) -> Vec<StepView> {
    STEP_LABELS
        .iter()
        .enumerate()
        .map(|(index, label)| StepView {
            label,
            current: current == Some(index),
            done: current.is_some_and(|active| index < active),
        })
        .collect()
}

/// Result text after a mode changed the ticks; mirrors C# `DeepCleanupViewModel.ApplyMode`.
#[must_use]
pub fn mode_message(label: &str, ticked: usize) -> String {
    if ticked == 0 {
        format!("\"{label}\" matched no measured row. Nothing is ticked.")
    } else {
        format!(
            "\"{label}\" ticked {ticked} row(s). Review them; nothing is deleted until you confirm."
        )
    }
}

/// Scan text when a fresh scan measured no rows.
#[must_use]
pub fn scan_nothing_text() -> &'static str {
    "Nothing measurable was found in the supported roots."
}

/// Scan text when rows were measured; `local_hhmm` is the local `HH:mm` time.
#[must_use]
pub fn scan_measured_text(count: usize, local_hhmm: &str) -> String {
    format!(
        "{count} row(s) measured at {local_hhmm}. Ticked rows move to review, never straight to deletion."
    )
}

/// Banner text for a health-check handoff with `cards` ticked cards.
#[must_use]
pub fn from_health_check_text(cards: usize) -> String {
    if cards == 1 {
        "From Health check · 1 card ticked".to_owned()
    } else {
        format!("From Health check · {cards} cards ticked")
    }
}

/// Sticky-bar button label; mirrors C# `DeepCleanupViewModel.DeleteButtonText`.
#[must_use]
pub fn delete_button_text(count: usize, size_text: &str) -> String {
    if count == 0 {
        "Delete selected".to_owned()
    } else {
        format!("Delete selected ({count} · {size_text})")
    }
}

/// Review sheet headline; mirrors C# `DeepCleanupViewModel.Approve`.
#[must_use]
pub fn review_headline(count: usize, total_text: &str) -> String {
    if count == 1 {
        format!("You are about to delete 1 item, {total_text}")
    } else {
        format!("You are about to delete {count} items, {total_text}")
    }
}

/// Review sheet tier sentence; mirrors C# `DeepCleanupViewModel.UpdateReviewTierText`.
#[must_use]
pub fn review_tier_text(caution: usize, opt_in: usize) -> String {
    let caution_text = if caution == 0 {
        "No".to_owned()
    } else {
        caution.to_string()
    };
    format!(
        "{caution_text} caution row(s) and {opt_in} opt-in row(s) in this plan. Files are removed from the measured roots only; the safety guard re-checks every path."
    )
}

/// Review sheet primary button; mirrors C# `DeepCleanupViewModel.ConfirmButtonText`.
#[must_use]
pub fn confirm_button_text(count: usize, total_text: &str) -> String {
    format!("Confirm · delete {count} item(s), {total_text}")
}

/// Method sentence under the quarantine checkbox; mirrors C# `MethodNote`.
#[must_use]
pub fn method_note(quarantine: bool) -> &'static str {
    if quarantine {
        "Files are moved to FPM's quarantine, so they can be restored until it is purged."
    } else {
        "Files are deleted permanently; this cannot be undone."
    }
}

/// One review row's method label; mirrors C# `CleanupReviewRowViewModel.MethodFor`.
#[must_use]
pub fn method_for(is_recycle_bin: bool, quarantine: bool) -> &'static str {
    if is_recycle_bin {
        "Empty Recycle Bin"
    } else if quarantine {
        "Quarantine (restorable)"
    } else {
        "Delete permanently"
    }
}

/// Compact row path: the first root plus the count of the others, or `"Recycle Bin"`.
#[must_use]
pub fn path_summary(roots: &[String]) -> String {
    if roots.is_empty() {
        return "Recycle Bin".to_owned();
    }
    let first = &roots[0];
    if roots.len() == 1 {
        first.clone()
    } else {
        format!("{first}  +{} more", roots.len() - 1)
    }
}

/// Group checkbox status text; mirrors C# `CleanupGroupViewModel.SelectedText`.
#[must_use]
pub fn group_selected_text(selected: usize, total: usize) -> String {
    format!("{selected} of {total} ticked")
}

/// Expand/collapse label; mirrors C# `CleanupGroupViewModel.ExpandText`.
#[must_use]
pub fn expand_text(expanded: bool) -> &'static str {
    if expanded { "Hide" } else { "Show" }
}

/// Safety-note toggle label; mirrors C# `CleanupRowViewModel.WhyText`.
#[must_use]
pub fn why_text(visible: bool) -> &'static str {
    if visible {
        "Hide why it is safe"
    } else {
        "Why is it safe?"
    }
}

/// Report row detail line; mirrors C# `CleanupReportRowViewModel.DetailText`.
#[must_use]
pub fn report_row_detail(
    deleted_bytes: u64,
    deleted_files: u32,
    quarantined_bytes: u64,
    quarantined_files: u32,
    message: &str,
) -> String {
    if deleted_bytes > 0 {
        format!(
            "{} removed · {} file(s)",
            format_bytes(i64::try_from(deleted_bytes).unwrap_or(i64::MAX)),
            group_digits(u64::from(deleted_files))
        )
    } else if quarantined_bytes > 0 {
        format!(
            "{} quarantined · {} file(s)",
            format_bytes(i64::try_from(quarantined_bytes).unwrap_or(i64::MAX)),
            group_digits(u64::from(quarantined_files))
        )
    } else {
        message.to_owned()
    }
}

/// Report freed-space label; measured growth or an honest file-total fallback.
#[must_use]
pub fn report_freed_text(has_measured: bool, measured_text: &str, deleted_text: &str) -> String {
    if has_measured {
        measured_text.to_owned()
    } else {
        format!("{deleted_text} (file total; drive not re-measured)")
    }
}

/// Report skipped count; mirrors C# `ReportSkippedText`.
#[must_use]
pub fn report_skipped_text(skipped: usize) -> String {
    format!("{skipped} skipped")
}

/// Report drive lines, or the honest not-measured text when there are none.
#[must_use]
pub fn report_drive_text(lines: &[String]) -> String {
    if lines.is_empty() {
        "Drive free space was not re-measured.".to_owned()
    } else {
        lines.join("\n")
    }
}

/// Report primary undo button text; mirrors C# `DeepCleanupViewModel.UndoReportText`.
#[must_use]
pub fn undo_button_text(count: usize, completed: bool) -> String {
    if count == 0 {
        "Nothing to undo".to_owned()
    } else if completed {
        "Quarantine restored".to_owned()
    } else {
        format!("Undo quarantine ({count})")
    }
}

/// Result text after restoring the report's quarantined files; mirrors C#
/// `DeepCleanupViewModel.UndoReport`.
#[must_use]
pub fn undo_summary_text(restored: usize, total: usize, failures: &[String]) -> String {
    if restored == total {
        format!(
            "Restored {} quarantined file(s) to their original locations.",
            group_digits(restored as u64)
        )
    } else {
        format!(
            "Restored {} of {} quarantined file(s). {} could not be restored: {}",
            group_digits(restored as u64),
            group_digits(total as u64),
            group_digits(failures.len() as u64),
            failures.join("; ")
        )
    }
}
