// SPDX-License-Identifier: GPL-3.0-or-later
//! Execution report model (card V10-R2-03, quarantine fields V10-R2-04), mirroring C#
//! `CleanupItemResult` and `CleanupReport`.

use std::time::{Duration, SystemTime};

use crate::quarantine_models::QuarantineEntry;
use crate::text::{CleanupItemOutcome, DriveMeasurement};

/// Per-item execution result; mirrors C# `CleanupItemResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupItemResult {
    /// 1-based row number from the plan.
    pub number: usize,
    /// Row title.
    pub name: String,
    /// Roots joined by `" | "`, or `"Recycle Bin"` when the row has no roots.
    pub path_text: String,
    /// Bytes removed in this run.
    pub bytes_deleted: u64,
    /// Bytes still measured under the roots afterwards.
    pub bytes_remaining: u64,
    /// Files removed in this run.
    pub files_deleted: u32,
    /// Files moved to quarantine in this run.
    pub files_quarantined: u32,
    /// Bytes moved to quarantine in this run.
    pub bytes_quarantined: u64,
    /// Files skipped in this run.
    pub files_skipped: u32,
    /// Typed outcome.
    pub outcome: CleanupItemOutcome,
    /// Human-readable message; starts with `Skipped:`, `Failed:` or `Dry run:` where relevant.
    pub message: String,
}

impl CleanupItemResult {
    /// Short outcome label (`"DELETED"`, `"DRYRUN"`, ...).
    #[must_use]
    pub fn outcome_text(&self) -> &'static str {
        self.outcome.outcome_text()
    }

    /// True when the row counts as handled (deleted or quarantined, fully or partly).
    #[must_use]
    pub fn is_handled(&self) -> bool {
        matches!(
            self.outcome,
            CleanupItemOutcome::Deleted
                | CleanupItemOutcome::PartiallyDeleted
                | CleanupItemOutcome::Quarantined
                | CleanupItemOutcome::PartiallyQuarantined
        )
    }
}

/// Measured before/after report; mirrors C# `CleanupReport`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupReport {
    /// Rows in plan order.
    pub items: Vec<CleanupItemResult>,
    /// Estimated bytes of the approved plan.
    pub estimated_bytes: u64,
    /// Bytes removed by the run.
    pub bytes_deleted: u64,
    /// Bytes moved to quarantine by the run.
    pub bytes_quarantined: u64,
    /// Files moved to quarantine by the run.
    pub files_quarantined: u32,
    /// Files removed by the run.
    pub files_deleted: u32,
    /// Files skipped by the run.
    pub files_skipped: u32,
    /// Wall-clock run duration.
    pub duration: Duration,
    /// True when nothing was changed.
    pub dry_run: bool,
    /// True when the approval had expired and nothing was done.
    pub expired: bool,
    /// Plan id the report belongs to.
    pub plan_id: String,
    /// Time the report completed.
    pub completed_utc: SystemTime,
    /// Formatted drive texts, in the same order as `drive_measurements`.
    pub drive_changes: Vec<String>,
    /// Free-space measurements before and after the run.
    pub drive_measurements: Vec<DriveMeasurement>,
    /// Quarantine entries this run created, in execution order.
    pub quarantine_entries: Vec<QuarantineEntry>,
    /// Human-readable summary.
    pub summary: String,
}

impl CleanupReport {
    /// Free bytes that the two real free-space reads saw grow; never the deleted-file total.
    #[must_use]
    pub fn measured_freed_bytes(&self) -> i64 {
        self.drive_measurements
            .iter()
            .filter(|measurement| measurement.delta() > 0)
            .map(DriveMeasurement::delta)
            .sum()
    }

    /// True when at least one drive free-space measurement exists.
    #[must_use]
    pub fn has_measured_free_space(&self) -> bool {
        !self.drive_measurements.is_empty()
    }

    /// Count of rows handled (deleted or quarantined, fully or partly).
    #[must_use]
    pub fn deleted_items(&self) -> usize {
        self.items.iter().filter(|item| item.is_handled()).count()
    }

    /// Count of rows skipped, changed or failed.
    #[must_use]
    pub fn skipped_items(&self) -> usize {
        self.items
            .iter()
            .filter(|item| {
                matches!(
                    item.outcome,
                    CleanupItemOutcome::SkippedProtected
                        | CleanupItemOutcome::SkippedLocked
                        | CleanupItemOutcome::SkippedElevation
                        | CleanupItemOutcome::SkippedRunning
                        | CleanupItemOutcome::ChangedSinceScan
                        | CleanupItemOutcome::Failed
                )
            })
            .count()
    }
}
