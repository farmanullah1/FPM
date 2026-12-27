// SPDX-License-Identifier: GPL-3.0-or-later
//! Card V10-R3-06: Pop-up scan presentation and grouping ported from `PopupMonitorService`
//! and `ProtectionViewModel` popup handlers.
//!
//! The C# build is the oracle (L31); presentation behaviour is checked by
//! `protection-popups.json` in `contracts/golden/fpm-system/`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;

use serde::{Deserialize, Serialize};

/// Initial popup summary before a scan.
pub const POPUP_INITIAL_SUMMARY: &str = "Scan to list apps that currently own visible windows.";
/// Popup summary while scanning.
pub const POPUP_SCANNING_SUMMARY: &str = "Looking for visible windows from other apps...";
/// Popup summary when no other app owns a visible window.
pub const POPUP_EMPTY_SUMMARY: &str = "No other app currently owns a visible top-level window.";
/// Popup summary when the popup monitor is unavailable.
pub const POPUP_UNAVAILABLE_SUMMARY: &str = "The popup monitor is not available.";
/// Popup history clear summary.
pub const POPUP_CLEAR_SUMMARY: &str =
    "Local 30-day sighting history cleared. Scan again to start a fresh count.";
/// Status message after clearing popup history.
pub const POPUP_CLEAR_STATUS: &str = "Cleared the local pop-up sighting history.";

const HOST_PROCESSES: [&str; 6] = [
    "ApplicationFrameHost",
    "ShellExperienceHost",
    "SearchHost",
    "StartMenuExperienceHost",
    "TextInputHost",
    "SystemSettings",
];

const PROTECTED_PROCESSES: [&str; 23] = [
    "MSPCManager",
    "MSPCManagerService",
    "MPCMDRUN",
    "FarmanullahPCManager",
    "FarmanullahPCManager.Helper",
    "FPM",
    "FPM.Helper",
    "System",
    "Idle",
    "Registry",
    "smss",
    "csrss",
    "wininit",
    "winlogon",
    "services",
    "lsass",
    "svchost",
    "dwm",
    "explorer",
    "fontdrvhost",
    "MsMpEng",
    "SecurityHealthService",
    "audiodg",
];

/// A visible top-level window from the Win32 enumeration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopupWindow {
    /// Window owner process id.
    pub process_id: u32,
    /// Window owner process name.
    pub process_name: String,
    /// Window title.
    pub title: String,
}

/// One app entry shown in the popup scan list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopupSourceInfo {
    /// Process name.
    pub process_name: String,
    /// First window title.
    pub window_title: String,
    /// First window owner process id.
    pub process_id: u32,
    /// Number of visible windows owned by the app.
    pub window_count: u32,
    /// App is on the allow list.
    pub is_allowed: bool,
    /// Sightings in the last 30 days.
    pub seen_count: u32,
}

impl PopupSourceInfo {
    /// 30-day sighting label.
    #[must_use]
    pub fn seen_label(&self) -> String {
        seen_label(self.seen_count)
    }

    /// Allow toggle button label.
    #[must_use]
    pub fn allow_button_label(&self) -> &'static str {
        if self.is_allowed { "Allowed" } else { "Allow" }
    }
}

/// 30-day sighting label for a count.
#[must_use]
pub fn seen_label(count: u32) -> String {
    if count <= 1 {
        "First sighting".into()
    } else {
        format!("Seen {count}× in 30 days")
    }
}

/// True for FPM, Microsoft PC Manager, Windows critical and host-shell processes
/// (`AppInfo.IsProtectedProcessName` plus `PopupMonitorService.HostProcesses`).
#[must_use]
pub fn is_ignored_popup_process(name: &str) -> bool {
    if name.trim().is_empty() || name.eq_ignore_ascii_case("FPM") {
        return true;
    }
    if name.to_ascii_lowercase().starts_with("mspcmanager")
        || name.to_ascii_lowercase().starts_with("fpm")
    {
        return true;
    }
    PROTECTED_PROCESSES
        .iter()
        .chain(HOST_PROCESSES.iter())
        .any(|candidate| name.eq_ignore_ascii_case(candidate))
}

/// Group raw visible windows into sorted popup scan entries, following
/// `PopupMonitorService.ScanAsync`: skip ignored/own processes, keep the first title and pid,
/// sort by window count descending then process name (ordinal ignore case), take 100.
#[must_use]
pub fn group_popup_sources<S: BuildHasher>(
    windows: &[PopupWindow],
    own_pid: u32,
    allowed: &[String],
    seen: &HashMap<String, u32, S>,
) -> Vec<PopupSourceInfo> {
    let mut grouped: Vec<(String, String, u32, u32)> = Vec::new();
    for window in windows {
        if window.process_id == 0 || window.process_id == own_pid {
            continue;
        }
        let name = window.process_name.trim();
        if is_ignored_popup_process(name) {
            continue;
        }
        let title = window.title.trim();
        if title.is_empty() {
            continue;
        }
        let title: String = title.chars().take(120).collect();
        if let Some(existing) = grouped
            .iter_mut()
            .find(|(entry, _, _, _)| entry.eq_ignore_ascii_case(name))
        {
            existing.3 += 1;
        } else {
            grouped.push((name.to_owned(), title, window.process_id, 1));
        }
    }

    let allowed_lower: HashSet<String> = allowed
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .collect();
    let mut sources: Vec<PopupSourceInfo> = grouped
        .into_iter()
        .map(|(name, title, pid, count)| {
            let key = name.to_ascii_lowercase();
            PopupSourceInfo {
                is_allowed: allowed_lower.contains(&key),
                seen_count: seen.get(&key).copied().unwrap_or(0),
                process_name: name,
                window_title: title,
                process_id: pid,
                window_count: count,
            }
        })
        .collect();
    sources.sort_by(|left, right| {
        right.window_count.cmp(&left.window_count).then_with(|| {
            left.process_name
                .to_ascii_lowercase()
                .cmp(&right.process_name.to_ascii_lowercase())
        })
    });
    sources.truncate(100);
    sources
}

/// Summary text after a non-empty scan.
#[must_use]
pub fn popup_scan_summary(count: usize) -> String {
    if count == 0 {
        POPUP_EMPTY_SUMMARY.into()
    } else {
        format!(
            "{count} app(s) own visible windows. Allowed apps stay in the list but are ignored; select Allowed again to revoke."
        )
    }
}

/// Status message after toggling the allow state of an app.
#[must_use]
pub fn popup_toggle_status(process_name: &str, now_allowed: bool) -> String {
    if now_allowed {
        format!("{process_name} will be ignored on the next scan.")
    } else {
        format!("{process_name} is no longer allowed and will be listed again.")
    }
}

/// Status message after revoking an app from the allow list.
#[must_use]
pub fn popup_revoke_status(process_name: &str) -> String {
    format!("{process_name} was removed from the allow list and will be listed again.")
}

/// Record one sighting per app per scan, keeping entries from the last 30 days.
/// Returns sighting counts keyed by lowercase process name.
pub fn record_sightings(
    history: &mut BTreeMap<String, Vec<i64>>,
    names: &[String],
    now_unix: i64,
) -> HashMap<String, u32> {
    let cutoff = now_unix - 30 * 24 * 60 * 60;
    let mut counts = HashMap::new();
    for name in names {
        let key = history
            .keys()
            .find(|existing| existing.eq_ignore_ascii_case(name))
            .cloned()
            .unwrap_or_else(|| name.to_ascii_lowercase());
        let dates = history.entry(key).or_default();
        dates.retain(|date| *date >= cutoff);
        dates.push(now_unix);
        counts.insert(
            name.to_ascii_lowercase(),
            u32::try_from(dates.len()).unwrap_or(u32::MAX),
        );
    }
    history.retain(|_, dates| dates.iter().any(|date| *date >= cutoff));
    counts
}

/// Count for an app in the stored history, case-insensitive.
#[must_use]
pub fn history_count(history: &BTreeMap<String, Vec<i64>>, name: &str) -> u32 {
    history
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map_or(0, |(_, dates)| {
            u32::try_from(dates.len()).unwrap_or(u32::MAX)
        })
}

/// Sort allowed names case-insensitively, matching `GetAllowedAsync`.
#[must_use]
pub fn sorted_allowed(allowed: &[String]) -> Vec<String> {
    let mut sorted = allowed.to_vec();
    sorted.sort_by_key(|left| left.to_ascii_lowercase());
    sorted
}
