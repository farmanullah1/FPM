// SPDX-License-Identifier: GPL-3.0-or-later
//! Per-item executor logic (card V10-R2-03, quarantine option V10-R2-04), ported from C#
//! `CleanupExecutor.ExecuteItem` and its helpers.

use std::time::SystemTime;

use crate::catalog::Action;
use crate::executor::{
    CleanupLog, ElevatedCleaner, Executor, FreeSpaceProbe, QuarantineStore, RecycleBinControl,
};
use crate::format::format_bytes;
use crate::freshness::is_stale;
use crate::plan::CleanupPlanItem;
use crate::probes::ProcessProbe;
use crate::quarantine_models::QuarantineEntry;
use crate::report::CleanupItemResult;
use crate::safety::Whitelist;
use crate::scanner::measure_at;
use crate::text::{CleanupItemOutcome, group_digits};

const RUNNING_MESSAGE: &str = "Skipped: the application is running. Close it and clean again.";

impl<W, R, P, F, E, L> Executor<'_, W, R, P, F, E, L>
where
    W: Whitelist,
    R: RecycleBinControl,
    P: ProcessProbe,
    F: FreeSpaceProbe,
    E: ElevatedCleaner,
    L: CleanupLog,
{
    pub(crate) fn execute_item(
        &mut self,
        item: &CleanupPlanItem,
        dry_run: bool,
        quarantine: Option<&dyn QuarantineStore>,
        now: SystemTime,
        quarantined_entries: &mut Vec<QuarantineEntry>,
    ) -> CleanupItemResult {
        if !dry_run && let Some(changed) = self.explain_staleness(item, now) {
            self.log
                .write_item(item, CleanupItemOutcome::ChangedSinceScan, 0, &changed);
            return result(
                item,
                CleanupItemOutcome::ChangedSinceScan,
                0,
                0,
                0,
                item.bytes,
                &format!("Skipped: {changed}"),
            );
        }

        if item.requires_app_closed && is_running(self.processes, item.process_name.as_deref()) {
            self.log.write_item(
                item,
                CleanupItemOutcome::SkippedRunning,
                0,
                "application is running",
            );
            return result(
                item,
                CleanupItemOutcome::SkippedRunning,
                0,
                0,
                0,
                0,
                RUNNING_MESSAGE,
            );
        }

        if item.action == Action::EmptyRecycleBin {
            return self.execute_recycle_bin(item, dry_run);
        }

        if item.requires_elevation && !dry_run {
            return self.execute_elevated(item, now);
        }

        self.delete_contents(item, dry_run, quarantine, now, quarantined_entries)
    }

    fn execute_recycle_bin(&mut self, item: &CleanupPlanItem, dry_run: bool) -> CleanupItemResult {
        let size = self.recycle_bin.size();
        let size_text = format_bytes(i64::try_from(size).unwrap_or(i64::MAX));
        if dry_run {
            self.log.write_item(
                item,
                CleanupItemOutcome::DryRun,
                0,
                &format!("{size_text} would be emptied"),
            );
            return result(
                item,
                CleanupItemOutcome::DryRun,
                0,
                0,
                0,
                size,
                &format!("Dry run: {size_text} would be emptied. Nothing was removed."),
            );
        }

        let freed = self.recycle_bin.empty();
        let remaining = self.recycle_bin.size();
        let outcome = if freed > 0 {
            CleanupItemOutcome::Deleted
        } else {
            CleanupItemOutcome::Failed
        };
        self.log.write_item(
            item,
            outcome,
            freed,
            "Recycle Bin emptied through the shell API",
        );
        let message = if freed > 0 {
            format!(
                "{} released by emptying the Recycle Bin.",
                format_bytes(i64::try_from(freed).unwrap_or(i64::MAX))
            )
        } else {
            "The Recycle Bin was already empty or could not be emptied.".to_owned()
        };
        result(item, outcome, freed, 0, 0, remaining, &message)
    }

    fn execute_elevated(&mut self, item: &CleanupPlanItem, now: SystemTime) -> CleanupItemResult {
        if !self.elevation.is_available() {
            self.log.write_item(
                item,
                CleanupItemOutcome::SkippedElevation,
                0,
                "elevated helper is missing",
            );
            return result(
                item,
                CleanupItemOutcome::SkippedElevation,
                0,
                0,
                0,
                item.bytes,
                "Skipped: the elevated helper is missing from the application folder.",
            );
        }

        let outcome = match self.elevation.clean_rule(&item.rule_id) {
            Ok(outcome) => outcome,
            Err(message) => {
                self.log
                    .write_item(item, CleanupItemOutcome::Failed, 0, &message);
                return result(
                    item,
                    CleanupItemOutcome::Failed,
                    0,
                    0,
                    0,
                    item.bytes,
                    &format!("Failed: {message}"),
                );
            }
        };

        if outcome.cancelled {
            self.log.write_item(
                item,
                CleanupItemOutcome::SkippedElevation,
                0,
                &outcome.message,
            );
            return result(
                item,
                CleanupItemOutcome::SkippedElevation,
                0,
                0,
                0,
                item.bytes,
                &format!("Skipped: {}", outcome.message),
            );
        }
        if !outcome.success {
            self.log
                .write_item(item, CleanupItemOutcome::Failed, 0, &outcome.message);
            return result(
                item,
                CleanupItemOutcome::Failed,
                0,
                0,
                outcome.files_skipped,
                item.bytes,
                &format!("Failed: {}", outcome.message),
            );
        }

        let item_outcome = if outcome.bytes_freed > 0 && outcome.files_skipped > 0 {
            CleanupItemOutcome::PartiallyDeleted
        } else if outcome.bytes_freed > 0 {
            CleanupItemOutcome::Deleted
        } else if outcome.files_skipped > 0 {
            CleanupItemOutcome::SkippedLocked
        } else {
            CleanupItemOutcome::Deleted
        };
        let remaining = measure_at(&item.roots, 0, &[], now).bytes;
        let message = outcome.message.clone();
        self.log.write_item(
            item,
            item_outcome,
            outcome.bytes_freed,
            &format!("elevated helper: {message}"),
        );
        result(
            item,
            item_outcome,
            outcome.bytes_freed,
            outcome.files_deleted,
            outcome.files_skipped,
            remaining,
            &message,
        )
    }

    fn explain_staleness(&self, item: &CleanupPlanItem, now: SystemTime) -> Option<String> {
        let (actual_bytes, actual_files) = if item.action == Action::EmptyRecycleBin {
            (self.recycle_bin.size(), 0)
        } else {
            let measured = measure_at(&item.roots, item.minimum_age_minutes, &[], now);
            (measured.bytes, measured.file_count)
        };
        if !is_stale(item.bytes, item.file_count, actual_bytes, actual_files) {
            return None;
        }
        Some(format!(
            "the folder changed after the scan ({} / {} files → {} / {} files). Scan again and approve a fresh plan.",
            format_bytes(i64::try_from(item.bytes).unwrap_or(i64::MAX)),
            group_digits(u64::from(item.file_count)),
            format_bytes(i64::try_from(actual_bytes).unwrap_or(i64::MAX)),
            group_digits(u64::from(actual_files))
        ))
    }
}

fn is_running<P: ProcessProbe>(processes: &P, process_name: Option<&str>) -> bool {
    let Some(name) = process_name.map(str::trim).filter(|name| !name.is_empty()) else {
        return false;
    };
    processes.is_running(name)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn result(
    item: &CleanupPlanItem,
    outcome: CleanupItemOutcome,
    bytes_deleted: u64,
    files_deleted: u32,
    files_skipped: u32,
    bytes_remaining: u64,
    message: &str,
) -> CleanupItemResult {
    result_quarantine(
        item,
        outcome,
        bytes_deleted,
        files_deleted,
        files_skipped,
        bytes_remaining,
        message,
        0,
        0,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn result_quarantine(
    item: &CleanupPlanItem,
    outcome: CleanupItemOutcome,
    bytes_deleted: u64,
    files_deleted: u32,
    files_skipped: u32,
    bytes_remaining: u64,
    message: &str,
    bytes_quarantined: u64,
    files_quarantined: u32,
) -> CleanupItemResult {
    CleanupItemResult {
        number: item.number,
        name: item.name.clone(),
        path_text: if item.roots.is_empty() {
            "Recycle Bin".to_owned()
        } else {
            item.roots.join(" | ")
        },
        bytes_deleted,
        bytes_remaining,
        files_deleted,
        files_quarantined,
        bytes_quarantined,
        files_skipped,
        outcome,
        message: message.to_owned(),
    }
}
