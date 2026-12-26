// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe-tier temporary-file cleaner ported from C# `TempFileCleaner.CleanSafeUserTemp` (card
//! V10-R3-03). Only files older than 48 hours in the user's own temp folders are considered;
//! reparse points, system files and inaccessible folders are skipped. Boost calls this only after
//! an explicit manual press and a consent decision that allows it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MINIMUM_AGE_SECONDS: u64 = 48 * 60 * 60;
const MAX_FILES_PER_ROOT: usize = 250_000;

/// Clean safe-tier user temporary files older than 48 hours and return the bytes removed.
#[must_use]
pub fn clean_safe_user_temp() -> i64 {
    let roots = temp_roots(true);
    clean_temp_roots(&roots, SystemTime::now())
}

/// Measure the reclaimable temporary bytes without deleting anything, matching C#
/// `TempFileCleaner.GetReclaimableBytes` (user temp, legacy user temp and machine temp).
#[must_use]
pub fn reclaimable_temp_bytes() -> i64 {
    let roots = temp_roots(false);
    measure_temp_roots(&roots, SystemTime::now())
}

/// Cleans the given temp roots relative to `now`; exposed for tests with an isolated folder.
#[must_use]
pub fn clean_temp_roots(roots: &[PathBuf], now: SystemTime) -> i64 {
    let cutoff = cutoff(now);
    let mut total = 0_i64;
    for root in roots {
        total = total.saturating_add(collect_root(root, cutoff, true));
    }
    total
}

/// Measures the given temp roots relative to `now`; exposed for tests with an isolated folder.
#[must_use]
pub fn measure_temp_roots(roots: &[PathBuf], now: SystemTime) -> i64 {
    let cutoff = cutoff(now);
    let mut total = 0_i64;
    for root in roots {
        total = total.saturating_add(collect_root(root, cutoff, false));
    }
    total
}

fn cutoff(now: SystemTime) -> SystemTime {
    now.checked_sub(Duration::from_secs(MINIMUM_AGE_SECONDS))
        .unwrap_or(UNIX_EPOCH)
}

fn temp_roots(user_only: bool) -> Vec<PathBuf> {
    let mut roots = vec![std::env::temp_dir()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
        let legacy = PathBuf::from(local).join("Temp");
        if !roots.contains(&legacy) {
            roots.push(legacy);
        }
    }
    if !user_only
        && let Some(windows) = std::env::var_os("WINDIR").filter(|value| !value.is_empty())
    {
        let machine = PathBuf::from(windows).join("Temp");
        if !roots.contains(&machine) {
            roots.push(machine);
        }
    }
    roots
}

fn collect_root(root: &Path, cutoff: SystemTime, delete: bool) -> i64 {
    if !root.is_dir() || is_skipped(root) {
        return 0;
    }
    let mut total = 0_i64;
    let mut seen = 0_usize;
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            if seen >= MAX_FILES_PER_ROOT {
                return total;
            }
            let path = entry.path();
            if is_skipped(&path) {
                continue;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                pending.push(path);
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            seen += 1;
            if let Some(size) = handle_file(&path, cutoff, delete) {
                total = total.saturating_add(size);
            }
        }
    }
    total
}

#[allow(clippy::permissions_set_readonly_false)]
fn handle_file(path: &Path, cutoff: SystemTime, delete: bool) -> Option<i64> {
    let metadata = fs::symlink_metadata(path).ok()?;
    if is_system_or_reparse(&metadata) {
        return None;
    }
    let length = i64::try_from(metadata.len()).unwrap_or(i64::MAX);
    if length == 0 {
        return None;
    }
    let modified = metadata.modified().ok()?;
    if modified > cutoff {
        return None;
    }
    if !delete {
        return Some(length);
    }
    if metadata.permissions().readonly() {
        let mut permissions = metadata.permissions();
        permissions.set_readonly(false);
        fs::set_permissions(path, permissions).ok()?;
    }
    fs::remove_file(path).ok()?;
    Some(length)
}

fn is_skipped(path: &Path) -> bool {
    fs::symlink_metadata(path).map_or(true, |metadata| is_system_or_reparse(&metadata))
}

#[cfg(windows)]
fn is_system_or_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & (FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
fn is_system_or_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}
