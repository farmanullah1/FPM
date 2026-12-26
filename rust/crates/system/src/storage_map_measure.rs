// SPDX-License-Identifier: GPL-3.0-or-later
//! Storage map folder measurement helpers (card V10-R3-04): read-only metadata walk.

use std::fs;
use std::path::Path;

use crate::storage_map::{StorageFolderItem, classify_folder};

/// Folder depth measured below each top folder (`AnalyzeStorageMapAsync`).
pub const MEASURE_DEPTH: u32 = 2;

fn calculate_directory_size(dir: &Path, max_depth: u32) -> i64 {
    if max_depth == 0 {
        return 0;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut size: i64 = 0;
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if is_reparse_point(&metadata) {
            continue;
        }
        if file_type.is_dir() {
            size = size.saturating_add(calculate_directory_size(&entry.path(), max_depth - 1));
        } else if file_type.is_file() {
            size = size.saturating_add(i64::try_from(metadata.len()).unwrap_or(i64::MAX));
        }
    }
    size
}

fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Measures the largest folders under `drive_root` (`AnalyzeStorageMapAsync`). Read failures leave
/// that folder out instead of inventing a size; the call itself does not fail.
#[must_use]
pub fn measure_storage_map(drive_root: &str, top_count: usize) -> Vec<StorageFolderItem> {
    let root = Path::new(drive_root);
    if !root.is_dir() {
        return Vec::new();
    }
    let total_drive_bytes = drive_total_bytes(drive_root).unwrap_or(1).max(1);
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() || file_type.is_symlink() {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if is_reparse_point(&metadata) {
            continue;
        }
        let bytes = calculate_directory_size(&entry.path(), MEASURE_DEPTH);
        if bytes <= 0 {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let category = classify_folder(&name);
        let percent = percent_of_drive(bytes, total_drive_bytes);
        results.push(StorageFolderItem::new(
            &name,
            &entry.path().to_string_lossy(),
            bytes,
            category,
            percent,
        ));
    }
    results.sort_by_key(|left| std::cmp::Reverse(left.bytes));
    results.truncate(top_count);
    results
}

fn drive_total_bytes(path: &str) -> Option<i64> {
    #[cfg(windows)]
    {
        fpm_win::disk_space(path)
            .ok()
            .map(|space| i64::try_from(space.total).unwrap_or(i64::MAX))
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

/// Percent of the drive for a map or treemap item, rounded to one decimal with ties to even.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn percent_of_drive(bytes: i64, total_drive_bytes: i64) -> f64 {
    let total = if total_drive_bytes > 0 {
        total_drive_bytes
    } else {
        1
    };
    let percent = (bytes as f64) / (total as f64) * 100.0;
    (percent * 10.0).round_ties_even() / 10.0
}
