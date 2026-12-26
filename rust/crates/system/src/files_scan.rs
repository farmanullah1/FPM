// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only file scans for the Files page (card V10-R3-04), ported from `StorageAnalyzer`,
//! `FilesPageViewModel.Scans` and `DuplicateFinderService`. Nothing here deletes or moves a file.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::files_logic::{DuplicateGroup, FileItem};
use crate::files_ordering::{downloads_detail, large_detail, order_downloads};
use crate::files_rules::{
    classify_large_file, file_name, has_extracted_sibling, is_installer, parent_dir,
};

/// File-count cap for the large-file walk (`SafeFileSystem.EnumerateFiles`).
pub const LARGE_FILE_CAP: usize = 400_000;
/// File-count cap for the duplicate walk (`DuplicateFinderService`).
pub const DUPLICATE_FILE_CAP: usize = 80_000;
/// Largest number of duplicate groups kept.
pub const DUPLICATE_GROUP_LIMIT: usize = 100;
/// Largest number of large files kept.
pub const LARGE_RESULT_LIMIT: usize = 200;
/// Buffer size for the SHA-256 stream.
const HASH_BUFFER: usize = 1024 * 1024;

/// Seconds since the Unix epoch (negative before it).
#[must_use]
pub fn unix_secs(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX),
        Err(error) => -i64::try_from(error.duration().as_secs()).unwrap_or(i64::MAX),
    }
}

fn modified_secs(metadata: &fs::Metadata) -> i64 {
    metadata.modified().map_or(0, unix_secs)
}

fn is_reparse_or_system(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        let attributes = metadata.file_attributes();
        // FILE_ATTRIBUTE_REPARSE_POINT (0x400) and FILE_ATTRIBUTE_SYSTEM (0x4).
        attributes & 0x404 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Scans the top level of Downloads (read-only), mirroring `ScanDownloadsAsync`.
///
/// # Errors
///
/// Returns an error message when the folder cannot be enumerated.
pub fn scan_downloads(folder: &str) -> Result<Vec<FileItem>, String> {
    if !Path::new(folder).is_dir() {
        return Ok(Vec::new());
    }
    let entries = fs::read_dir(folder).map_err(|error| error.to_string())?;
    let directory_exists = |path: &str| Path::new(path).is_dir();
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let path = entry.path().to_string_lossy().into_owned();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let modified = modified_secs(&metadata);
        let installer = is_installer(&path);
        let extracted = has_extracted_sibling(&path, &directory_exists);
        let detail = downloads_detail(modified, extracted);
        items.push(FileItem {
            name: file_name(&path),
            path,
            size_bytes: i64::try_from(metadata.len()).unwrap_or(i64::MAX),
            last_write_unix: modified,
            category: classify_large_file(&entry.path().to_string_lossy()),
            detail_text: detail,
            is_installer: installer,
            is_extracted: extracted,
            selected: false,
        });
    }
    Ok(order_downloads(items))
}

fn collect_files(root: &Path, max_files: usize, out: &mut Vec<(String, u64, i64)>) {
    if out.len() >= max_files {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= max_files {
            return;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if is_reparse_or_system(&metadata) {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            collect_files(&path, max_files, out);
        } else if file_type.is_file() {
            out.push((
                path.to_string_lossy().into_owned(),
                metadata.len(),
                modified_secs(&metadata),
            ));
        }
    }
}

/// Finds files at or above `min_bytes` under `root`, largest first (`StorageAnalyzer`).
#[must_use]
pub fn scan_large_files(root: &str, min_bytes: i64, max_results: usize) -> Vec<FileItem> {
    if !Path::new(root).is_dir() {
        return Vec::new();
    }
    let mut files = Vec::new();
    collect_files(Path::new(root), LARGE_FILE_CAP, &mut files);
    let mut matching: Vec<(String, u64, i64)> = files
        .into_iter()
        .filter(|(_, len, _)| i64::try_from(*len).unwrap_or(i64::MAX) >= min_bytes)
        .collect();
    matching.sort_by_key(|left| std::cmp::Reverse(left.1));
    matching.truncate(max_results);
    matching
        .into_iter()
        .map(|(path, len, modified)| {
            let name = file_name(&path);
            let location = parent_dir(&path);
            let location = if location.is_empty() {
                path.clone()
            } else {
                location
            };
            FileItem {
                category: classify_large_file(&path),
                detail_text: large_detail(&location, modified),
                is_installer: is_installer(&path),
                is_extracted: false,
                name: if name.is_empty() { path.clone() } else { name },
                path,
                size_bytes: i64::try_from(len).unwrap_or(i64::MAX),
                last_write_unix: modified,
                selected: false,
            }
        })
        .collect()
}

fn sha256_hex(path: &str) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; HASH_BUFFER];
    loop {
        let read = file.read(&mut buffer).ok()?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    let mut text = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(text, "{byte:02X}");
    }
    Some(text)
}

fn last_write_of(path: &str) -> i64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .map_or(i64::MAX, unix_secs)
}

/// Finds duplicate groups under `root` (`DuplicateFinderService`): size groups first, then SHA-256.
#[must_use]
pub fn find_duplicates(root: &str, min_bytes: i64) -> Vec<DuplicateGroup> {
    if !Path::new(root).is_dir() {
        return Vec::new();
    }
    let mut files = Vec::new();
    collect_files(Path::new(root), DUPLICATE_FILE_CAP, &mut files);
    let mut by_size: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for (path, len, _) in files {
        if i64::try_from(len).unwrap_or(i64::MAX) < min_bytes {
            continue;
        }
        by_size.entry(len).or_default().push(path);
    }
    let mut groups = Vec::new();
    for (size, candidates) in by_size {
        if candidates.len() <= 1 {
            continue;
        }
        let mut by_hash: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for path in candidates {
            if let Some(hash) = sha256_hex(&path) {
                by_hash.entry(hash).or_default().push(path);
            }
        }
        for (_, duplicates) in by_hash {
            if duplicates.len() <= 1 {
                continue;
            }
            let mut ordered = duplicates;
            ordered.sort_by(|left, right| {
                last_write_of(left)
                    .cmp(&last_write_of(right))
                    .then_with(|| {
                        left.len().cmp(&right.len()).then_with(|| {
                            left.to_ascii_lowercase().cmp(&right.to_ascii_lowercase())
                        })
                    })
            });
            let keep_path = ordered.first().cloned().unwrap_or_default();
            groups.push(DuplicateGroup {
                file_size: i64::try_from(size).unwrap_or(i64::MAX),
                paths: ordered,
                keep_path,
            });
        }
    }
    groups.sort_by_key(|left| std::cmp::Reverse(left.waste_bytes()));
    groups.truncate(DUPLICATE_GROUP_LIMIT);
    groups
}
