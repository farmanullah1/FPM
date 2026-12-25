// SPDX-License-Identifier: GPL-3.0-or-later
//! Cleanup executor (card V10-R2-03), ported from C# `CleanupExecutor`.
//!
//! Deletes only what an explicitly approved [`ApprovedPlan`] names. Every root and every file
//! is re-validated through [`SafetyGuard`], locked or protected files are skipped without
//! aborting, each outcome goes to the log, and drive free space is measured before and after.
//! The plan expires after 15 minutes so a stale approval cannot be replayed.

use std::time::{Instant, SystemTime};

use crate::approval::ApprovedPlan;
use crate::executor_report::{build_summary, drive_root, expired_report};
use crate::log::timestamp;
use crate::plan::CleanupPlanItem;
use crate::probes::ProcessProbe;
use crate::quarantine::QuarantinePolicy;
use crate::quarantine_models::{QuarantineEntry, QuarantineFileResult, QuarantinePurgeResult};
use crate::report::CleanupReport;
use crate::safety::{SafetyGuard, Whitelist};
use crate::text::{CleanupItemOutcome, DriveMeasurement};

/// Quarantine operations the executor needs; implemented by [`crate::QuarantineService`].
pub trait QuarantineStore {
    /// Moves `paths` into quarantine and returns one result per distinct path.
    fn quarantine_files(
        &self,
        paths: &[String],
        rule_id: &str,
        reason: &str,
    ) -> Vec<QuarantineFileResult>;

    /// Applies the retention and size policy before a quarantined run.
    fn purge(&self, policy: QuarantinePolicy) -> QuarantinePurgeResult;
}

/// Append-only audit log used by the executor; mirrors C# `ICleanupLog`.
pub trait CleanupLog {
    /// Writes one item outcome line.
    fn write_item(
        &mut self,
        item: &CleanupPlanItem,
        outcome: CleanupItemOutcome,
        bytes: u64,
        detail: &str,
    );

    /// Writes one free-form line (plan start, plan end, plan expired).
    fn write_line(&mut self, message: &str);
}

/// Log that discards every line (used by dry-run-only callers and tests).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NullLog;

impl CleanupLog for NullLog {
    fn write_item(
        &mut self,
        _item: &CleanupPlanItem,
        _outcome: CleanupItemOutcome,
        _bytes: u64,
        _detail: &str,
    ) {
    }

    fn write_line(&mut self, _message: &str) {}
}

/// Recycle Bin size and empty action; mirrors C# `IRecycleBinService`.
pub trait RecycleBinControl {
    /// Current Recycle Bin size in bytes; zero when empty or unavailable.
    fn size(&self) -> u64;

    /// Empties the Recycle Bin without a shell dialog and returns the measured freed bytes.
    fn empty(&self) -> u64;
}

/// Recycle Bin control that reports an empty bin and frees nothing (tests and non-Windows).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoRecycleBinControl;

impl RecycleBinControl for NoRecycleBinControl {
    fn size(&self) -> u64 {
        0
    }

    fn empty(&self) -> u64 {
        0
    }
}

/// Free-space probe used for the measured before/after drive report.
pub trait FreeSpaceProbe {
    /// Available free space on `drive` (for example `"C:\\"`), or `None` when unavailable.
    fn available_free_space(&self, drive: &str) -> Option<u64>;
}

/// Free-space probe that reports nothing (non-Windows and tests).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoFreeSpaceProbe;

impl FreeSpaceProbe for NoFreeSpaceProbe {
    fn available_free_space(&self, _drive: &str) -> Option<u64> {
        None
    }
}

/// Result of one elevated helper run; mirrors C# `ElevationOutcome`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElevationOutcome {
    /// True when the helper completed its work.
    pub success: bool,
    /// True when the user declined administrator permission.
    pub cancelled: bool,
    /// Bytes the helper freed.
    pub bytes_freed: u64,
    /// Files the helper deleted.
    pub files_deleted: u32,
    /// Files the helper skipped.
    pub files_skipped: u32,
    /// Helper message.
    pub message: String,
}

/// Delegate for machine-wide rules that need administrator rights; mirrors C# `IElevationService`.
pub trait ElevatedCleaner {
    /// True when the elevated helper is present in the application folder.
    fn is_available(&self) -> bool;

    /// Runs the fixed `CleanRule` helper command for `rule_id`.
    ///
    /// # Errors
    ///
    /// Returns an error message when the helper could not be started or did not answer.
    fn clean_rule(&self, rule_id: &str) -> Result<ElevationOutcome, String>;
}

/// Honest elevated cleaner used until the typed helper exists: no helper, so elevated rows are
/// skipped with the same message the C# executor gives when its helper is missing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MissingElevatedHelper;

impl ElevatedCleaner for MissingElevatedHelper {
    fn is_available(&self) -> bool {
        false
    }

    fn clean_rule(&self, _rule_id: &str) -> Result<ElevationOutcome, String> {
        Err("The elevated helper is not available.".to_owned())
    }
}

/// Executes only approved plans against real files and folders.
pub struct Executor<'a, W, R, P, F, E, L>
where
    W: Whitelist,
    R: RecycleBinControl,
    P: ProcessProbe,
    F: FreeSpaceProbe,
    E: ElevatedCleaner,
    L: CleanupLog,
{
    pub(crate) guard: &'a SafetyGuard<W>,
    pub(crate) log: &'a mut L,
    pub(crate) recycle_bin: &'a R,
    pub(crate) processes: &'a P,
    pub(crate) free_space: &'a F,
    pub(crate) elevation: &'a E,
}

impl<'a, W, R, P, F, E, L> Executor<'a, W, R, P, F, E, L>
where
    W: Whitelist,
    R: RecycleBinControl,
    P: ProcessProbe,
    F: FreeSpaceProbe,
    E: ElevatedCleaner,
    L: CleanupLog,
{
    /// Builds an executor over the given guard, log and probes.
    #[must_use]
    pub fn new(
        guard: &'a SafetyGuard<W>,
        log: &'a mut L,
        recycle_bin: &'a R,
        processes: &'a P,
        free_space: &'a F,
        elevation: &'a E,
    ) -> Self {
        Self {
            guard,
            log,
            recycle_bin,
            processes,
            free_space,
            elevation,
        }
    }

    /// Runs `plan` with the current clock. A dry run measures and logs but changes nothing.
    pub fn execute(&mut self, plan: &ApprovedPlan, dry_run: bool) -> CleanupReport {
        self.execute_at(plan, dry_run, SystemTime::now())
    }

    /// Runs `plan` as of `now`; mirrors C# `CleanupExecutor.Execute`.
    pub fn execute_at(
        &mut self,
        plan: &ApprovedPlan,
        dry_run: bool,
        now: SystemTime,
    ) -> CleanupReport {
        self.execute_core(plan, dry_run, None, now)
    }

    /// Runs `plan` with the current clock, moving files to `store` instead of deleting them.
    /// The retention and size policy is applied before the run unless this is a dry run.
    pub fn execute_with_quarantine(
        &mut self,
        plan: &ApprovedPlan,
        dry_run: bool,
        store: &dyn QuarantineStore,
        policy: QuarantinePolicy,
    ) -> CleanupReport {
        self.execute_core(plan, dry_run, Some((store, policy)), SystemTime::now())
    }

    /// Runs `plan` as of `now` in quarantine mode.
    pub fn execute_with_quarantine_at(
        &mut self,
        plan: &ApprovedPlan,
        dry_run: bool,
        store: &dyn QuarantineStore,
        policy: QuarantinePolicy,
        now: SystemTime,
    ) -> CleanupReport {
        self.execute_core(plan, dry_run, Some((store, policy)), now)
    }

    #[allow(clippy::too_many_lines)]
    fn execute_core(
        &mut self,
        plan: &ApprovedPlan,
        dry_run: bool,
        quarantine: Option<(&dyn QuarantineStore, QuarantinePolicy)>,
        now: SystemTime,
    ) -> CleanupReport {
        let plan = plan.plan();
        if now > plan.expires_utc {
            self.log.write_line(&format!(
                "{}\tPLAN_EXPIRED\t{}",
                timestamp(now),
                plan.plan_id
            ));
            return expired_report(plan, dry_run, now);
        }

        if let Some((store, policy)) = quarantine
            && !dry_run
        {
            // Apply the user's retention and size policy before adding more files.
            let purge = store.purge(policy);
            if purge.entries_removed > 0 {
                self.log.write_line(&format!(
                    "{}\tQUARANTINE_PURGE\t{} file(s)\t{}",
                    timestamp(now),
                    purge.entries_removed,
                    crate::format::format_bytes(
                        i64::try_from(purge.bytes_removed).unwrap_or(i64::MAX)
                    )
                ));
            }
        }

        let started = Instant::now();
        let free_before = self.capture_free_space(&plan.items);
        let mode = if dry_run { "DRYRUN" } else { "EXECUTE" };
        self.log.write_line(&format!(
            "{}\tPLAN_START\t{}\t{}\t{} item(s)\t{}",
            timestamp(now),
            plan.plan_id,
            mode,
            plan.items.len(),
            plan.total_text()
        ));

        let mut results = Vec::with_capacity(plan.items.len());
        let mut quarantine_entries: Vec<QuarantineEntry> = Vec::new();
        let store = quarantine.map(|(store, _)| store);
        for item in &plan.items {
            results.push(self.execute_item(item, dry_run, store, now, &mut quarantine_entries));
        }

        let duration = started.elapsed();
        if dry_run {
            self.log.write_line(&format!(
                "{}\tPLAN_END\t{}\tDRYRUN\t0 B deleted",
                timestamp(now),
                plan.plan_id
            ));
        } else {
            let released: u64 = results.iter().map(|result| result.bytes_deleted).sum();
            let files: u32 = results.iter().map(|result| result.files_deleted).sum();
            self.log.write_line(&format!(
                "{}\tPLAN_END\t{}\t{} deleted\t{} file(s)",
                timestamp(now),
                plan.plan_id,
                crate::format::format_bytes(i64::try_from(released).unwrap_or(i64::MAX)),
                crate::text::group_digits(u64::from(files))
            ));
        }

        let free_after = self.capture_free_space(&plan.items);
        let mut drive_changes = Vec::new();
        let mut drive_measurements = Vec::new();
        for (drive, before) in &free_before {
            let Some((_, after)) = free_after
                .iter()
                .find(|(candidate, _)| candidate.eq_ignore_ascii_case(drive))
            else {
                continue;
            };
            let measurement = DriveMeasurement {
                drive: drive.clone(),
                free_before: *before,
                free_after: *after,
            };
            drive_changes.push(measurement.text());
            drive_measurements.push(measurement);
        }

        let bytes_deleted: u64 = results.iter().map(|result| result.bytes_deleted).sum();
        let files_deleted: u32 = results.iter().map(|result| result.files_deleted).sum();
        let bytes_quarantined: u64 = results.iter().map(|result| result.bytes_quarantined).sum();
        let files_quarantined: u32 = results.iter().map(|result| result.files_quarantined).sum();
        let files_skipped: u32 = results.iter().map(|result| result.files_skipped).sum();
        let item_count = results.len();

        let summary = build_summary(
            &results,
            dry_run,
            store.is_some(),
            plan,
            bytes_deleted,
            files_deleted,
            bytes_quarantined,
            files_quarantined,
            files_skipped,
            item_count,
            &drive_changes,
        );

        CleanupReport {
            items: results,
            estimated_bytes: plan.total_bytes(),
            bytes_deleted,
            bytes_quarantined,
            files_quarantined,
            files_deleted,
            files_skipped,
            duration,
            dry_run,
            expired: false,
            plan_id: plan.plan_id.clone(),
            completed_utc: now,
            drive_changes,
            drive_measurements,
            quarantine_entries,
            summary,
        }
    }

    pub(crate) fn capture_free_space(&self, items: &[CleanupPlanItem]) -> Vec<(String, u64)> {
        let mut result: Vec<(String, u64)> = Vec::new();
        for root in items.iter().flat_map(|item| item.roots.iter()) {
            let Some(drive) = drive_root(root) else {
                continue;
            };
            if result
                .iter()
                .any(|(existing, _)| existing.eq_ignore_ascii_case(&drive))
            {
                continue;
            }
            if let Some(free) = self.free_space.available_free_space(&drive) {
                result.push((drive, free));
            }
        }
        result
    }
}
