// SPDX-License-Identifier: GPL-3.0-or-later
//! Cleanup review profiles and modes, ported from C# `CleanupProfiles.cs` and
//! `CleanupModes` (card V10-R2-02).

use serde::{Deserialize, Serialize};

use crate::catalog::Tier;
use crate::scanner::ScanCandidate;

/// Review preset kind; mirrors C# `CleanupProfileKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CleanupProfileKind {
    /// Safe-tier rows only.
    QuickClean,
    /// Safe `dev.*` and `ai.*` rows.
    DeveloperClean,
    /// Safe `ai.*` rows.
    AiWorkspaceClean,
    /// Safe `browser.*` rows.
    BrowserClean,
    /// Safe `windows.*` rows.
    WindowsClean,
    /// Every Safe and Caution row.
    DeepReview,
}

/// One review preset; mirrors C# `CleanupProfile`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CleanupProfile {
    /// Stable id.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One-line hint.
    pub hint: &'static str,
    /// Preset kind.
    pub kind: CleanupProfileKind,
}

/// All review presets in C# order.
#[must_use]
pub fn profiles() -> Vec<CleanupProfile> {
    vec![
        CleanupProfile {
            id: "quick",
            name: "Quick Clean",
            hint: "Safe-tier temporary files and disposable caches only. Caution and Opt-in rows stay unticked.",
            kind: CleanupProfileKind::QuickClean,
        },
        CleanupProfile {
            id: "developer",
            name: "Developer Clean",
            hint: "Developer, IDE and package-manager caches: dev.* and ai.* Safe rows. Caution rows stay unticked.",
            kind: CleanupProfileKind::DeveloperClean,
        },
        CleanupProfile {
            id: "ai",
            name: "AI Workspace Clean",
            hint: "Supported AI IDE/agent caches and logs only. Prompts, chat history, workspace state, models and credentials are never roots.",
            kind: CleanupProfileKind::AiWorkspaceClean,
        },
        CleanupProfile {
            id: "browsers",
            name: "Browser Clean",
            hint: "Edge, Chrome, Brave and Firefox caches only. Cookies, history and sessions are never touched. Close the browser first.",
            kind: CleanupProfileKind::BrowserClean,
        },
        CleanupProfile {
            id: "windows",
            name: "Windows Clean",
            hint: "Safe-tier Windows temp, Update, reports, shader and Recycle Bin rows. Logs and Prefetch stay unticked.",
            kind: CleanupProfileKind::WindowsClean,
        },
        CleanupProfile {
            id: "deep",
            name: "Deep Review",
            hint: "Ticks every Safe and Caution row so every category can be reviewed. Opt-in and running-app rows stay unticked; approval is still required.",
            kind: CleanupProfileKind::DeepReview,
        },
    ]
}

/// True when `profile` ticks a row with the given rule id, tier and running state.
///
/// Mirrors C# `CleanupProfileCatalog.Includes`.
#[must_use]
pub fn includes(profile: CleanupProfileKind, rule_id: &str, tier: Tier, is_running: bool) -> bool {
    if tier == Tier::OptIn || is_running {
        return false;
    }
    let lower = rule_id.to_lowercase();
    match profile {
        CleanupProfileKind::QuickClean => tier == Tier::Safe,
        CleanupProfileKind::DeveloperClean => {
            tier == Tier::Safe && (lower.starts_with("dev.") || lower.starts_with("ai."))
        }
        CleanupProfileKind::AiWorkspaceClean => tier == Tier::Safe && lower.starts_with("ai."),
        CleanupProfileKind::BrowserClean => tier == Tier::Safe && lower.starts_with("browser."),
        CleanupProfileKind::WindowsClean => tier == Tier::Safe && lower.starts_with("windows."),
        CleanupProfileKind::DeepReview => true,
    }
}

/// True when `profile` ticks `candidate`.
#[must_use]
pub fn includes_candidate(profile: CleanupProfileKind, candidate: &ScanCandidate) -> bool {
    includes(
        profile,
        &candidate.rule.id,
        candidate.rule.tier,
        candidate.is_running,
    )
}

/// One entry in the mode chooser; mirrors C# `CleanupMode`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupMode {
    /// Stable mode id.
    pub id: &'static str,
    /// Display label.
    pub label: &'static str,
    /// One-line hint.
    pub hint: &'static str,
    /// Preset applied by the mode; `None` for the health-check handoff.
    pub profile: Option<CleanupProfileKind>,
    /// True when the mode applies a profile preset.
    pub is_selectable: bool,
}

/// The one-click mode id.
pub const ONE_CLICK: &str = "one-click";
/// The health-check handoff id.
pub const FROM_HEALTH_CHECK: &str = "from-health-check";

/// All modes in C# order.
#[must_use]
pub fn modes() -> Vec<CleanupMode> {
    vec![
        CleanupMode {
            id: ONE_CLICK,
            label: "One-Click",
            hint: "Every Safe row across each supported category; Caution and Opt-in rows stay unticked.",
            profile: Some(CleanupProfileKind::QuickClean),
            is_selectable: true,
        },
        CleanupMode {
            id: "developer",
            label: "AI & Developer",
            hint: "AI IDE and developer package caches. Caution rows stay unticked.",
            profile: Some(CleanupProfileKind::DeveloperClean),
            is_selectable: true,
        },
        CleanupMode {
            id: "browsers",
            label: "Browser & Apps",
            hint: "Edge, Chrome, Brave and Firefox caches only; cookies, history and sessions stay.",
            profile: Some(CleanupProfileKind::BrowserClean),
            is_selectable: true,
        },
        CleanupMode {
            id: "windows",
            label: "Windows",
            hint: "Windows temp, Update, reports, shader and Recycle Bin rows; logs stay unticked.",
            profile: Some(CleanupProfileKind::WindowsClean),
            is_selectable: true,
        },
        CleanupMode {
            id: "custom",
            label: "Custom",
            hint: "Every Safe and Caution row so each one can be reviewed; Opt-in stays unticked.",
            profile: Some(CleanupProfileKind::DeepReview),
            is_selectable: true,
        },
        CleanupMode {
            id: FROM_HEALTH_CHECK,
            label: "From Health check",
            hint: "Only the cards ticked in the health check.",
            profile: None,
            is_selectable: false,
        },
    ]
}

/// Finds a mode by id, case-insensitively.
#[must_use]
pub fn find_mode(id: Option<&str>) -> Option<CleanupMode> {
    id.and_then(|wanted| {
        modes()
            .into_iter()
            .find(|mode| mode.id.eq_ignore_ascii_case(wanted))
    })
}

/// Ticks the rows the mode owns and clears the rest; returns how many are ticked.
///
/// Mirrors C# `CleanupModes.Apply`: a mode without a profile keeps the current ticks.
pub fn apply_mode(mode: &CleanupMode, rows: &mut [ScanCandidate]) -> usize {
    let Some(kind) = mode.profile else {
        return rows.iter().filter(|row| row.is_selected).count();
    };
    let mut ticked = 0;
    for row in rows.iter_mut() {
        row.is_selected = includes_candidate(kind, row);
        if row.is_selected {
            ticked += 1;
        }
    }
    ticked
}
