// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure Files page models ported from C# `FilesClassifier`, `DuplicateGroup`,
//! `FilesPageViewModel` filters/summaries/review texts (card V10-R3-04).

use fpm_core::format_bytes;

use crate::files_rules::{DuplicateKeepRule, LargeFileCategory, file_name, parent_dir};
use crate::local_time::local_minute_text;

/// One duplicate group with its oracle texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    /// Size of each copy in bytes.
    pub file_size: i64,
    /// Every copy path in the original order.
    pub paths: Vec<String>,
    /// Copy kept when extras are removed.
    pub keep_path: String,
}

impl DuplicateGroup {
    /// Bytes released if all but one copy were removed.
    #[must_use]
    pub fn waste_bytes(&self) -> i64 {
        self.file_size.saturating_mul(
            i64::try_from(self.paths.len().saturating_sub(1))
                .unwrap_or(i64::MAX)
                .max(0),
        )
    }

    /// Formatted size of one copy.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(self.file_size)
    }

    /// Formatted waste size.
    #[must_use]
    pub fn waste_text(&self) -> String {
        format_bytes(self.waste_bytes())
    }

    /// `{n} copies`.
    #[must_use]
    pub fn count_text(&self) -> String {
        format!("{} copies", self.paths.len())
    }

    /// File name of the first path.
    #[must_use]
    pub fn display_name(&self) -> String {
        self.paths
            .first()
            .map_or_else(String::new, |path| file_name(path))
    }

    /// `Keep {path}` or empty.
    #[must_use]
    pub fn keep_text(&self) -> String {
        if self.keep_path.trim().is_empty() {
            String::new()
        } else {
            format!("Keep {}", self.keep_path)
        }
    }

    /// Every path except the kept copy, ignoring case like `StringComparison.OrdinalIgnoreCase`.
    #[must_use]
    pub fn extra_paths(&self) -> Vec<String> {
        self.paths
            .iter()
            .filter(|path| !path.eq_ignore_ascii_case(&self.keep_path))
            .cloned()
            .collect()
    }
}

/// Chooses the kept copy of a duplicate group (`FilesClassifier.SelectKeepPath`).
#[must_use]
pub fn select_keep_path(
    group: &DuplicateGroup,
    rule: DuplicateKeepRule,
    preferred_folder: Option<&str>,
    last_write_unix: Option<&dyn Fn(&str) -> i64>,
) -> String {
    if group.paths.is_empty() {
        return group.keep_path.clone();
    }
    if rule == DuplicateKeepRule::InFolder
        && let Some(folder) = preferred_folder.filter(|value| !value.trim().is_empty())
    {
        let normalized = format!("{}\\", folder.trim_end_matches(['\\', '/']));
        if let Some(found) = group.paths.iter().find(|path| {
            path.to_ascii_lowercase()
                .starts_with(&normalized.to_ascii_lowercase())
        }) {
            return found.clone();
        }
    }
    if let Some(stamp) = last_write_unix
        && matches!(rule, DuplicateKeepRule::Newest | DuplicateKeepRule::Oldest)
    {
        let mut ordered = group.paths.clone();
        ordered.sort_by(|left, right| {
            let left_time = stamp(left);
            let right_time = stamp(right);
            let primary = if rule == DuplicateKeepRule::Newest {
                right_time.cmp(&left_time)
            } else {
                left_time.cmp(&right_time)
            };
            primary.then_with(|| left.to_ascii_lowercase().cmp(&right.to_ascii_lowercase()))
        });
        if let Some(first) = ordered.first() {
            return first.clone();
        }
    }
    group.keep_path.clone()
}

/// Selection summary text (`FilesClassifier.FormatSelectionSummary`).
#[must_use]
pub fn format_selection_summary(count: usize, bytes: i64) -> String {
    if count == 0 {
        "Nothing selected".to_owned()
    } else {
        format!("{count} selected · {}", format_bytes(bytes))
    }
}

/// One selectable file row on the Downloads or Large files tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileItem {
    /// File name shown in the row.
    pub name: String,
    /// Full path.
    pub path: String,
    /// Size in bytes.
    pub size_bytes: i64,
    /// Last write time in Unix seconds (UTC).
    pub last_write_unix: i64,
    /// Type category.
    pub category: LargeFileCategory,
    /// Detail line (modified time, location or extracted suggestion).
    pub detail_text: String,
    /// True for installer extensions.
    pub is_installer: bool,
    /// True for archives with an extracted sibling folder.
    pub is_extracted: bool,
    /// True when the row is ticked.
    pub selected: bool,
}

impl FileItem {
    /// Formatted size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(self.size_bytes)
    }

    /// Category label.
    #[must_use]
    pub const fn category_text(&self) -> &'static str {
        self.category.label()
    }

    /// Local modified time text (`Date unavailable` when unset).
    #[must_use]
    pub fn modified_text(&self) -> String {
        if self.last_write_unix == 0 {
            "Date unavailable".to_owned()
        } else {
            local_minute_text(self.last_write_unix)
        }
    }

    /// Folder part of the path, or the path itself.
    #[must_use]
    pub fn location_text(&self) -> String {
        let parent = parent_dir(&self.path);
        if parent.is_empty() {
            self.path.clone()
        } else {
            parent
        }
    }

    /// Automation name `{name}, {size}, {modified}`.
    #[must_use]
    pub fn automation_name(&self) -> String {
        format!(
            "{}, {}, {}",
            self.name,
            self.size_text(),
            self.modified_text()
        )
    }
}
