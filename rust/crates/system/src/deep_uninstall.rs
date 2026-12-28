// SPDX-License-Identifier: GPL-3.0-or-later
//! Deep uninstall page logic, ported from C# `InstalledApp`, `InstalledAppService`,
//! `InstalledAppOrdering`, `InstalledAppViewModel` and `DeepUninstallViewModel`
//! (card V10-R3-10).

use fpm_core::format_bytes;

use crate::local_time::{civil_from_days, days_from_civil};

/// Maximum rows the page shows per list.
pub const MAX_ROWS: usize = 200;
/// Sort labels in oracle order.
pub const SORT_OPTIONS: [&str; 3] = ["Size", "Install date", "Last used"];
/// Initial installed summary.
pub const READING_INSTALLED: &str = "Reading installed applications…";
/// Initial Store/MSIX summary.
pub const READING_STORE: &str = "Reading Store/MSIX packages…";
/// Text when the local usage tracker is not available.
pub const RARELY_USED_REASON_DEFAULT: &str = "Local usage tracking is not available in this build.";
/// Reason when the tracker has no record yet.
pub const NOT_OBSERVED_YET: &str = "Not observed yet";
/// Reason when no tracker exists.
pub const LAST_USED_UNAVAILABLE: &str = "Last used unavailable";
/// Hint when no tracker exists.
pub const USAGE_HINT_UNAVAILABLE: &str =
    "Rarely used is unavailable until local usage tracking ships.";
/// Text when the install path is empty.
pub const INSTALL_PATH_UNAVAILABLE: &str = "Install path unavailable";
/// Text when the publisher is empty in the details sheet.
pub const PUBLISHER_UNAVAILABLE: &str = "Publisher unavailable";
/// Text when the version is empty in the details sheet.
pub const VERSION_UNAVAILABLE: &str = "Version unavailable";
/// Text when the install date is missing.
pub const INSTALL_DATE_UNAVAILABLE: &str = "Install date unavailable";

/// Installed desktop application from the Uninstall registry keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledApp {
    /// Display name.
    pub name: String,
    /// Display version.
    pub version: String,
    /// Publisher.
    pub publisher: String,
    /// Install folder.
    pub install_location: String,
    /// Installer command line; empty for Store apps.
    pub uninstall_command: String,
    /// True for MSIX/Store packages.
    pub is_store_app: bool,
    /// Estimated size in bytes.
    pub size_bytes: i64,
    /// Install date as days since 1970-01-01.
    pub install_date: Option<i64>,
    /// Executable or icon path for the details sheet.
    pub display_icon: String,
}

impl InstalledApp {
    /// Size text, or `-` when the size is unknown.
    #[must_use]
    pub fn size_text(&self) -> String {
        if self.size_bytes > 0 {
            format_bytes(self.size_bytes)
        } else {
            "-".to_owned()
        }
    }

    /// Install date as `yyyy-MM-dd`, or the honest unavailable text.
    #[must_use]
    pub fn install_date_text(&self) -> String {
        match self.install_date {
            Some(days) => format_day(days),
            None => INSTALL_DATE_UNAVAILABLE.to_owned(),
        }
    }

    /// Subtitle: publisher, else `Store app` or `Desktop app`.
    #[must_use]
    pub fn subtitle(&self) -> String {
        if self.publisher.trim().is_empty() {
            if self.is_store_app {
                "Store app".to_owned()
            } else {
                "Desktop app".to_owned()
            }
        } else {
            self.publisher.clone()
        }
    }
}

/// Formats days since 1970-01-01 as `yyyy-MM-dd`.
#[must_use]
pub fn format_day(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Reads the `yyyyMMdd` install timestamp that Windows stores in the Uninstall key.
#[must_use]
pub fn parse_install_date(value: Option<&str>) -> Option<i64> {
    let text = value?.trim();
    if text.len() != 8 || !text.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let year: i64 = text[0..4].parse().ok()?;
    let month: i64 = text[4..6].parse().ok()?;
    let day: i64 = text[6..8].parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || year < 1 {
        return None;
    }
    // Round trip catches impossible dates such as 20240231.
    let days = days_from_civil(year, month, day);
    (civil_from_days(days) == (year, month, day)).then_some(days)
}

/// Sort choice on the Deep uninstall page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstalledAppSort {
    /// Heaviest first (default).
    Size,
    /// Most recently observed first.
    LastUsed,
    /// Newest install first.
    InstallDate,
    /// Name A to Z.
    Name,
}

/// Maps the page sort label to the sort choice (`Name` is accepted for parity with tests).
#[must_use]
pub fn sort_from_label(label: Option<&str>) -> InstalledAppSort {
    match label {
        Some("Install date") => InstalledAppSort::InstallDate,
        Some("Last used") => InstalledAppSort::LastUsed,
        Some("Name") => InstalledAppSort::Name,
        _ => InstalledAppSort::Size,
    }
}

fn tie(name: &str) -> String {
    name.to_lowercase()
}

/// Orders installed apps by the chosen sort. `last_used` returns days for the usage sort.
#[must_use]
pub fn sort_installed_apps(
    apps: &[InstalledApp],
    sort: InstalledAppSort,
    last_used: &dyn Fn(&InstalledApp) -> Option<i64>,
) -> Vec<InstalledApp> {
    let mut rows = apps.to_vec();
    match sort {
        InstalledAppSort::LastUsed => rows.sort_by(|left, right| {
            let left_seen = last_used(left).unwrap_or(i64::MIN);
            let right_seen = last_used(right).unwrap_or(i64::MIN);
            right_seen
                .cmp(&left_seen)
                .then_with(|| tie(&left.name).cmp(&tie(&right.name)))
        }),
        InstalledAppSort::InstallDate => rows.sort_by(|left, right| {
            let left_date = left.install_date.unwrap_or(i64::MIN);
            let right_date = right.install_date.unwrap_or(i64::MIN);
            right_date
                .cmp(&left_date)
                .then_with(|| tie(&left.name).cmp(&tie(&right.name)))
        }),
        InstalledAppSort::Name => {
            rows.sort_by_key(|app| tie(&app.name));
        }
        InstalledAppSort::Size => rows.sort_by(|left, right| {
            right
                .size_bytes
                .cmp(&left.size_bytes)
                .then_with(|| tie(&left.name).cmp(&tie(&right.name)))
        }),
    }
    rows
}

/// True when the installed app matches the search text (name, publisher or install folder).
#[must_use]
pub fn installed_matches(app: &InstalledApp, search: &str) -> bool {
    let needle = search.trim().to_lowercase();
    app.name.to_lowercase().contains(&needle)
        || app.publisher.to_lowercase().contains(&needle)
        || app.install_location.to_lowercase().contains(&needle)
}

/// True when a Store package matches the search text (blank search matches everything).
#[must_use]
pub fn store_matches(name: &str, publisher: &str, version: &str, search: &str) -> bool {
    let needle = search.trim().to_lowercase();
    needle.is_empty()
        || name.to_lowercase().contains(&needle)
        || publisher.to_lowercase().contains(&needle)
        || version.to_lowercase().contains(&needle)
}

/// Version line for a row (`v1.2.3`), or empty when the version is blank.
#[must_use]
pub fn version_text(version: &str) -> String {
    if version.trim().is_empty() {
        String::new()
    } else {
        format!("v{version}")
    }
}

/// Install path line for a row.
#[must_use]
pub fn install_location_text(location: &str) -> String {
    if location.trim().is_empty() {
        INSTALL_PATH_UNAVAILABLE.to_owned()
    } else {
        location.to_owned()
    }
}

/// Last-used line for a row; `last_used` is UTC seconds since 1970-01-01.
#[must_use]
pub fn last_used_text(last_used: Option<i64>, has_tracker: bool) -> String {
    match last_used {
        Some(seconds) => format!("Last observed {}", format_day(seconds.div_euclid(86_400))),
        None if has_tracker => NOT_OBSERVED_YET.to_owned(),
        None => LAST_USED_UNAVAILABLE.to_owned(),
    }
}

/// Rarely-used reason line; blank reasons fall back to the honest default.
#[must_use]
pub fn rarely_used_reason(reason: Option<&str>) -> String {
    match reason.map(str::trim) {
        Some(text) if !text.is_empty() => text.to_owned(),
        _ => RARELY_USED_REASON_DEFAULT.to_owned(),
    }
}

/// Installed summary under the desktop app list.
#[must_use]
pub fn installed_summary(total: usize, shown: usize, has_usage_data: bool) -> String {
    let suffix = if has_usage_data {
        ""
    } else {
        " · last used unavailable"
    };
    format!("{total} installed · showing {shown}{suffix}")
}

/// Store/MSIX summary under the package list.
#[must_use]
pub fn store_summary(total: usize, shown: usize) -> String {
    format!("{total} Store/MSIX package(s) · showing {shown}")
}

/// Usage hint line shown on the page.
#[must_use]
pub fn usage_hint(has_tracker: bool, tracking_started: Option<i64>) -> String {
    if has_tracker {
        let started = tracking_started.map_or_else(String::new, format_day);
        format!(
            "Local usage tracking observes running apps (started {started}); apps unseen for \
             30+ days are marked rarely used."
        )
    } else {
        USAGE_HINT_UNAVAILABLE.to_owned()
    }
}

/// Failure text when installed apps cannot be read.
#[must_use]
pub fn installed_read_failed(message: &str) -> String {
    format!("Could not read installed apps: {message}")
}

/// Failure text when Store/MSIX packages cannot be read.
#[must_use]
pub fn store_read_failed(message: &str) -> String {
    format!("Could not read Store/MSIX packages: {message}")
}
