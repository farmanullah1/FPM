// SPDX-License-Identifier: GPL-3.0-or-later
//! Ordering, filters, summaries and review texts of the Files page (card V10-R3-04), ported from
//! `FilesPageOrdering`, `FilesPageViewModel` and `FilesPageViewModel.Scans`.

use fpm_core::format_bytes;

use crate::files_logic::{DuplicateGroup, FileItem, format_selection_summary};
use crate::files_rules::{
    DownloadsFilter, LargeFileCategory, LargeFileSort, file_name, is_image_file,
};
use crate::local_time::local_minute_text;

/// Initial status line of the Files page.
pub const INITIAL_STATUS: &str = "Choose a tab to scan Downloads, Large files, or Duplicates.";
/// Summary before a scan has run.
pub const NOT_SCANNED: &str = "Not scanned yet.";
/// Downloads scan progress line.
pub const SCANNING_DOWNLOADS: &str = "Scanning Downloads (read-only)...";
/// Duplicate scan progress line.
pub const SCANNING_DUPLICATES: &str = "Hashing files to find duplicates (read-only)...";
/// Status after a Downloads scan.
pub const DOWNLOADS_COMPLETE: &str = "Downloads scan complete (read-only).";
/// Status after a large-file scan.
pub const LARGE_COMPLETE: &str = "Large-file scan complete (read-only).";
/// Status after a duplicate scan.
pub const DUPLICATES_COMPLETE: &str = "Duplicate scan complete (read-only).";
/// Default large-file threshold (100 MB).
pub const DEFAULT_THRESHOLD_BYTES: i64 = 100 * 1024 * 1024;
/// Minimum size for duplicate candidates (1 MiB).
pub const DUPLICATE_MIN_BYTES: i64 = 1024 * 1024;

/// `LargeThresholdText`: `> 100 MB`.
#[must_use]
pub fn large_threshold_text(bytes: i64) -> String {
    format!("> {}", format_bytes(bytes))
}

/// Large-file scan progress text.
#[must_use]
pub fn scanning_large_text(scan_path: &str, threshold_bytes: i64) -> String {
    format!(
        "Scanning {scan_path} for files {}...",
        large_threshold_text(threshold_bytes)
    )
}

/// Downloads failure summary.
#[must_use]
pub fn downloads_failed_text(message: &str) -> String {
    format!("Downloads scan failed: {message}")
}

/// Large-file failure summary.
#[must_use]
pub fn large_failed_text(message: &str) -> String {
    format!("Large-file scan failed: {message}")
}

/// Duplicate failure summary.
#[must_use]
pub fn duplicates_failed_text(message: &str) -> String {
    format!("Duplicate scan failed: {message}")
}

/// Downloads summary after a scan.
#[must_use]
pub fn downloads_summary(count: usize, total_bytes: i64) -> String {
    if count == 0 {
        "No files found in Downloads.".to_owned()
    } else {
        format!("{count} files · {}", format_bytes(total_bytes))
    }
}

/// Large-file summary after a scan.
#[must_use]
pub fn large_summary(count: usize, total_bytes: i64, threshold_text: &str) -> String {
    if count == 0 {
        format!("No files {threshold_text} found.")
    } else {
        format!("{count} files · {}", format_bytes(total_bytes))
    }
}

/// Duplicate summary after a scan.
#[must_use]
pub fn duplicates_summary(group_count: usize, waste_bytes: i64) -> String {
    if group_count == 0 {
        "No duplicate files were found.".to_owned()
    } else {
        format!(
            "{group_count} duplicate sets · {} wasted",
            format_bytes(waste_bytes)
        )
    }
}

/// Downloads detail line (`Modified yyyy-MM-dd HH:mm`, optional extracted suggestion).
#[must_use]
pub fn downloads_detail(modified_unix: i64, extracted: bool) -> String {
    let stamp = local_minute_text(modified_unix);
    if extracted {
        format!("Modified {stamp} · Extracted folder exists (suggestion)")
    } else {
        format!("Modified {stamp}")
    }
}

/// Large-file detail line (`{location} · modified {stamp}`).
#[must_use]
pub fn large_detail(location: &str, modified_unix: i64) -> String {
    format!("{location} · modified {}", local_minute_text(modified_unix))
}

/// Orders/downloads items by modified time descending, then name ignoring case.
#[must_use]
pub fn order_downloads(items: Vec<FileItem>) -> Vec<FileItem> {
    let mut ordered = items;
    ordered.sort_by(|left, right| {
        right
            .last_write_unix
            .cmp(&left.last_write_unix)
            .then_with(|| {
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase())
            })
    });
    ordered
}

/// Filters Downloads rows with the selected chip.
#[must_use]
pub fn filter_downloads(
    items: &[FileItem],
    filter: DownloadsFilter,
    now_unix: i64,
) -> Vec<FileItem> {
    items
        .iter()
        .filter(|item| {
            let age_days = u32::try_from(now_unix.saturating_sub(item.last_write_unix))
                .map_or(0.0, |seconds| f64::from(seconds) / 86_400.0);
            match filter {
                DownloadsFilter::OlderThan30Days => age_days >= 30.0,
                DownloadsFilter::OlderThan90Days => age_days >= 90.0,
                DownloadsFilter::OlderThan180Days => age_days >= 180.0,
                DownloadsFilter::Installers => item.is_installer,
                DownloadsFilter::ExtractedArchives => item.is_extracted,
                DownloadsFilter::All => true,
            }
        })
        .cloned()
        .collect()
}

/// Sorts large files (`FilesPageOrdering.SortLargeFiles`).
#[must_use]
pub fn sort_large_files(items: &[FileItem], sort: LargeFileSort) -> Vec<FileItem> {
    let mut ordered = items.to_vec();
    ordered.sort_by(|left, right| match sort {
        LargeFileSort::Name => left
            .name
            .to_ascii_lowercase()
            .cmp(&right.name.to_ascii_lowercase())
            .then_with(|| {
                left.path
                    .to_ascii_lowercase()
                    .cmp(&right.path.to_ascii_lowercase())
            }),
        LargeFileSort::Modified => {
            right
                .last_write_unix
                .cmp(&left.last_write_unix)
                .then_with(|| {
                    left.name
                        .to_ascii_lowercase()
                        .cmp(&right.name.to_ascii_lowercase())
                })
        }
        LargeFileSort::Location => left
            .location_text()
            .to_ascii_lowercase()
            .cmp(&right.location_text().to_ascii_lowercase())
            .then_with(|| right.size_bytes.cmp(&left.size_bytes))
            .then_with(|| {
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase())
            }),
        LargeFileSort::Size => right
            .size_bytes
            .cmp(&left.size_bytes)
            .then_with(|| {
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase())
            })
            .then_with(|| {
                left.path
                    .to_ascii_lowercase()
                    .cmp(&right.path.to_ascii_lowercase())
            }),
    });
    ordered
}

/// Filters by category then sorts large files.
#[must_use]
pub fn filter_large_files(
    items: &[FileItem],
    category: LargeFileCategory,
    sort: LargeFileSort,
) -> Vec<FileItem> {
    let matching: Vec<FileItem> = items
        .iter()
        .filter(|item| category == LargeFileCategory::All || item.category == category)
        .cloned()
        .collect();
    sort_large_files(&matching, sort)
}

/// `Move to Recycle Bin ({count} · {size})` or `Move to Recycle Bin`.
#[must_use]
pub fn recycle_button_text(count: usize, bytes: i64) -> String {
    if count == 0 {
        "Move to Recycle Bin".to_owned()
    } else {
        format!("Move to Recycle Bin ({count} · {})", format_bytes(bytes))
    }
}

/// Selected-copy count and bytes for one duplicate group row.
#[must_use]
pub fn duplicate_selection(group: &DuplicateGroup) -> (usize, i64) {
    let extras = group.paths.len().saturating_sub(1);
    (extras, group.waste_bytes())
}

/// Review preview lines for selected duplicate groups.
#[must_use]
pub fn duplicate_review_lines(groups: &[&DuplicateGroup]) -> Vec<String> {
    groups
        .iter()
        .map(|group| {
            format!(
                "{}: recycle {} extra(s) · keep {}",
                group.display_name(),
                group.paths.len().saturating_sub(1),
                group.keep_path
            )
        })
        .collect()
}

/// Review preview lines for selected files.
#[must_use]
pub fn file_review_lines(items: &[FileItem]) -> Vec<String> {
    items
        .iter()
        .map(|item| format!("{} ({}) — {}", item.name, item.size_text(), item.path))
        .collect()
}

/// Review headline `Move {count} item(s) ({size}) to the Recycle Bin`.
#[must_use]
pub fn review_headline(count: usize, bytes: i64) -> String {
    format!(
        "Move {count} item(s) ({}) to the Recycle Bin",
        format_bytes(bytes)
    )
}

/// Selection summary line (`Nothing selected` or `{count} selected · {size}`).
#[must_use]
pub fn selection_summary(count: usize, bytes: i64) -> String {
    format_selection_summary(count, bytes)
}

/// Recycle result status line.
#[must_use]
pub fn recycle_status(moved: usize, moved_bytes: i64, skipped: usize) -> String {
    let base = format!(
        "Moved {moved} item(s) ({}) to the Recycle Bin",
        format_bytes(moved_bytes)
    );
    if skipped == 0 {
        format!("{base}.")
    } else {
        format!("{base}; {skipped} skipped.")
    }
}

/// Recycle failure status line.
#[must_use]
pub fn recycle_failed_status(message: &str) -> String {
    format!("Recycle failed: {message}")
}

/// Duplicate group row texts for the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroupRow {
    /// Display name (first path's file name).
    pub display_name: String,
    /// `{n} copies`.
    pub count_text: String,
    /// `{n} copies · {size} each`.
    pub group_total_text: String,
    /// Formatted waste.
    pub waste_text: String,
    /// Waste in bytes.
    pub waste_bytes: i64,
    /// Extra copy count.
    pub extra_count: usize,
    /// `Keep: {path}`.
    pub keep_text: String,
    /// Kept path.
    pub keep_path: String,
    /// Paths to recycle.
    pub extra_paths: Vec<String>,
    /// True when the row is ticked.
    pub selected: bool,
    /// Local thumbnail path or empty.
    pub thumbnail_path: String,
}

impl DuplicateGroupRow {
    /// Builds the row texts from a group and the chosen keep path.
    #[must_use]
    pub fn from_group(group: &DuplicateGroup, keep_path: &str, selected: bool) -> Self {
        let mut with_keep = group.clone();
        keep_path.clone_into(&mut with_keep.keep_path);
        let thumbnail = group
            .paths
            .iter()
            .find(|path| is_image_file(path))
            .cloned()
            .unwrap_or_default();
        Self {
            display_name: with_keep.display_name(),
            count_text: with_keep.count_text(),
            group_total_text: format!(
                "{} · {} each",
                with_keep.count_text(),
                with_keep.size_text()
            ),
            waste_text: with_keep.waste_text(),
            waste_bytes: with_keep.waste_bytes(),
            extra_count: with_keep.paths.len().saturating_sub(1),
            keep_text: format!("Keep: {keep_path}"),
            keep_path: keep_path.to_owned(),
            extra_paths: with_keep.extra_paths(),
            selected,
            thumbnail_path: thumbnail,
        }
    }

    /// Automation name `{display}, {count}, {waste}`.
    #[must_use]
    pub fn automation_name(&self) -> String {
        format!(
            "{}, {}, {}",
            self.display_name, self.count_text, self.waste_text
        )
    }
}

/// File name of a path for display without the directory.
#[must_use]
pub fn display_file_name(path: &str) -> String {
    let name = file_name(path);
    if name.is_empty() {
        path.to_owned()
    } else {
        name
    }
}
