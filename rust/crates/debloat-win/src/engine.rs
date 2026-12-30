// SPDX-License-Identifier: GPL-3.0-or-later
//! Apply, rollback and undo orchestration matching `DebloatEngine`.

use std::fs;
use std::path::PathBuf;

use crate::catalog::load_embedded;
use crate::clock::{format_created, format_stamp, new_run_id, utc_now};
use crate::journal::{DebloatJournalStore, reg_backup};
use crate::model::{
    DebloatCatalog, DebloatHelperOutcome, DebloatJournalEntry, DebloatPlan, DebloatRunRecord,
    DebloatTweak, RegistryValueState,
};
use crate::planner::plan as build_plan;

/// Executor seam; the real implementation is the elevated helper.
pub trait DebloatExecutor {
    /// Detects and captures the exact pre-state for one tweak.
    fn detect(&mut self, tweak: &DebloatTweak, target_user: &str) -> DebloatHelperOutcome;
    /// Applies one tweak.
    fn apply(&mut self, tweak: &DebloatTweak, target_user: &str) -> DebloatHelperOutcome;
    /// Restores exact pre-state for one tweak.
    fn revert(
        &mut self,
        tweak: &DebloatTweak,
        before: &[RegistryValueState],
        target_user: &str,
    ) -> DebloatHelperOutcome;
}

/// Result of a restore-point attempt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RestorePointResult {
    /// True when Windows created the point.
    pub success: bool,
    /// Message when it failed.
    pub message: String,
}

/// Restore-point service seam.
pub trait RestorePointService {
    /// Creates a restore point, or returns the error text.
    ///
    /// # Errors
    ///
    /// Returns the exception message when creation fails.
    fn create(&mut self) -> Result<RestorePointResult, String>;
}

/// Engine logger seam.
pub trait DebloatLogger {
    /// Logs informational text.
    fn info(&mut self, message: &str);
    /// Logs an error.
    fn error(&mut self, message: &str);
}

/// Logger that discards everything (tests and no-op callers).
#[derive(Debug, Default)]
pub struct NullLogger;

impl DebloatLogger for NullLogger {
    fn info(&mut self, _message: &str) {}
    fn error(&mut self, _message: &str) {}
}

/// Plans, backs up, applies through the helper, journals pre-state and undoes in reverse.
pub struct DebloatEngine<'a> {
    executor: &'a mut dyn DebloatExecutor,
    restore_point: &'a mut dyn RestorePointService,
    logger: &'a mut dyn DebloatLogger,
    journal: DebloatJournalStore,
    backup_dir: PathBuf,
}

impl<'a> DebloatEngine<'a> {
    /// Creates an engine over the supplied seams and storage directories.
    pub fn new(
        executor: &'a mut dyn DebloatExecutor,
        restore_point: &'a mut dyn RestorePointService,
        logger: &'a mut dyn DebloatLogger,
        journal: DebloatJournalStore,
        backup_dir: impl Into<PathBuf>,
    ) -> Self {
        Self {
            executor,
            restore_point,
            logger,
            journal,
            backup_dir: backup_dir.into(),
        }
    }

    /// Plans tweak ids against the embedded catalog.
    #[must_use]
    pub fn plan(&self, tweak_ids: &[String], os_build: i64, is_windows11: bool) -> DebloatPlan {
        build_plan(&embedded_catalog(), tweak_ids, os_build, is_windows11)
    }

    /// Newest journaled run.
    #[must_use]
    pub fn latest_run(&mut self) -> Option<DebloatRunRecord> {
        self.journal.load_latest()
    }

    /// Saved runs, newest first.
    #[must_use]
    pub fn runs(&mut self, limit: usize) -> Vec<DebloatRunRecord> {
        self.journal.load_all(limit)
    }

    /// Detects one tweak, refusing unknown ids.
    pub fn detect(&mut self, tweak_id: &str, target_user: &str) -> DebloatHelperOutcome {
        let catalog = embedded_catalog();
        let Some(tweak) = catalog
            .tweaks
            .iter()
            .find(|candidate| candidate.id == tweak_id)
        else {
            return DebloatHelperOutcome::failed(format!("Unknown tweak '{tweak_id}'."));
        };
        self.executor.detect(tweak, target_user)
    }

    /// Applies the runnable part of the plan, rolling back on a failed apply.
    pub fn apply(
        &mut self,
        tweak_ids: &[String],
        os_build: i64,
        is_windows11: bool,
        create_restore_point: bool,
        target_user: &str,
    ) -> DebloatRunRecord {
        let catalog = embedded_catalog();
        let plan = build_plan(&catalog, tweak_ids, os_build, is_windows11);
        let mut record = Self::new_record(&plan, target_user);

        let runnable: Vec<DebloatTweak> = plan.runnable().cloned().collect();
        if runnable.is_empty() {
            record.completed = true;
            record.finished_at_utc = Some(format_stamp(utc_now()));
            "Nothing to apply: every selected tweak was skipped."
                .clone_into(&mut record.failure_message);
            return record;
        }

        record.restore_point_status = self.try_restore_point(&plan, create_restore_point);

        let mut pre_states: Vec<(String, Vec<RegistryValueState>)> = Vec::new();
        let mut to_apply: Vec<DebloatTweak> = Vec::new();
        for tweak in &runnable {
            let detected = self.executor.detect(tweak, target_user);
            if !detected.success {
                record.failure_message = if detected.cancelled {
                    "Administrator permission was declined before anything changed.".to_owned()
                } else {
                    format!(
                        "Detection failed for '{}': {}",
                        tweak.title, detected.message
                    )
                };
                record.finished_at_utc = Some(format_stamp(utc_now()));
                self.save(&record);
                return record;
            }
            if detected.detected == Some(true) {
                continue;
            }
            pre_states.push((tweak.id.clone(), detected.values));
            to_apply.push(tweak.clone());
        }

        if to_apply.is_empty() {
            record.completed = true;
            record.finished_at_utc = Some(format_stamp(utc_now()));
            "Every selected tweak is already applied.".clone_into(&mut record.failure_message);
            self.save(&record);
            return record;
        }

        record.backup_path = self.write_backup(&record.run_id, &pre_states, &to_apply);
        self.save(&record);

        for tweak in &to_apply {
            let applied = self.executor.apply(tweak, target_user);
            if !applied.success {
                record.failure_message = format!("'{}' failed: {}", tweak.title, applied.message);
                if applied.rolled_back {
                    record
                        .failure_message
                        .push_str(" (the tweak's own partial changes were restored)");
                }
                let entries: Vec<DebloatJournalEntry> = record.entries.clone();
                record.rolled_back = self.rollback(&entries, &record.target_user, &catalog);
                record.finished_at_utc = Some(format_stamp(utc_now()));
                self.save(&record);
                self.logger.error(&format!(
                    "Debloat run {} failed: {}",
                    record.run_id, record.failure_message
                ));
                return record;
            }
            let before = pre_states
                .iter()
                .find(|(id, _)| *id == tweak.id)
                .map_or_else(Vec::new, |(_, values)| values.clone());
            record.entries.push(DebloatJournalEntry {
                tweak_id: tweak.id.clone(),
                title: tweak.title.clone(),
                applied_at_utc: format_stamp(utc_now()),
                before,
            });
            self.save(&record);
        }

        record.completed = true;
        record.finished_at_utc = Some(format_stamp(utc_now()));
        self.save(&record);
        self.logger.info(&format!(
            "Debloat run {}: {} tweak(s), restore point {}, backup {}.",
            record.run_id,
            record.entries.len(),
            record.restore_point_status,
            record.backup_path
        ));
        record
    }

    fn new_record(plan: &DebloatPlan, target_user: &str) -> DebloatRunRecord {
        let now = utc_now();
        DebloatRunRecord {
            schema_version: 1,
            run_id: new_run_id(now),
            started_at_utc: format_stamp(now),
            finished_at_utc: None,
            completed: false,
            rolled_back: false,
            undone: false,
            failure_message: String::new(),
            restore_point_status: String::new(),
            backup_path: String::new(),
            target_user: target_user.to_owned(),
            requires_reboot: plan.requires_reboot(),
            requires_explorer_restart: plan.requires_explorer_restart(),
            entries: Vec::new(),
        }
    }

    /// Undoes the latest run in reverse entry order.
    pub fn undo(&mut self) -> DebloatHelperOutcome {
        let Some(mut record) = self.journal.load_latest() else {
            return DebloatHelperOutcome::failed("There is no debloat run to undo.");
        };
        if record.rolled_back {
            return DebloatHelperOutcome::failed("That run was already rolled back.");
        }
        if record.undone {
            return DebloatHelperOutcome::failed("That run has already been undone.");
        }
        let catalog = embedded_catalog();
        for index in (0..record.entries.len()).rev() {
            let entry = record.entries[index].clone();
            let Some(tweak) = catalog
                .tweaks
                .iter()
                .find(|candidate| candidate.id == entry.tweak_id)
            else {
                return DebloatHelperOutcome::failed(format!(
                    "Journal references unknown tweak '{}'.",
                    entry.tweak_id
                ));
            };
            let reverted = self
                .executor
                .revert(tweak, &entry.before, &record.target_user);
            if !reverted.success {
                self.save(&record);
                return DebloatHelperOutcome::failed(format!(
                    "Undo stopped at '{}': {}",
                    entry.title, reverted.message
                ));
            }
        }
        record.undone = true;
        self.save(&record);
        DebloatHelperOutcome {
            success: true,
            message: format!(
                "Restored {} tweak(s) from run {}.",
                record.entries.len(),
                record.run_id
            ),
            ..DebloatHelperOutcome::default()
        }
    }

    fn rollback(
        &mut self,
        entries: &[DebloatJournalEntry],
        target_user: &str,
        catalog: &DebloatCatalog,
    ) -> bool {
        let mut all_restored = true;
        for entry in entries.iter().rev() {
            let Some(tweak) = catalog
                .tweaks
                .iter()
                .find(|candidate| candidate.id == entry.tweak_id)
            else {
                all_restored = false;
                continue;
            };
            let reverted = self.executor.revert(tweak, &entry.before, target_user);
            all_restored &= reverted.success;
        }
        all_restored
    }

    fn try_restore_point(&mut self, plan: &DebloatPlan, create_restore_point: bool) -> String {
        if !create_restore_point {
            return "Skipped: turned off for this run".to_owned();
        }
        if !plan.has_high_risk() && !plan.runnable().any(|tweak| tweak.risk != "Low") {
            return "Skipped: low-risk plan".to_owned();
        }
        match self.restore_point.create() {
            Ok(result) if result.success => "Created".to_owned(),
            Ok(result) => format!("Skipped: {}", result.message),
            Err(error) => {
                self.logger.error("Restore point creation failed.");
                format!("Skipped: {error}")
            }
        }
    }

    fn write_backup(
        &mut self,
        run_id: &str,
        pre_states: &[(String, Vec<RegistryValueState>)],
        to_apply: &[DebloatTweak],
    ) -> String {
        let _ = fs::create_dir_all(&self.backup_dir);
        let mut states = Vec::new();
        for tweak in to_apply {
            if let Some((_, values)) = pre_states.iter().find(|(id, _)| *id == tweak.id) {
                states.extend(values.iter().cloned());
            }
        }
        let path = self.backup_dir.join(format!("{run_id}.reg"));
        let text = reg_backup(&states, &format_created(utc_now()));
        if let Err(error) = fs::write(&path, text) {
            self.logger
                .error(&format!("Could not write debloat backup: {error}"));
        }
        path.to_string_lossy().into_owned()
    }

    fn save(&mut self, record: &DebloatRunRecord) {
        if let Err(error) = self.journal.save(record) {
            self.logger
                .error(&format!("Could not save debloat journal: {error}"));
        }
    }
}

fn embedded_catalog() -> DebloatCatalog {
    load_embedded().expect("embedded debloat catalog is valid")
}
