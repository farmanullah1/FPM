// SPDX-License-Identifier: GPL-3.0-or-later
//! Storage map and treemap logic ported from `StorageMapViewModel`, `DiskAnalysisViewModel` and
//! `StorageIntelligenceService` (card V10-R3-04). Read-only: only file metadata is measured.

use fpm_core::format_bytes;
use serde::{Deserialize, Serialize};

/// Number of top folders kept (`StorageMapViewModel.TopFolderCount`).
pub const TOP_FOLDER_COUNT: usize = 12;
/// Empty text before the first scan.
pub const INITIAL_EMPTY_TEXT: &str =
    "Choose Scan folders to measure the largest folders under this path.";
/// Summary text before the first scan.
pub const INITIAL_SUMMARY_TEXT: &str = "No folder sizes measured yet.";
const BACKSLASH: char = '\u{5C}';

fn is_separator(ch: char) -> bool {
    ch == BACKSLASH || ch == '/'
}

/// Status while measuring.
#[must_use]
pub fn measuring_status(path: &str) -> String {
    format!("Measuring folders under {path}…")
}

/// One measured folder row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageFolderItem {
    /// Folder name only.
    pub name: String,
    /// Full folder path.
    pub full_path: String,
    /// Measured size in bytes.
    pub bytes: i64,
    /// Formatted size.
    pub formatted_size: String,
    /// System, Apps, Personal or Other.
    pub category: String,
    /// Percent of the drive, rounded to one decimal like `Math.Round(percent, 1)`.
    pub percent_of_drive: f64,
}

impl StorageFolderItem {
    /// Builds a row with the oracle formatted size.
    #[must_use]
    pub fn new(name: &str, full_path: &str, bytes: i64, category: &str, percent: f64) -> Self {
        Self {
            name: name.to_owned(),
            full_path: full_path.to_owned(),
            bytes,
            formatted_size: format_bytes(bytes),
            category: category.to_owned(),
            percent_of_drive: percent,
        }
    }
}

/// Classifies a top folder name (`StorageIntelligenceService.ClassifyFolder`).
#[must_use]
pub fn classify_folder(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    match lower.as_str() {
        "windows" | "recovery" | "$recycle.bin" | "system volume information" => "System",
        "users" => "Personal",
        "programdata" => "Apps",
        other if other.starts_with("program files") => "Apps",
        _ => "Other",
    }
}

/// Root part of an absolute path (`C:\`, a UNC share root or `/`), or empty.
#[must_use]
pub fn path_root(path: &str) -> String {
    let sep = BACKSLASH.to_string();
    if path.starts_with(&format!("{BACKSLASH}{BACKSLASH}")) {
        let rest = &path[2..];
        let mut parts = rest.splitn(3, BACKSLASH);
        let server = parts.next().unwrap_or_default();
        let share = parts.next().unwrap_or_default();
        if server.is_empty() || share.is_empty() {
            return format!("{sep}{sep}");
        }
        return format!("{sep}{sep}{server}{sep}{share}{sep}");
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return format!("{}{sep}", &path[..2]);
    }
    if path.starts_with(BACKSLASH) || path.starts_with('/') {
        return path[..1].to_owned();
    }
    String::new()
}

/// Mirrors C# `Normalise`: full path without a trailing separator unless it is a root.
#[must_use]
pub fn normalise_path(path: &str) -> String {
    if path.trim().is_empty() {
        return String::new();
    }
    let full = std::path::absolute(path).map_or_else(
        |_| path.to_owned(),
        |value| value.to_string_lossy().into_owned(),
    );
    let root = path_root(&full);
    let trimmed = full.trim_end_matches(is_separator);
    if trimmed.len() < root.len() {
        return if root.is_empty() { full } else { root };
    }
    trimmed.to_owned()
}

/// Parent of a normalized path, or `None` at a drive or filesystem root.
#[must_use]
pub fn parent_path(path: &str) -> Option<String> {
    let root = path_root(path);
    let trimmed = path.trim_end_matches(is_separator);
    if trimmed.len() <= root.len() {
        return None;
    }
    let rest = &trimmed[root.len()..];
    match rest.rfind(is_separator) {
        Some(index) => {
            let parent = format!("{root}{}", &rest[..index]);
            Some(normalise_path(&parent))
        }
        None => Some(root),
    }
}

/// Default map root: the drive that holds Windows (`C:\` fallback).
#[must_use]
pub fn default_root() -> String {
    let system_root = std::env::var("SystemRoot").unwrap_or_default();
    let root = path_root(&system_root);
    if root.is_empty() {
        format!("C:{BACKSLASH}")
    } else {
        root
    }
}

/// State and commands of the Storage map card (`StorageMapViewModel`).
#[derive(Debug, Clone)]
pub struct StorageMapState {
    current_path: String,
    query: String,
    folders: Vec<StorageFolderItem>,
    visible: Vec<StorageFolderItem>,
    empty_text: String,
    summary_text: String,
    last_error: Option<String>,
    has_measured: bool,
    status_message: String,
    top_count: usize,
}

impl StorageMapState {
    /// Creates the state starting at `start_path` (or the system drive).
    #[must_use]
    pub fn new(start_path: Option<&str>) -> Self {
        let root = start_path.map_or_else(default_root, |value| {
            if value.trim().is_empty() {
                default_root()
            } else {
                normalise_path(value)
            }
        });
        Self {
            current_path: root,
            query: String::new(),
            folders: Vec::new(),
            visible: Vec::new(),
            empty_text: INITIAL_EMPTY_TEXT.to_owned(),
            summary_text: INITIAL_SUMMARY_TEXT.to_owned(),
            last_error: None,
            has_measured: false,
            status_message: String::new(),
            top_count: TOP_FOLDER_COUNT,
        }
    }

    /// Current folder path.
    #[must_use]
    pub fn current_path(&self) -> &str {
        &self.current_path
    }

    /// Parent path or empty at a root.
    #[must_use]
    pub fn parent_path(&self) -> String {
        parent_path(&self.current_path).unwrap_or_default()
    }

    /// True when the current path has a parent.
    #[must_use]
    pub fn can_go_up(&self) -> bool {
        parent_path(&self.current_path).is_some()
    }

    /// Name filter text.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Measured folders in descending size order.
    #[must_use]
    pub fn folders(&self) -> &[StorageFolderItem] {
        &self.folders
    }

    /// Folders after the name filter.
    #[must_use]
    pub fn visible_folders(&self) -> &[StorageFolderItem] {
        &self.visible
    }

    /// Empty-state text.
    #[must_use]
    pub fn empty_text(&self) -> &str {
        &self.empty_text
    }

    /// Summary text.
    #[must_use]
    pub fn summary_text(&self) -> &str {
        &self.summary_text
    }

    /// Status line.
    #[must_use]
    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    /// True when at least one visible folder is shown.
    #[must_use]
    pub fn has_folders(&self) -> bool {
        !self.visible.is_empty()
    }

    /// Number of top folders requested from the reader.
    #[must_use]
    pub fn top_count(&self) -> usize {
        self.top_count
    }

    /// Sets the name filter and re-applies it (`SearchQuery` setter).
    pub fn set_query(&mut self, query: &str) {
        query.clone_into(&mut self.query);
        self.apply_filter();
    }

    /// Measures the current folder with a caller-supplied reader. Never throws for a read
    /// failure; mirrors `ScanAsync`.
    pub fn scan_with(&mut self, measure: &dyn Fn(&str) -> Result<Vec<StorageFolderItem>, String>) {
        self.status_message = measuring_status(&self.current_path);
        match measure(&self.current_path) {
            Ok(items) => {
                let mut ordered = items;
                ordered.sort_by_key(|left| std::cmp::Reverse(left.bytes));
                self.folders = ordered;
                self.has_measured = true;
                self.last_error = None;
                self.summary_text = if self.folders.is_empty() {
                    format!(
                        "No folders with a measurable size under {}.",
                        self.current_path
                    )
                } else {
                    format!(
                        "{} folder(s) measured under {}, largest first.",
                        self.folders.len(),
                        self.current_path
                    )
                };
                self.apply_filter();
                self.status_message = if self.folders.is_empty() {
                    "Nothing was measured; no sizes are shown.".to_owned()
                } else {
                    "Sizes come from file metadata. Nothing was changed.".to_owned()
                };
            }
            Err(message) => {
                self.folders.clear();
                self.last_error = Some(format!("Folder sizes could not be measured: {message}"));
                "Measurement failed; no sizes are shown.".clone_into(&mut self.summary_text);
                self.apply_filter();
                "Storage map measurement failed.".clone_into(&mut self.status_message);
            }
        }
    }

    /// Moves into one measured folder and measures it (`DrillDownAsync`).
    pub fn drill_down_with(
        &mut self,
        item: &StorageFolderItem,
        measure: &dyn Fn(&str) -> Result<Vec<StorageFolderItem>, String>,
    ) {
        self.current_path = normalise_path(&item.full_path);
        self.query.clear();
        self.scan_with(measure);
    }

    /// Moves to the parent folder and measures it; does nothing at a root (`GoUpAsync`).
    pub fn go_up_with(&mut self, measure: &dyn Fn(&str) -> Result<Vec<StorageFolderItem>, String>) {
        let Some(parent) = parent_path(&self.current_path) else {
            return;
        };
        self.current_path = normalise_path(&parent);
        self.query.clear();
        self.scan_with(measure);
    }

    fn apply_filter(&mut self) {
        let query = self.query.trim().to_owned();
        let needle = query.to_lowercase();
        self.visible = self
            .folders
            .iter()
            .filter(|item| needle.is_empty() || item.name.to_lowercase().contains(&needle))
            .cloned()
            .collect();
        let empty = self.describe_empty_state(&query);
        self.empty_text = empty;
    }

    fn describe_empty_state(&self, query: &str) -> String {
        if let Some(error) = &self.last_error {
            return error.clone();
        }
        if !self.has_measured {
            return INITIAL_EMPTY_TEXT.to_owned();
        }
        if self.folders.is_empty() {
            return format!(
                "No folder with a measurable size was found under {}.",
                self.current_path
            );
        }
        format!("No folder name matches \"{query}\".")
    }
}
