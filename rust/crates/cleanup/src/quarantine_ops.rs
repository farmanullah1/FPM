// SPDX-License-Identifier: GPL-3.0-or-later
//! Quarantine restore and retention purge (card V10-R2-04), ported from C#
//! `QuarantineService.Restore` and `Purge`.
//!
//! Restore refuses to overwrite anything and checks the recorded SHA-256 before moving the
//! file back. Purge removes expired entries and the oldest entries above the size limit, and
//! drops a tampered manifest record without touching anything outside `files`.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::quarantine::QuarantineService;
use crate::quarantine_fs::{
    full_path, is_forbidden_location, is_inside, join_relative, move_file, try_hash, write_manifest,
};
use crate::quarantine_models::{OperationResult, QuarantineEntry, QuarantinePurgeResult};

impl QuarantineService {
    /// Restores one entry to its original path. Refuses to overwrite anything and checks the
    /// recorded SHA-256 before moving the file back.
    #[must_use]
    pub fn restore(&self, entry_id: &str) -> OperationResult {
        if entry_id.trim().is_empty() {
            return OperationResult::fail("No quarantine entry was selected.");
        }
        let _guard = self.lock();
        let mut entries = match self.read_manifest(true) {
            Ok(entries) => entries,
            Err(error) => {
                return OperationResult::fail(format!(
                    "The quarantine manifest could not be read: {error}"
                ));
            }
        };
        let Some(position) = entries
            .iter()
            .position(|entry| entry.id.eq_ignore_ascii_case(entry_id))
        else {
            return OperationResult::fail("That quarantine entry is no longer recorded.");
        };
        let entry = entries[position].clone();
        let stored_full = join_relative(&self.root, &entry.stored_path);
        let Some(stored_full) = full_path(&stored_full.to_string_lossy()) else {
            return OperationResult::fail("The quarantine path is not valid.");
        };
        let files_root = self.root.join("files");
        if !is_inside(
            &stored_full.to_string_lossy(),
            &files_root.to_string_lossy(),
        ) {
            return OperationResult::fail(
                "The manifest entry points outside the quarantine folder. Nothing was restored.",
            );
        }
        if !stored_full.is_file() {
            return OperationResult::fail("The quarantined file is missing. Nothing was restored.");
        }
        let Some(original) = full_path(&entry.original_path) else {
            return OperationResult::fail("The recorded original path is not valid.");
        };
        let original_text = original.to_string_lossy().into_owned();
        if original.is_file() {
            return OperationResult::fail(format!(
                "The original location is occupied by a newer file: {original_text}. Nothing was overwritten."
            ));
        }
        if original.is_dir() {
            return OperationResult::fail(format!(
                "The original location is now a folder: {original_text}. Nothing was overwritten."
            ));
        }
        if is_inside(&original_text, &self.root.to_string_lossy())
            || is_forbidden_location(&original_text, &self.forbidden_roots)
        {
            return OperationResult::fail(
                "The recorded destination is not a location this app restores to. Nothing was restored.",
            );
        }
        if !entry.sha256.is_empty() {
            let actual = try_hash(&stored_full, u64::MAX);
            if !actual.eq_ignore_ascii_case(&entry.sha256) {
                return OperationResult::fail(
                    "The quarantined copy does not match its recorded SHA-256. Nothing was restored.",
                );
            }
        }
        if let Some(parent) = original.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return OperationResult::fail(format!("Could not restore {original_text}: {error}"));
        }
        if let Err(error) = move_file(&stored_full, &original) {
            return OperationResult::fail(format!("Could not restore {original_text}: {error}"));
        }
        entries.remove(position);
        let _ = write_manifest(&self.manifest_path(), &entries);
        remove_empty_folders(&self.root);
        OperationResult::ok(format!("Restored {original_text} from quarantine."))
    }

    /// Removes entries older than the retention and the oldest entries above the size limit.
    #[must_use]
    pub fn purge(&self, retention: Duration, maximum_bytes: u64) -> QuarantinePurgeResult {
        let _guard = self.lock();
        let Ok(mut entries) = self.read_manifest(false) else {
            return QuarantinePurgeResult {
                entries_removed: 0,
                bytes_removed: 0,
            };
        };
        let cutoff = SystemTime::now()
            .checked_sub(retention)
            .unwrap_or(UNIX_EPOCH);
        let mut remaining: u64 = entries.iter().map(|entry| entry.bytes).sum();
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by_key(|index| entries[*index].quarantined_utc);
        let mut removed_ids: Vec<String> = Vec::new();
        let mut removed = 0_u32;
        let mut removed_bytes = 0_u64;
        for index in order {
            let entry = entries[index].clone();
            let expired = entry.quarantined_utc < cutoff;
            let over_size = remaining > maximum_bytes;
            if !expired && !over_size {
                continue;
            }
            if !self.try_delete_stored_file(&entry) {
                continue;
            }
            remaining = remaining.saturating_sub(entry.bytes);
            removed += 1;
            removed_bytes = removed_bytes.saturating_add(entry.bytes);
            removed_ids.push(entry.id);
        }
        if removed > 0 {
            entries.retain(|entry| !removed_ids.contains(&entry.id));
            let _ = write_manifest(&self.manifest_path(), &entries);
            remove_empty_folders(&self.root);
        }
        QuarantinePurgeResult {
            entries_removed: removed,
            bytes_removed: removed_bytes,
        }
    }

    fn try_delete_stored_file(&self, entry: &QuarantineEntry) -> bool {
        let full = join_relative(&self.root, &entry.stored_path);
        let Some(full) = full_path(&full.to_string_lossy()) else {
            return true;
        };
        let files_root = self.root.join("files");
        if !is_inside(&full.to_string_lossy(), &files_root.to_string_lossy()) {
            // A tampered record is dropped without touching anything.
            return true;
        }
        if !full.is_file() {
            return true;
        }
        if let Ok(metadata) = fs::metadata(&full) {
            let mut permissions = metadata.permissions();
            if permissions.readonly() {
                #[allow(clippy::permissions_set_readonly_false)]
                permissions.set_readonly(false);
                let _ = fs::set_permissions(&full, permissions);
            }
        }
        fs::remove_file(&full).is_ok()
    }
}

fn remove_empty_folders(root: &std::path::Path) {
    let files_root = root.join("files");
    if !files_root.is_dir() {
        return;
    }
    let mut directories: Vec<PathBuf> = Vec::new();
    let mut stack = vec![files_root];
    while let Some(directory) = stack.pop() {
        let Ok(read) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in read.flatten() {
            if entry.path().is_dir() {
                directories.push(entry.path());
                stack.push(entry.path());
            }
        }
    }
    directories.sort_by_key(|path| std::cmp::Reverse(path.to_string_lossy().len()));
    for directory in directories {
        let empty = fs::read_dir(&directory).is_ok_and(|mut entries| entries.next().is_none());
        if empty {
            let _ = fs::remove_dir(&directory);
        }
    }
}
