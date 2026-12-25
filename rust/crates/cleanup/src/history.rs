// SPDX-License-Identifier: GPL-3.0-or-later
//! Cleanup history (card V10-R2-04), ported from C# `CleanupHistoryService` and
//! `CleanupHistoryEntry`.
//!
//! Keeps the last 50 completed runs in `cleanup_history.json`. A file that exists but cannot
//! be read (or was written by a newer FPM) is left untouched and blocks later writes, so
//! records are never silently dropped.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::datetime::format_local_minute;
use crate::format::format_bytes;
use crate::json_list::{ListError, read_list, write_list};
use crate::report::CleanupReport;
use crate::text::group_digits;

/// Maximum entries kept in the file, matching C# `MaximumEntries`.
const MAXIMUM_ENTRIES: usize = 50;

/// One completed cleanup run, kept so the user can audit what happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CleanupHistoryEntry {
    /// Time the run completed (UTC).
    #[serde(with = "crate::datetime::iso_utc")]
    pub completed_utc: SystemTime,
    /// Plan id the run belongs to.
    pub plan_id: String,
    /// True when the run was a dry run.
    pub dry_run: bool,
    /// Estimated bytes of the plan.
    pub estimated_bytes: u64,
    /// Bytes removed by the run.
    pub bytes_deleted: u64,
    /// Files removed by the run.
    pub files_deleted: u32,
    /// Files skipped by the run.
    pub files_skipped: u32,
    /// Summary text of the report.
    pub summary: String,
}

impl CleanupHistoryEntry {
    /// Builds an entry from a finished report.
    #[must_use]
    pub fn from_report(report: &CleanupReport) -> Self {
        Self {
            completed_utc: report.completed_utc,
            plan_id: report.plan_id.clone(),
            dry_run: report.dry_run,
            estimated_bytes: report.estimated_bytes,
            bytes_deleted: report.bytes_deleted,
            files_deleted: report.files_deleted,
            files_skipped: report.files_skipped,
            summary: report.summary.clone(),
        }
    }

    /// Local `yyyy-MM-dd HH:mm`.
    #[must_use]
    pub fn completed_text(&self) -> String {
        format_local_minute(self.completed_utc)
    }

    /// Formatted deleted size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(i64::try_from(self.bytes_deleted).unwrap_or(i64::MAX))
    }

    /// `"dry run"` or `"cleaned"`.
    #[must_use]
    pub fn mode_text(&self) -> &'static str {
        if self.dry_run { "dry run" } else { "cleaned" }
    }

    /// `"{time} · {mode} · {size} · {files} file(s)"` plus skipped count when present.
    #[must_use]
    pub fn display_text(&self) -> String {
        let mut text = format!(
            "{} · {} · {} · {} file(s)",
            self.completed_text(),
            self.mode_text(),
            self.size_text(),
            group_digits(u64::from(self.files_deleted))
        );
        if self.files_skipped > 0 {
            use std::fmt::Write as _;
            let _ = write!(
                text,
                " · {} skipped",
                group_digits(u64::from(self.files_skipped))
            );
        }
        text
    }
}

/// Why a history entry was not written, for callers that want to surface the state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryNotice {
    /// The existing file could not be read or was newer; it is left untouched.
    Blocked,
    /// The file could not be written; the run is not recorded.
    WriteFailed,
}

#[derive(Debug)]
struct HistoryState {
    blocked: bool,
}

/// File-backed cleanup history store.
#[derive(Debug)]
pub struct CleanupHistoryService {
    path: PathBuf,
    state: Mutex<HistoryState>,
}

impl CleanupHistoryService {
    /// Creates a service at `path` (normally `<data folder>/cleanup_history.json`).
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            state: Mutex::new(HistoryState { blocked: false }),
        }
    }

    /// Creates a service at `<data_dir>/cleanup_history.json`.
    #[must_use]
    pub fn with_data_dir(data_dir: &Path) -> Self {
        Self::new(data_dir.join("cleanup_history.json"))
    }

    /// Path of the history file.
    #[must_use]
    pub fn history_file_path(&self) -> &Path {
        &self.path
    }

    /// Reads at most `maximum` recent entries, newest first.
    #[must_use]
    pub fn get_recent(&self, maximum: usize) -> Vec<CleanupHistoryEntry> {
        let mut guard = self.lock();
        self.read_locked(&mut guard)
            .into_iter()
            .take(maximum)
            .collect()
    }

    /// Removes the history file.
    ///
    /// # Errors
    ///
    /// Returns the I/O error text when an existing file cannot be removed.
    pub fn clear(&self) -> Result<(), String> {
        let _guard = self.lock();
        if self.path.is_file() {
            fs::remove_file(&self.path).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// Records a completed run. History is advisory: a read or write failure never aborts a
    /// cleanup and a blocked file is never overwritten.
    ///
    /// # Errors
    ///
    /// Returns [`HistoryNotice::Blocked`] when the existing file cannot be read or is newer and
    /// [`HistoryNotice::WriteFailed`] when the new file cannot be written.
    pub fn add(&self, report: &CleanupReport) -> Result<(), HistoryNotice> {
        let mut guard = self.lock();
        let mut entries = self.read_locked(&mut guard);
        if guard.blocked {
            return Err(HistoryNotice::Blocked);
        }
        entries.insert(0, CleanupHistoryEntry::from_report(report));
        entries.truncate(MAXIMUM_ENTRIES);
        let json = write_list(&entries).map_err(|_| HistoryNotice::WriteFailed)?;
        if let Some(directory) = self.path.parent() {
            fs::create_dir_all(directory).map_err(|_| HistoryNotice::WriteFailed)?;
        }
        let temporary = self.path.with_extension("json.tmp");
        fs::write(&temporary, json).map_err(|_| HistoryNotice::WriteFailed)?;
        fs::rename(&temporary, &self.path).map_err(|_| HistoryNotice::WriteFailed)?;
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HistoryState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn read_locked(&self, state: &mut HistoryState) -> Vec<CleanupHistoryEntry> {
        if !self.path.is_file() {
            return Vec::new();
        }
        let Ok(json) = fs::read_to_string(&self.path) else {
            state.blocked = true;
            return Vec::new();
        };
        match read_list::<CleanupHistoryEntry>(&json) {
            Ok((_, entries)) => entries,
            Err(ListError::Newer | ListError::Shape) => {
                state.blocked = true;
                Vec::new()
            }
        }
    }
}
