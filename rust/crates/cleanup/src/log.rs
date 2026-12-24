// SPDX-License-Identifier: GPL-3.0-or-later
//! Append-only cleanup audit log (card V10-R2-03), ported from C# `CleanupLog`.
//!
//! One UTF-8 line per item in `cleanup_log.txt`, rotated at 5 MB to `cleanup_log.1.txt`. A log
//! failure never aborts a cleanup; the production caller places the file in the FPM data folder.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::executor::CleanupLog;
use crate::format::format_bytes;
use crate::plan::CleanupPlanItem;
use crate::text::CleanupItemOutcome;

/// Maximum log size before rotation, matching C# `CleanupLog.MaxBytes`.
const MAX_BYTES: u64 = 5 * 1024 * 1024;
/// Audit log file name.
pub const LOG_FILE_NAME: &str = "cleanup_log.txt";

/// File-backed audit log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCleanupLog {
    folder: PathBuf,
}

impl FileCleanupLog {
    /// Creates a log that appends `cleanup_log.txt` inside `folder`.
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Full path of the active log file.
    #[must_use]
    pub fn file_path(&self) -> PathBuf {
        self.folder.join(LOG_FILE_NAME)
    }

    fn append(&self, message: &str) {
        let _ = self.try_append(message);
    }

    fn try_append(&self, message: &str) -> std::io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        self.rotate_if_needed()?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.file_path())?;
        writeln!(file, "{message}")
    }

    fn rotate_if_needed(&self) -> std::io::Result<()> {
        let Ok(metadata) = fs::metadata(self.file_path()) else {
            return Ok(());
        };
        if metadata.len() <= MAX_BYTES {
            return Ok(());
        }
        let previous = self.folder.join("cleanup_log.1.txt");
        let _ = fs::remove_file(&previous);
        fs::rename(self.file_path(), &previous)
    }
}

impl CleanupLog for FileCleanupLog {
    fn write_item(
        &mut self,
        item: &CleanupPlanItem,
        outcome: CleanupItemOutcome,
        bytes: u64,
        detail: &str,
    ) {
        let paths = if item.roots.is_empty() {
            "Recycle Bin".to_owned()
        } else {
            item.roots.join(" | ")
        };
        let line = format!(
            "{}\t#{}\t{}\t{}\t{}\t{}\t{}",
            timestamp(SystemTime::now()),
            item.number,
            item.rule_id,
            paths,
            format_bytes(i64::try_from(bytes).unwrap_or(i64::MAX)),
            outcome.outcome_text(),
            detail
        );
        self.append(&line);
    }

    fn write_line(&mut self, message: &str) {
        self.append(message);
    }
}

/// Local `yyyy-MM-dd HH:mm:ss` timestamp, falling back to UTC outside Windows.
#[must_use]
pub fn timestamp(time: SystemTime) -> String {
    #[cfg(windows)]
    if let Ok(text) = fpm_win::local_timestamp(time) {
        return text;
    }
    utc_timestamp(time)
}

fn utc_timestamp(time: SystemTime) -> String {
    let seconds = time
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |value| value.as_secs());
    let day = crate::text::utc_date(time);
    let secs = seconds % 86_400;
    format!(
        "{day} {:02}:{:02}:{:02}",
        secs / 3_600,
        (secs % 3_600) / 60,
        secs % 60
    )
}

/// Directory used for the production cleanup log inside `data_dir`.
#[must_use]
pub fn log_folder(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}
