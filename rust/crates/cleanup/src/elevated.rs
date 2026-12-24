// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixed machine-wide cleanup targets, ported from C# `ElevatedCleanTargets` (card V10-R2-02).
//!
//! Both the catalog and the elevated helper read this list, so the client and the helper can
//! never disagree about a path. The helper accepts only these rule ids, never a path.

use serde::{Deserialize, Serialize};

use crate::environment::join;

/// One fixed machine-wide cleanup target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElevatedCleanTarget {
    /// Rule id the elevated helper accepts.
    pub rule_id: String,
    /// Name shown in the review.
    pub display_name: String,
    /// Resolved roots.
    pub roots: Vec<String>,
    /// Minimum file age in minutes.
    pub minimum_age_minutes: u32,
    /// True when Windows Update services are stopped first.
    pub stop_update_services: bool,
}

/// Returns all fixed targets in the C# order for the given Windows folder.
#[must_use]
pub fn all(windows_folder: &str) -> Vec<ElevatedCleanTarget> {
    vec![
        ElevatedCleanTarget {
            rule_id: "windows.system-temp".to_owned(),
            display_name: "Windows temporary files".to_owned(),
            roots: vec![join(windows_folder, "Temp")],
            minimum_age_minutes: 24 * 60,
            stop_update_services: false,
        },
        ElevatedCleanTarget {
            rule_id: "windows.update-cache".to_owned(),
            display_name: "Windows Update downloads".to_owned(),
            roots: vec![join(
                &join(windows_folder, "SoftwareDistribution"),
                "Download",
            )],
            minimum_age_minutes: 0,
            stop_update_services: true,
        },
        ElevatedCleanTarget {
            rule_id: "windows.logs".to_owned(),
            display_name: "Windows log files".to_owned(),
            roots: vec![join(windows_folder, "Logs")],
            minimum_age_minutes: 0,
            stop_update_services: false,
        },
        ElevatedCleanTarget {
            rule_id: "windows.prefetch".to_owned(),
            display_name: "Prefetch data".to_owned(),
            roots: vec![join(windows_folder, "Prefetch")],
            minimum_age_minutes: 0,
            stop_update_services: false,
        },
        ElevatedCleanTarget {
            rule_id: "windows.patchcache".to_owned(),
            display_name: "Installer patch cache ($PatchCache$)".to_owned(),
            roots: vec![join(&join(windows_folder, "Installer"), "$PatchCache$")],
            minimum_age_minutes: 0,
            stop_update_services: false,
        },
    ]
}

/// Mirrors C# `ElevatedCleanTargets.TryGet`: case-insensitive id match; unknown ids fall back
/// to the first target while returning `false`.
#[must_use]
pub fn try_get(rule_id: Option<&str>, windows_folder: &str) -> (bool, ElevatedCleanTarget) {
    let targets = all(windows_folder);
    let found = rule_id.is_some_and(|wanted| {
        targets
            .iter()
            .any(|target| target.rule_id.eq_ignore_ascii_case(wanted))
    });
    let selected = rule_id
        .and_then(|wanted| {
            targets
                .iter()
                .find(|target| target.rule_id.eq_ignore_ascii_case(wanted))
        })
        .cloned()
        .unwrap_or_else(|| targets[0].clone());
    (found, selected)
}

/// Mirrors C# `ElevatedCleanTargets.Get`; returns [`None`] for an unknown id.
#[must_use]
pub fn get(rule_id: &str, windows_folder: &str) -> Option<ElevatedCleanTarget> {
    all(windows_folder)
        .into_iter()
        .find(|target| target.rule_id.eq_ignore_ascii_case(rule_id))
}
