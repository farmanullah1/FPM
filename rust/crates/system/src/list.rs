// SPDX-License-Identifier: GPL-3.0-or-later
//! Process list grouping, search, sort and footprint text, ported from C# `ProcessList`
//! (card V10-R3-01).

use crate::model::ProcessInfo;

/// "End these apps if needed" shows the heaviest eight; "All apps" shows the rest too.
pub const SUGGESTED_COUNT: usize = 8;

/// A non-system process with a window: only these are ever offered an End button.
#[must_use]
pub fn is_user_app(process: &ProcessInfo) -> bool {
    !process.is_system && process.has_main_window
}

/// A non-system process without a window: the Background tab.
#[must_use]
pub fn is_background(process: &ProcessInfo) -> bool {
    !process.is_system && !process.has_main_window
}

fn sort_tie(name: &str) -> String {
    name.to_lowercase()
}

fn sort_by_memory<'a>(processes: impl Iterator<Item = &'a ProcessInfo>) -> Vec<ProcessInfo> {
    let mut rows: Vec<&ProcessInfo> = processes.collect();
    rows.sort_by(|left, right| {
        right
            .memory_bytes
            .cmp(&left.memory_bytes)
            .then_with(|| sort_tie(&left.name).cmp(&sort_tie(&right.name)))
    });
    rows.into_iter().cloned().collect()
}

/// Non-system windowed processes, sorted by memory then name.
#[must_use]
pub fn foreground(processes: &[ProcessInfo]) -> Vec<ProcessInfo> {
    sort_by_memory(processes.iter().filter(|process| is_user_app(process)))
}

/// Non-system windowless processes, sorted by memory then name.
#[must_use]
pub fn background(processes: &[ProcessInfo]) -> Vec<ProcessInfo> {
    sort_by_memory(processes.iter().filter(|process| is_background(process)))
}

/// The heaviest apps, in the same order as the All apps list.
#[must_use]
pub fn suggested(apps: &[ProcessInfo]) -> Vec<ProcessInfo> {
    apps.iter().take(SUGGESTED_COUNT).cloned().collect()
}

/// Filters by a case-insensitive name substring and sorts by CPU, Name or memory.
///
/// Any `sort` other than `"CPU"` or `"Name"` uses the default memory order, matching the C#
/// switch expression.
#[must_use]
pub fn filter_and_sort(
    processes: &[ProcessInfo],
    search: Option<&str>,
    sort: Option<&str>,
) -> Vec<ProcessInfo> {
    let needle = search.map(str::trim).filter(|value| !value.is_empty());
    let filtered: Vec<&ProcessInfo> = processes
        .iter()
        .filter(|process| {
            needle.is_none_or(|needle| process.name.to_lowercase().contains(&needle.to_lowercase()))
        })
        .collect();
    match sort {
        Some("CPU") => {
            let mut rows = filtered;
            rows.sort_by(|left, right| {
                right
                    .cpu_percent
                    .total_cmp(&left.cpu_percent)
                    .then_with(|| sort_tie(&left.name).cmp(&sort_tie(&right.name)))
            });
            rows.into_iter().cloned().collect()
        }
        Some("Name") => {
            let mut rows = filtered;
            rows.sort_by_key(|row| sort_tie(&row.name));
            rows.into_iter().cloned().collect()
        }
        _ => sort_by_memory(filtered.into_iter()),
    }
}

/// Subtitle: how many apps are running and how much memory they hold.
#[must_use]
pub fn footprint_text(apps: &[ProcessInfo]) -> String {
    let bytes: i64 = apps.iter().map(|app| app.memory_bytes).sum();
    let count = if apps.len() == 1 {
        "1 app".to_owned()
    } else {
        format!("{} apps", apps.len())
    };
    format!("{count} · {} in use", fpm_core::format_bytes(bytes))
}
