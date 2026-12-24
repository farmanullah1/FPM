// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only cleanup scanner (card V10-R2-02). Mirrors `CleanupScanner` in the C# oracle:
//! enumerates rule roots, reads lengths and timestamps and never deletes, moves or calls a
//! shell API.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::catalog::{Action, Confidence, Rule, RuleCatalog, Tier};
use crate::probes::{ProcessProbe, RecycleBinProbe};
#[cfg(windows)]
use crate::probes::{WindowsProcessProbe, WindowsRecycleBinProbe};
use crate::safety::Whitelist;

/// Maximum files measured per root, matching C# `MaxFilesPerRoot`.
const MAX_FILES_PER_ROOT: usize = 250_000;
/// Maximum top-level subfolders counted per root, matching C# `MaxTopLevelSubfolders`.
const MAX_TOP_LEVEL_SUBFOLDERS: usize = 5_000;
/// Windows reparse-point attribute (`FILE_ATTRIBUTE_REPARSE_POINT`).
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
/// Windows system-file attribute (`FILE_ATTRIBUTE_SYSTEM`).
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x0004;

/// What one measurement found under a rule's roots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measurement {
    /// Sum of file lengths in bytes.
    pub bytes: u64,
    /// Number of files included.
    pub file_count: u32,
    /// Number of top-level subfolders under the roots.
    pub folder_count: u32,
    /// Oldest included write time.
    pub oldest: Option<SystemTime>,
    /// Newest included write time.
    pub newest: Option<SystemTime>,
}

/// One measured row in a cleanup scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanCandidate {
    /// 1-based row number in catalog order.
    pub number: usize,
    /// Rule that produced the row.
    pub rule: Rule,
    /// Existing roots that are not whitelisted.
    pub roots: Vec<String>,
    /// Measured bytes.
    pub bytes: u64,
    /// Measured file count.
    pub file_count: u32,
    /// Measured top-level subfolder count.
    pub folder_count: u32,
    /// Oldest included write time.
    pub oldest_write: Option<SystemTime>,
    /// Newest included write time.
    pub newest_write: Option<SystemTime>,
    /// True when the row is ticked after the scan (Safe tier, app not running).
    pub is_selected: bool,
    /// True when a required application is running.
    pub is_running: bool,
}

/// Everything one read-only scan found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanResult {
    /// Measured rows in catalog order.
    pub items: Vec<ScanCandidate>,
    /// Discovery notes from the catalog.
    pub notes: Vec<String>,
}

impl ScanCandidate {
    /// Row title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.rule.name
    }

    /// Confidence label ("Verified", "Probable", "Unverified").
    #[must_use]
    pub fn confidence_text(&self) -> &'static str {
        match self.rule.confidence {
            Confidence::Verified => "Verified",
            Confidence::Probable => "Probable",
            Confidence::Unverified => "Unverified",
        }
    }
}

/// Measures files under `roots` using the current clock.
#[must_use]
pub fn measure(roots: &[String], minimum_age_minutes: u32, extensions: &[String]) -> Measurement {
    measure_at(roots, minimum_age_minutes, extensions, SystemTime::now())
}

/// Measures files under `roots` as of `now`. Only files written at or before
/// `now - minimum_age_minutes` and matching `extensions` (when non-empty) are counted.
#[must_use]
pub fn measure_at(
    roots: &[String],
    minimum_age_minutes: u32,
    extensions: &[String],
    now: SystemTime,
) -> Measurement {
    let age = Duration::from_secs(u64::from(minimum_age_minutes) * 60);
    let cutoff = now.checked_sub(age).unwrap_or(SystemTime::UNIX_EPOCH);
    let filter = !extensions.is_empty();
    let extensions: Vec<String> = extensions.iter().map(|ext| ext.to_lowercase()).collect();

    let mut measurement = Measurement {
        bytes: 0,
        file_count: 0,
        folder_count: 0,
        oldest: None,
        newest: None,
    };
    let mut files: u32 = 0;

    for root in roots {
        for file in collect_files(root) {
            let modified = file.modified;
            if modified > cutoff {
                continue;
            }
            if filter {
                let ext = extension_of(&file.name);
                if !extensions.contains(&ext) {
                    continue;
                }
            }
            measurement.bytes = measurement.bytes.saturating_add(file.len);
            files = files.saturating_add(1);
            if measurement.oldest.is_none_or(|oldest| modified < oldest) {
                measurement.oldest = Some(modified);
            }
            if measurement.newest.is_none_or(|newest| modified > newest) {
                measurement.newest = Some(modified);
            }
        }
        let folders = count_top_level_subfolders(root);
        measurement.folder_count = measurement.folder_count.saturating_add(folders);
    }
    measurement.file_count = files;
    measurement
}

/// Runs a read-only scan over `catalog` using the given probes and the current clock.
#[must_use]
pub fn scan<W, R, P>(
    catalog: &RuleCatalog,
    whitelist: &W,
    recycle_bin: &R,
    processes: &P,
) -> ScanResult
where
    W: Whitelist,
    R: RecycleBinProbe,
    P: ProcessProbe,
{
    scan_at(
        catalog,
        whitelist,
        recycle_bin,
        processes,
        SystemTime::now(),
    )
}

/// Runs a read-only scan over `catalog` with the production Windows probes and current time.
#[cfg(windows)]
#[must_use]
pub fn scan_system<W: Whitelist>(catalog: &RuleCatalog, whitelist: &W) -> ScanResult {
    scan(
        catalog,
        whitelist,
        &WindowsRecycleBinProbe,
        &WindowsProcessProbe,
    )
}

/// Runs a read-only scan over `catalog` using the given probes as of `now`.
///
/// Mirrors the C# `CleanupScanner.Scan`: the Recycle Bin is measured once before the rule pass
/// and becomes one row attached to the first `EmptyRecycleBin` rule (always ticked); measured
/// rules stay in catalog order and are renumbered from 1.
#[must_use]
pub fn scan_at<W, R, P>(
    catalog: &RuleCatalog,
    whitelist: &W,
    recycle_bin: &R,
    processes: &P,
    now: SystemTime,
) -> ScanResult
where
    W: Whitelist,
    R: RecycleBinProbe,
    P: ProcessProbe,
{
    let recycle_bytes = recycle_bin.size();
    let mut items: Vec<(usize, ScanCandidate)> = Vec::new();

    if recycle_bytes > 0
        && let Some((index, rule)) = catalog
            .rules()
            .iter()
            .enumerate()
            .find(|(_, rule)| rule.action == Action::EmptyRecycleBin)
    {
        items.push((
            index,
            ScanCandidate {
                number: 0,
                rule: rule.clone(),
                roots: Vec::new(),
                bytes: recycle_bytes,
                file_count: 0,
                folder_count: 0,
                oldest_write: None,
                newest_write: None,
                is_selected: true,
                is_running: false,
            },
        ));
    }

    for (index, rule) in catalog.rules().iter().enumerate() {
        if rule.action == Action::EmptyRecycleBin {
            continue;
        }

        let roots = dedupe_ci(
            rule.roots
                .iter()
                .filter(|root| Path::new(root.as_str()).is_dir())
                .filter(|root| !whitelist.is_whitelisted(root))
                .cloned()
                .collect(),
        );
        if roots.is_empty() {
            continue;
        }
        let measured = measure_at(&roots, rule.minimum_age_minutes, &rule.extensions, now);
        if measured.bytes == 0 && measured.file_count == 0 {
            continue;
        }
        let running = rule.requires_app_closed
            && rule
                .process_name
                .as_deref()
                .is_some_and(|name| !name.trim().is_empty() && processes.is_running(name));
        items.push((
            index,
            ScanCandidate {
                number: 0,
                rule: rule.clone(),
                roots,
                bytes: measured.bytes,
                file_count: measured.file_count,
                folder_count: measured.folder_count,
                oldest_write: measured.oldest,
                newest_write: measured.newest,
                is_selected: rule.tier == Tier::Safe && !running,
                is_running: running,
            },
        ));
    }

    items.sort_by_key(|(index, _)| *index);
    let items = items
        .into_iter()
        .enumerate()
        .map(|(offset, (_, mut item))| {
            item.number = offset + 1;
            item
        })
        .collect();

    ScanResult {
        items,
        notes: catalog.notes().to_vec(),
    }
}

/// One file found while walking a rule root; shared by the scanner and the executor.
pub(crate) struct FileEntry {
    pub(crate) path: PathBuf,
    pub(crate) name: String,
    pub(crate) len: u64,
    pub(crate) modified: SystemTime,
}

pub(crate) fn collect_files(root: &str) -> Vec<FileEntry> {
    let mut out = Vec::new();
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(directory) = stack.pop() {
        if out.len() >= MAX_FILES_PER_ROOT {
            break;
        }
        let Ok(read) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in read.flatten() {
            if out.len() >= MAX_FILES_PER_ROOT {
                break;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if is_reparse(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                if !is_system(&metadata) {
                    stack.push(entry.path());
                }
                continue;
            }
            if !metadata.is_file() || is_system(&metadata) {
                continue;
            }
            let Ok(modified) = metadata.modified() else {
                continue;
            };
            out.push(FileEntry {
                path: entry.path(),
                name: entry.file_name().to_string_lossy().into_owned(),
                len: metadata.len(),
                modified,
            });
        }
    }
    out
}

fn count_top_level_subfolders(root: &str) -> u32 {
    let Ok(read) = std::fs::read_dir(root) else {
        return 0;
    };
    // C# `Directory.EnumerateDirectories(root).Take(5000).Count()` counts immediate child
    // folders (including reparse points) after filtering out files, then caps the count.
    let count = read
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .take(MAX_TOP_LEVEL_SUBFOLDERS)
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(windows)]
pub(crate) fn is_reparse(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
pub(crate) fn is_reparse(metadata: &std::fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(windows)]
pub(crate) fn is_system(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    (metadata.file_attributes() & FILE_ATTRIBUTE_SYSTEM) != 0
}

#[cfg(not(windows))]
pub(crate) fn is_system(_metadata: &std::fs::Metadata) -> bool {
    false
}

fn extension_of(name: &str) -> String {
    match name.rfind('.') {
        Some(index) if index != name.len().saturating_sub(1) => name[index..].to_lowercase(),
        _ => String::new(),
    }
}

fn dedupe_ci(values: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        if seen.insert(value.to_lowercase()) {
            out.push(value);
        }
    }
    out
}
