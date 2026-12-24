// SPDX-License-Identifier: GPL-3.0-or-later
//! Actual file deletion for one approved cleanup row (card V10-R2-03).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::execute_item::result;
use crate::executor::{CleanupLog, ElevatedCleaner, Executor, FreeSpaceProbe, RecycleBinControl};
use crate::format::format_bytes;
use crate::plan::CleanupPlanItem;
use crate::probes::ProcessProbe;
use crate::report::CleanupItemResult;
use crate::safety::Whitelist;
use crate::scanner::{collect_files, is_reparse, is_system, measure_at};
use crate::text::{CleanupItemOutcome, group_digits};

const NO_MATCH_MESSAGE: &str = "Nothing matched the rule at execution time; the folder was already clean or changed since the scan.";
const PROTECTED_MESSAGE: &str = "Skipped: the safety guard refused the files in this folder.";
const ELEVATION_MESSAGE: &str = "Skipped: administrator rights are required for these files.";
const LOCKED_MESSAGE: &str = "Skipped: the files are in use by another process.";
const FAILED_MESSAGE: &str = "No file could be removed; see the cleanup log for details.";

#[derive(Default)]
struct Skips {
    locked: u32,
    protected: u32,
    elevation: u32,
    failed: u32,
}

impl Skips {
    fn total(&self) -> u32 {
        self.locked + self.protected + self.elevation + self.failed
    }
}

impl<W, R, P, F, E, L> Executor<'_, W, R, P, F, E, L>
where
    W: Whitelist,
    R: RecycleBinControl,
    P: ProcessProbe,
    F: FreeSpaceProbe,
    E: ElevatedCleaner,
    L: CleanupLog,
{
    #[allow(clippy::too_many_lines)]
    pub(crate) fn delete_contents(
        &mut self,
        item: &CleanupPlanItem,
        dry_run: bool,
        now: SystemTime,
    ) -> CleanupItemResult {
        let mut deleted_bytes = 0_u64;
        let mut deleted_files = 0_u32;
        let mut eligible = 0_u32;
        let mut skips = Skips::default();
        let cutoff = now
            .checked_sub(Duration::from_secs(
                u64::from(item.minimum_age_minutes) * 60,
            ))
            .unwrap_or(UNIX_EPOCH);

        for root in &item.roots {
            if !Path::new(root).is_dir() {
                continue;
            }
            let root_verdict = self.guard.evaluate_root(root, &item.roots);
            if !root_verdict.is_allowed() {
                skips.protected += 1;
                self.log.write_item(
                    item,
                    CleanupItemOutcome::SkippedProtected,
                    0,
                    &format!("root refused: {}", root_verdict.reason()),
                );
                continue;
            }

            for file in collect_files(root) {
                if file.modified > cutoff {
                    continue;
                }
                eligible += 1;
                let full = file.path.to_string_lossy().into_owned();
                let verdict = self.guard.evaluate(&full, &item.roots);
                if !verdict.is_allowed() {
                    skips.protected += 1;
                    continue;
                }
                if dry_run {
                    deleted_bytes = deleted_bytes.saturating_add(file.len);
                    deleted_files = deleted_files.saturating_add(1);
                    continue;
                }
                let size = file.len;
                match remove_file(&file.path) {
                    Ok(()) => {
                        deleted_bytes = deleted_bytes.saturating_add(size);
                        deleted_files = deleted_files.saturating_add(1);
                    }
                    Err(error) => skips.record(&error),
                }
            }
        }

        if !dry_run {
            for root in &item.roots {
                self.delete_empty_subfolders(root, item);
            }
        }

        let remaining_bytes = if dry_run {
            0
        } else {
            measure_at(&item.roots, 0, &[], now).bytes
        };
        let handled_files = deleted_files;
        let skip_total = skips.total();
        let deleted_text = format_bytes(i64::try_from(deleted_bytes).unwrap_or(i64::MAX));

        let (outcome, message) = if dry_run {
            (
                CleanupItemOutcome::DryRun,
                format!(
                    "Dry run: {deleted_text} across {} file(s) would be removed. Nothing was removed.",
                    group_digits(u64::from(deleted_files))
                ),
            )
        } else if eligible == 0 && skip_total == 0 {
            (CleanupItemOutcome::Deleted, NO_MATCH_MESSAGE.to_owned())
        } else if handled_files > 0 && skip_total > 0 {
            (
                CleanupItemOutcome::PartiallyDeleted,
                format!(
                    "{deleted_text} removed from {} file(s); {} skipped.",
                    group_digits(u64::from(deleted_files)),
                    group_digits(u64::from(skip_total))
                ),
            )
        } else if handled_files > 0 {
            (
                CleanupItemOutcome::Deleted,
                format!(
                    "{deleted_text} removed from {} file(s).",
                    group_digits(u64::from(deleted_files))
                ),
            )
        } else if skips.protected > 0 {
            (
                CleanupItemOutcome::SkippedProtected,
                PROTECTED_MESSAGE.to_owned(),
            )
        } else if skips.elevation > 0 {
            (
                CleanupItemOutcome::SkippedElevation,
                ELEVATION_MESSAGE.to_owned(),
            )
        } else if skips.locked > 0 {
            (CleanupItemOutcome::SkippedLocked, LOCKED_MESSAGE.to_owned())
        } else {
            (CleanupItemOutcome::Failed, FAILED_MESSAGE.to_owned())
        };

        self.log.write_item(
            item,
            outcome,
            if dry_run { 0 } else { deleted_bytes },
            &message,
        );
        result(
            item,
            outcome,
            if dry_run { 0 } else { deleted_bytes },
            if dry_run { 0 } else { deleted_files },
            skip_total,
            remaining_bytes,
            &message,
        )
    }

    fn delete_empty_subfolders(&self, root: &str, item: &CleanupPlanItem) {
        let mut directories: Vec<PathBuf> = Vec::new();
        let mut stack = vec![PathBuf::from(root)];
        while let Some(directory) = stack.pop() {
            let Ok(read) = fs::read_dir(&directory) else {
                continue;
            };
            for entry in read.flatten() {
                let Ok(metadata) = entry.metadata() else {
                    continue;
                };
                if is_reparse(&metadata) || is_system(&metadata) {
                    continue;
                }
                if metadata.is_dir() {
                    let path = entry.path();
                    directories.push(path.clone());
                    stack.push(path);
                }
            }
        }
        directories.sort_by_key(|path| std::cmp::Reverse(path.to_string_lossy().len()));
        for directory in directories {
            let text = directory.to_string_lossy().into_owned();
            if !self.guard.evaluate(&text, &item.roots).is_allowed() {
                continue;
            }
            let empty = fs::read_dir(&directory).is_ok_and(|mut entries| entries.next().is_none());
            if empty {
                let _ = fs::remove_dir(&directory);
            }
        }
    }
}

// The C# oracle clears the Windows ReadOnly attribute to Normal before deleting a file; the
// equivalent safe Rust call clears the readonly bit, which the lint flags only on Unix semantics.
#[allow(clippy::permissions_set_readonly_false)]
fn remove_file(path: &Path) -> std::io::Result<()> {
    let metadata = fs::metadata(path)?;
    if metadata.permissions().readonly() {
        let mut permissions = metadata.permissions();
        permissions.set_readonly(false);
        fs::set_permissions(path, permissions)?;
    }
    fs::remove_file(path)
}

impl Skips {
    fn record(&mut self, error: &std::io::Error) {
        if error.kind() == std::io::ErrorKind::PermissionDenied || error.raw_os_error() == Some(5) {
            self.elevation += 1;
        } else {
            self.locked += 1;
        }
    }
}
