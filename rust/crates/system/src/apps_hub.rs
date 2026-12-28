// SPDX-License-Identifier: GPL-3.0-or-later
//! Apps hub logic, ported from C# `AppsViewModel` and `AppsView` (card V10-R3-10).
//!
//! AP-01: each hub row routes to the dedicated page or Store. The hub keeps the running-app
//! summary, the filtered startup helper and the process filter/sort that the old all-in-one
//! page shared.

use fpm_core::AppInfo;

use crate::model::ProcessInfo;

/// Maximum rows the hub shows for running apps.
pub const MAX_ROWS: usize = 60;
/// Initial process summary before the first read.
pub const READING_SUMMARY: &str = "Reading running applications…";
/// Sort choices in oracle order.
pub const SORT_OPTIONS: [&str; 3] = ["Memory", "CPU", "Name"];
/// Startup filter choices in oracle order.
pub const STARTUP_FILTERS: [&str; 3] = ["All", "Enabled", "Disabled"];
/// Store URI opened by the Store row.
pub const STORE_URI: &str = "ms-windows-store:";

/// One hub row: title, one-line description and the page key or Store it opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubRow {
    /// Stable row id.
    pub id: &'static str,
    /// Row title.
    pub title: &'static str,
    /// One-line description.
    pub description: &'static str,
    /// Target page key, or `store` for the Microsoft Store URI.
    pub target: &'static str,
}

/// Hub rows in oracle order (AP-01).
pub const HUB_ROWS: [HubRow; 6] = [
    HubRow {
        id: "process",
        title: "Processes",
        description: "See and end running apps and background processes",
        target: "process",
    },
    HubRow {
        id: "deep-uninstall",
        title: "Deep uninstall",
        description: "Remove apps and find leftover folders and registry keys",
        target: "deep-uninstall",
    },
    HubRow {
        id: "store",
        title: "Microsoft Store",
        description: "Open the Store to install or update apps",
        target: "store",
    },
    HubRow {
        id: "startup",
        title: "Startup",
        description: "Review the apps that start with Windows",
        target: "startup",
    },
    HubRow {
        id: "debloat",
        title: "Windows extras",
        description: "Optional Windows and Android extras, off by default",
        target: "debloat",
    },
    HubRow {
        id: "app-updates",
        title: "App updates",
        description: "Check winget for available app updates",
        target: "app-updates",
    },
];

/// Subtitle for the hub header.
pub const HUB_SUBTITLE: &str = "Processes, installed apps, startup and updates";

/// Running-app summary, e.g. `12 running applications`.
#[must_use]
pub fn running_summary(count: usize) -> String {
    format!("{count} running applications")
}

/// Failure text when the process list cannot be read.
#[must_use]
pub fn could_not_read(message: &str) -> String {
    format!("Could not read processes: {message}")
}

/// Failure text when the Store cannot be opened.
#[must_use]
pub fn store_failed(message: &str) -> String {
    format!("Could not open Microsoft Store: {message}")
}

/// Count only user-facing apps: never system processes, FPM or Microsoft PC Manager, and no
/// blank names. Ordered by memory, heaviest first (stable like C# `OrderByDescending`).
#[must_use]
pub fn hub_apps(all: &[ProcessInfo]) -> Vec<ProcessInfo> {
    let mut apps: Vec<ProcessInfo> = all
        .iter()
        .filter(|process| {
            !process.is_system
                && !AppInfo::is_protected_process_name(Some(&process.name))
                && !process.name.trim().is_empty()
        })
        .cloned()
        .collect();
    apps.sort_by_key(|app| std::cmp::Reverse(app.memory_bytes));
    apps
}

/// Filters running apps by a case-insensitive name substring and sorts by CPU, Name or memory.
///
/// Any `sort` other than `"CPU"` or `"Name"` uses the memory order, matching the C# switch.
/// The result is capped at [`MAX_ROWS`].
#[must_use]
pub fn filter_and_sort_processes(
    apps: &[ProcessInfo],
    search: Option<&str>,
    sort: Option<&str>,
) -> Vec<ProcessInfo> {
    let needle = search
        .filter(|value| !value.trim().is_empty())
        .map(str::to_lowercase);
    let mut rows: Vec<ProcessInfo> = apps
        .iter()
        .filter(|app| {
            needle
                .as_ref()
                .is_none_or(|needle| app.name.to_lowercase().contains(needle))
        })
        .cloned()
        .collect();
    match sort {
        Some("CPU") => rows.sort_by(|left, right| {
            right
                .cpu_percent
                .total_cmp(&left.cpu_percent)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        }),
        Some("Name") => {
            rows.sort_by_key(|row| row.name.to_lowercase());
        }
        _ => rows.sort_by(|left, right| {
            right
                .memory_bytes
                .cmp(&left.memory_bytes)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        }),
    }
    rows.truncate(MAX_ROWS);
    rows
}

/// Filters startup entries by the `All`, `Enabled` or `Disabled` choice (AP-01 shared helper).
#[must_use]
pub fn filter_startup_apps<T: Clone>(
    apps: &[T],
    is_enabled: impl Fn(&T) -> bool,
    filter: Option<&str>,
) -> Vec<T> {
    apps.iter()
        .filter(|app| match filter {
            Some("Enabled") => is_enabled(app),
            Some("Disabled") => !is_enabled(app),
            _ => true,
        })
        .cloned()
        .collect()
}
