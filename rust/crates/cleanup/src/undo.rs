// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo Center and restore timeline (card V10-R2-04), ported from C#
//! `UndoCenterViewModel` and `UndoTimelineService`.
//!
//! The Undo Center surfaces the quarantine list, protected paths, recent cleanup runs and the
//! Recycle Bin size. The timeline lists what FPM can give back: quarantined files, recent runs
//! (review only) and the last FPM restore-point request. It never invents an undo.

use std::time::SystemTime;

use crate::datetime::format_local_minute;
use crate::format::format_bytes;
use crate::history::CleanupHistoryEntry;
use crate::quarantine_models::QuarantineEntry;

/// Quarantine rows shown by the Undo Center preview, matching C# `QuarantinePreviewDepth`.
const QUARANTINE_PREVIEW_DEPTH: usize = 20;
/// Recent runs shown by the Undo Center, matching C# `HistoryDepth`.
const HISTORY_DEPTH: usize = 5;
/// Quarantine rows included in the restore timeline, matching `Take(15)`.
const TIMELINE_QUARANTINE_DEPTH: usize = 15;
/// Cleanup runs included in the restore timeline, matching `GetRecent(10)`.
const TIMELINE_HISTORY_DEPTH: usize = 10;
/// Maximum timeline rows, matching `Take(50)`.
const TIMELINE_DEPTH: usize = 50;

/// One row in the restore timeline; mirrors C# `UndoEntry`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoEntry {
    /// Stable id such as `quarantine:<id>` or `cleanup:<planId>`.
    pub id: String,
    /// Source kind (`Cleanup`, `Restore point`, ...).
    pub entry_type: String,
    /// Short title.
    pub title: String,
    /// Detail line.
    pub detail: String,
    /// When the change happened.
    pub occurred_utc: SystemTime,
    /// True when the action can reverse the change here.
    pub undo_available: bool,
    /// Action label.
    pub action_text: String,
    /// Why the action is unavailable, or empty.
    pub reason: String,
    /// True when the action opens another page or restores directly.
    pub can_act: bool,
}

/// Computed Undo Center card state; mirrors the `UndoCenterViewModel` properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoCenterState {
    /// Quarantine rows, newest first, capped at 20.
    pub quarantine_entries: Vec<QuarantineEntry>,
    /// Summary line for the quarantine section.
    pub quarantine_summary: String,
    /// Protected (whitelisted) paths.
    pub protected_paths: Vec<String>,
    /// Summary line for the protected paths section.
    pub protected_summary: String,
    /// Recent cleanup runs, newest first, capped at 5.
    pub recent_runs: Vec<CleanupHistoryEntry>,
    /// Summary line for the recent runs section.
    pub history_summary: String,
    /// Recycle Bin summary line.
    pub recycle_bin_summary: String,
    /// True when the preview list has at least one row.
    pub has_quarantine_entries: bool,
    /// Status line after a refresh.
    pub status_message: String,
}

/// Restore instructions shown above the quarantine list (C# `RestoreInstructions`).
pub const RESTORE_INSTRUCTIONS: &str = "Restore puts a quarantined file back at its original path and refuses to overwrite a file \
     that already exists there. This card removes nothing: quarantined files leave only through \
     the retention policy in the Quarantine card above.";

/// Recycle Bin explanation shown on the card (C# `RecycleBinNote`).
pub const RECYCLE_BIN_NOTE: &str = "Windows owns the Recycle Bin item list, so FPM shows its size and opens the bin instead of \
     copying a list it cannot verify.";

/// Builds the Undo Center state from the live sources, mirroring `RefreshAsync`.
#[must_use]
pub fn build_undo_center(
    quarantine: &[QuarantineEntry],
    whitelist: &[String],
    history: &[CleanupHistoryEntry],
    recycle_bin: Result<u64, String>,
) -> UndoCenterState {
    let mut sorted = quarantine.to_vec();
    sorted.sort_by_key(|entry| std::cmp::Reverse(entry.quarantined_utc));
    let total_bytes: u64 = sorted.iter().map(|entry| entry.bytes).sum();
    let quarantine_summary = if sorted.is_empty() {
        "Quarantine is empty. Nothing from cleanup is waiting to be restored.".to_owned()
    } else if sorted.len() > QUARANTINE_PREVIEW_DEPTH {
        format!(
            "{} file(s), {}, restorable. Showing the {} most recent; the rest stay in quarantine.",
            sorted.len(),
            format_bytes(i64::try_from(total_bytes).unwrap_or(i64::MAX)),
            QUARANTINE_PREVIEW_DEPTH
        )
    } else {
        format!(
            "{} file(s), {}, restorable.",
            sorted.len(),
            format_bytes(i64::try_from(total_bytes).unwrap_or(i64::MAX))
        )
    };
    let preview: Vec<QuarantineEntry> = sorted.into_iter().take(QUARANTINE_PREVIEW_DEPTH).collect();
    let has_quarantine_entries = !preview.is_empty();

    let protected_paths: Vec<String> = whitelist.to_vec();
    let protected_summary = if protected_paths.is_empty() {
        "No protected paths. Add one in the Whitelist card above to keep a folder out of every scan."
            .to_owned()
    } else {
        format!(
            "{} protected path(s); scans skip them and the safety guard refuses them.",
            protected_paths.len()
        )
    };

    let recent_runs: Vec<CleanupHistoryEntry> =
        history.iter().take(HISTORY_DEPTH).cloned().collect();
    let history_summary = if recent_runs.is_empty() {
        "No cleanup run has been recorded yet.".to_owned()
    } else {
        format!(
            "{} recent run(s); the full history stays in the append-only file.",
            recent_runs.len()
        )
    };

    let recycle_bin_summary = match recycle_bin {
        Ok(bytes) => format!(
            "{} currently in the Recycle Bin.",
            format_bytes(i64::try_from(bytes).unwrap_or(i64::MAX))
        ),
        Err(message) => format!("Recycle Bin size is unavailable: {message}"),
    };

    UndoCenterState {
        quarantine_entries: preview,
        quarantine_summary,
        protected_paths,
        protected_summary,
        recent_runs,
        history_summary,
        recycle_bin_summary,
        has_quarantine_entries,
        status_message: "Undo Center refreshed.".to_owned(),
    }
}

/// Builds the restore timeline rows, mirroring the cleanup half of `UndoTimelineService.Load`.
#[must_use]
pub fn build_timeline(
    quarantine: &[QuarantineEntry],
    history: &[CleanupHistoryEntry],
    last_restore_point_utc: Option<SystemTime>,
) -> Vec<UndoEntry> {
    let mut entries = Vec::new();
    let mut sorted = quarantine.to_vec();
    sorted.sort_by_key(|entry| std::cmp::Reverse(entry.quarantined_utc));
    for item in sorted.iter().take(TIMELINE_QUARANTINE_DEPTH) {
        entries.push(UndoEntry {
            id: format!("quarantine:{}", item.id),
            entry_type: "Cleanup".to_owned(),
            title: item.name(),
            detail: format!(
                "{} · quarantined from {}",
                item.size_text(),
                item.original_path
            ),
            occurred_utc: item.quarantined_utc,
            undo_available: true,
            action_text: "Restore".to_owned(),
            reason: String::new(),
            can_act: true,
        });
    }
    for run in history.iter().take(TIMELINE_HISTORY_DEPTH) {
        entries.push(UndoEntry {
            id: format!("cleanup:{}", run.plan_id),
            entry_type: "Cleanup".to_owned(),
            title: "Cleanup run".to_owned(),
            detail: run.display_text(),
            occurred_utc: run.completed_utc,
            undo_available: false,
            action_text: "View report".to_owned(),
            reason: "The report can be reviewed, but permanent deletions are not reversible."
                .to_owned(),
            can_act: false,
        });
    }
    if let Some(last) = last_restore_point_utc {
        entries.push(UndoEntry {
            id: "restore-point:last".to_owned(),
            entry_type: "Restore point".to_owned(),
            title: "FPM restore point request".to_owned(),
            detail: format!("Last request completed at {}.", format_local_minute(last)),
            occurred_utc: last,
            undo_available: false,
            action_text: "Open System Protection".to_owned(),
            reason:
                "Windows owns the restore-point list. Open System Protection to select or undo one."
                    .to_owned(),
            can_act: true,
        });
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.occurred_utc));
    entries.truncate(TIMELINE_DEPTH);
    entries
}

/// What the restore page can do for one timeline id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoTarget {
    /// Restore this quarantine entry.
    Quarantine(String),
    /// The id is owned by a journal this build does not have yet.
    Unsupported(String),
}

/// Resolves a timeline id; mirrors `UndoTimelineService.UndoAsync` dispatch.
#[must_use]
pub fn undo_target(entry_id: &str) -> UndoTarget {
    if entry_id.len() >= "quarantine:".len()
        && entry_id[.."quarantine:".len()].eq_ignore_ascii_case("quarantine:")
    {
        UndoTarget::Quarantine(entry_id["quarantine:".len()..].to_owned())
    } else {
        UndoTarget::Unsupported(
            "This entry is restored at the page that owns its journal.".to_owned(),
        )
    }
}

/// Message for restoring a list of quarantine entries, matching C# `DeepCleanup` report undo.
#[must_use]
pub fn restore_many_message(restored: usize, total: usize) -> String {
    if restored == total {
        format!("Restored {restored} quarantined file(s) to their original locations.")
    } else {
        format!(
            "Restored {restored} of {total} quarantined file(s). The rest stay in quarantine; check the message for each file."
        )
    }
}
