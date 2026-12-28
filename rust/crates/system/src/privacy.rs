// SPDX-License-Identifier: GPL-3.0-or-later
//! Privacy & data report models, ported from `PCManager.Core.Models.PrivacyModels`
//! (`DataLocation`, `DataLocationStatus`, `PrivacyReport`).

use serde::{Deserialize, Serialize};

use fpm_core::format_bytes;

/// One place on disk FPM writes, with its real path and retention rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataLocation {
    /// Stable key (`data`, `settings`, `logs`, ...).
    pub key: String,
    /// Visible label.
    pub label: String,
    /// Full local path.
    pub path: String,
    /// True for folders, false for single files.
    pub is_folder: bool,
    /// Retention rule text.
    pub retention: String,
    /// Short detail text.
    pub detail: String,
}

/// Measured state of one [`DataLocation`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataLocationStatus {
    /// The location.
    pub location: DataLocation,
    /// True when it exists on disk.
    pub exists: bool,
    /// Total bytes.
    pub bytes: i64,
    /// File count (files count as 1).
    pub files: i64,
    /// Reason when the path could not be read.
    pub unavailable_reason: Option<String>,
}

/// Formats a non-negative integer with `N0` thousands separators as in C#.
#[must_use]
pub fn format_n0(value: i64) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if negative { format!("-{out}") } else { out }
}

impl DataLocationStatus {
    /// Size text: `Unavailable`, `Not created yet`, `<bytes> in <n> file(s)` or `<bytes>`.
    #[must_use]
    pub fn size_text(&self) -> String {
        if self.unavailable_reason.is_some() {
            return "Unavailable".to_owned();
        }
        if !self.exists {
            return "Not created yet".to_owned();
        }
        if self.location.is_folder {
            format!(
                "{} in {} file(s)",
                format_bytes(self.bytes),
                format_n0(self.files)
            )
        } else {
            format_bytes(self.bytes)
        }
    }

    /// Exists text: `Unavailable`, `On disk` or `Not created yet`.
    #[must_use]
    pub fn exists_text(&self) -> String {
        if self.unavailable_reason.is_some() {
            return "Unavailable".to_owned();
        }
        if self.exists {
            "On disk".to_owned()
        } else {
            "Not created yet".to_owned()
        }
    }
}

/// Full Privacy & data report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacyReport {
    /// Data root folder.
    pub data_root: String,
    /// Mode text (`Installed mode`, `Portable`, ...).
    pub mode_text: String,
    /// Why that mode was chosen.
    pub mode_reason: String,
    /// Locations with their measured state.
    pub locations: Vec<DataLocationStatus>,
    /// Network statement.
    pub network_text: String,
    /// Never-stored statement.
    pub not_stored_text: String,
}

impl PrivacyReport {
    /// `N location(s) listed.` text.
    #[must_use]
    pub fn location_count_text(&self) -> String {
        format!("{} location(s) listed.", self.locations.len())
    }
}

/// C# `PrivacyDataService` network statement.
pub const NETWORK_TEXT: &str = "No request is made at launch or in the background. The only network calls are ones you start: the download speed test, the Android package-list update and the optional ADB download.";
/// C# `PrivacyDataService` never-stored statement.
pub const NOT_STORED_TEXT: &str = "FPM stores no telemetry, no file contents, no clipboard or keystroke history and no account. Export files stay in the data folder above.";
/// Mode reason when no portable flag was found.
pub const INSTALLED_MODE_REASON: &str =
    "No portable.flag or --portable was found, so FPM keeps its per-user data folder.";
/// Mode text for the installed build.
pub const INSTALLED_MODE_TEXT: &str = "Installed mode";

/// Builds the location descriptors from C# `PrivacyDataService.Inspect`.
#[must_use]
pub fn describe_locations(root: &str, retention_days: i32, max_bytes: i64) -> Vec<DataLocation> {
    let join = |part: &str| format!("{root}\\{part}");
    vec![
        DataLocation {
            key: "data".to_owned(),
            label: "Data folder".to_owned(),
            path: root.to_owned(),
            is_folder: true,
            retention: "Holds everything below. Delete it only after closing FPM.".to_owned(),
            detail: "The root FPM resolves at startup; portable mode points this beside the executable.".to_owned(),
        },
        DataLocation {
            key: "settings".to_owned(),
            label: "Settings".to_owned(),
            path: join("settings.json"),
            is_folder: false,
            retention: "Kept until you replace it through Export/Import or reset FPM.".to_owned(),
            detail: "Appearance, Smart Boost, quarantine retention, quiet hours and other preferences.".to_owned(),
        },
        DataLocation {
            key: "logs".to_owned(),
            label: "Logs".to_owned(),
            path: join("logs"),
            is_folder: true,
            retention: "One file per day (app-yyyyMMdd.log), 2 MB cap per file, not pruned automatically.".to_owned(),
            detail: "Messages and exception text only — never file contents, tokens or environment values.".to_owned(),
        },
        DataLocation {
            key: "history".to_owned(),
            label: "Cleanup history".to_owned(),
            path: join("cleanup_history.json"),
            is_folder: false,
            retention: "Newest 50 runs; older entries drop off as new runs are recorded.".to_owned(),
            detail: "Measured totals per completed run, used by the history list and Health Score.".to_owned(),
        },
        DataLocation {
            key: "reports".to_owned(),
            label: "Cleanup reports".to_owned(),
            path: join("reports"),
            is_folder: true,
            retention: "One Markdown or CSV file per export; kept until you delete it.".to_owned(),
            detail: "Human-readable copies of the same measured report the app shows.".to_owned(),
        },
        DataLocation {
            key: "quarantine".to_owned(),
            label: "Quarantine".to_owned(),
            path: join("quarantine"),
            is_folder: true,
            retention: format!(
                "Retention {retention_days} days and a {} cap, applied when cleanup runs.",
                format_bytes(max_bytes)
            ),
            detail: "Files moved out of the way instead of deleted; restore them from the Undo Center.".to_owned(),
        },
        DataLocation {
            key: "whitelist".to_owned(),
            label: "Protected paths".to_owned(),
            path: join("whitelist.json"),
            is_folder: false,
            retention: "Kept until you remove a path.".to_owned(),
            detail: "Folders scans skip and the safety guard refuses.".to_owned(),
        },
        DataLocation {
            key: "growth".to_owned(),
            label: "Growth snapshots".to_owned(),
            path: join("storage\\growth.json"),
            is_folder: false,
            retention: "Snapshots kept for 30 days; at most one every six hours.".to_owned(),
            detail: "Free-space readings per volume used for the Growth Watch forecast.".to_owned(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_texts_follow_csharp_rules() {
        let location = DataLocation {
            key: "logs".to_owned(),
            label: "Logs".to_owned(),
            path: "C:\\data\\logs".to_owned(),
            is_folder: true,
            retention: String::new(),
            detail: String::new(),
        };
        let missing = DataLocationStatus {
            location: location.clone(),
            exists: false,
            bytes: 0,
            files: 0,
            unavailable_reason: None,
        };
        assert_eq!(missing.size_text(), "Not created yet");
        assert_eq!(missing.exists_text(), "Not created yet");
        let folder = DataLocationStatus {
            location: location.clone(),
            exists: true,
            bytes: 2048,
            files: 1234,
            unavailable_reason: None,
        };
        assert_eq!(folder.size_text(), "2 KB in 1,234 file(s)");
        assert_eq!(folder.exists_text(), "On disk");
        let failed = DataLocationStatus {
            location,
            exists: false,
            bytes: 0,
            files: 0,
            unavailable_reason: Some("Access is denied".to_owned()),
        };
        assert_eq!(failed.size_text(), "Unavailable");
        assert_eq!(failed.exists_text(), "Unavailable");
        assert_eq!(format_n0(1_234_567), "1,234,567");
    }
}
