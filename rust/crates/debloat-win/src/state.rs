// SPDX-License-Identifier: GPL-3.0-or-later
//! Plan, target, journal and helper outcome data types.

use serde::{Deserialize, Serialize};

use crate::model::{DebloatTweak, RegistryValueState};

/// Plan item status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebloatPlanStatus {
    /// Runnable.
    Ready,
    /// Skips the current OS or build.
    SkippedOs,
    /// Unsupported action type or unknown id.
    SkippedUnsupported,
    /// Targets a protected package.
    SkippedProtected,
    /// Conflicts with another selected tweak.
    SkippedConflict,
}

impl DebloatPlanStatus {
    /// Exact C# enum member name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::SkippedOs => "SkippedOs",
            Self::SkippedUnsupported => "SkippedUnsupported",
            Self::SkippedProtected => "SkippedProtected",
            Self::SkippedConflict => "SkippedConflict",
        }
    }
}

/// One planned tweak with its status and refusal reason.
#[derive(Clone, Debug, PartialEq)]
pub struct DebloatPlanItem {
    /// Planned tweak.
    pub tweak: DebloatTweak,
    /// Status.
    pub status: DebloatPlanStatus,
    /// Refusal reason, empty when ready.
    pub reason: String,
}

impl DebloatPlanItem {
    /// True when the item can run.
    #[must_use]
    pub const fn is_runnable(&self) -> bool {
        matches!(self.status, DebloatPlanStatus::Ready)
    }
}

/// Ordered plan with refusal state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebloatPlan {
    /// Planned items.
    pub items: Vec<DebloatPlanItem>,
}

impl DebloatPlan {
    /// Runnable tweaks in plan order.
    pub fn runnable(&self) -> impl Iterator<Item = &DebloatTweak> {
        self.items
            .iter()
            .filter(|item| item.is_runnable())
            .map(|item| &item.tweak)
    }

    /// True when any runnable tweak needs a reboot.
    #[must_use]
    pub fn requires_reboot(&self) -> bool {
        self.runnable().any(|tweak| tweak.requires_reboot)
    }

    /// True when any runnable tweak needs an Explorer restart.
    #[must_use]
    pub fn requires_explorer_restart(&self) -> bool {
        self.runnable().any(|tweak| tweak.requires_explorer_restart)
    }

    /// True when any runnable tweak has High risk.
    #[must_use]
    pub fn has_high_risk(&self) -> bool {
        self.runnable()
            .any(|tweak| tweak.risk.eq_ignore_ascii_case("High"))
    }
}

/// One local user profile without secrets.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatUserProfile {
    /// Profile folder name.
    pub name: String,
    /// Account SID.
    pub sid: String,
    /// Profile path.
    pub profile_path: String,
    /// True when the hive is loaded.
    pub is_loaded: bool,
    /// True when this is the current account.
    pub is_current_user: bool,
}

/// Target kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebloatTargetKind {
    /// Signed-in account.
    CurrentUser,
    /// Another local account.
    OtherUser,
    /// Default profile (sysprep).
    DefaultUser,
}

impl DebloatTargetKind {
    /// Exact C# enum member name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CurrentUser => "CurrentUser",
            Self::OtherUser => "OtherUser",
            Self::DefaultUser => "DefaultUser",
        }
    }
}

/// Resolved typed target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebloatTarget {
    /// Normalized target token.
    pub token: String,
    /// Target kind.
    pub kind: DebloatTargetKind,
    /// Display name.
    pub display_name: String,
    /// Mount root (`HKCU` or `HKU\...`).
    pub mount_root: String,
    /// True when the helper must load and unload the hive.
    pub needs_load: bool,
    /// Hive file path when loading is needed.
    pub hive_file: Option<String>,
    /// Warning text shown to the user.
    pub warning: String,
}

/// Target resolution result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebloatTargetResolution {
    /// Resolved target when successful.
    pub target: Option<DebloatTarget>,
    /// Failure message when not successful.
    pub message: String,
}

/// One applied tweak with its exact pre-state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatJournalEntry {
    /// Catalog tweak id.
    pub tweak_id: String,
    /// Display title.
    pub title: String,
    /// Applied timestamp in UTC.
    pub applied_at_utc: String,
    /// Pre-state values.
    pub before: Vec<RegistryValueState>,
}

/// One apply run record.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatRunRecord {
    /// Record schema version.
    pub schema_version: i64,
    /// Run id.
    pub run_id: String,
    /// Start timestamp in UTC.
    pub started_at_utc: String,
    /// Finish timestamp in UTC.
    pub finished_at_utc: Option<String>,
    /// True when all runnable tweaks finished.
    pub completed: bool,
    /// True when the run was rolled back.
    pub rolled_back: bool,
    /// True when the run was undone.
    pub undone: bool,
    /// Failure or summary text.
    pub failure_message: String,
    /// Restore point status text.
    pub restore_point_status: String,
    /// Backup file path.
    pub backup_path: String,
    /// Typed user target token.
    pub target_user: String,
    /// True when the plan needs a reboot.
    pub requires_reboot: bool,
    /// True when the plan needs an Explorer restart.
    pub requires_explorer_restart: bool,
    /// Applied entries in apply order.
    pub entries: Vec<DebloatJournalEntry>,
}

/// Helper outcome matching C# `DebloatHelperOutcome`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebloatHelperOutcome {
    /// True when the command completed.
    pub success: bool,
    /// True when the user declined elevation.
    pub cancelled: bool,
    /// True when a failed apply restored its own partial changes.
    pub rolled_back: bool,
    /// Detection result for detect calls.
    pub detected: Option<bool>,
    /// Human-readable message.
    pub message: String,
    /// Registry states.
    pub values: Vec<RegistryValueState>,
    /// Resolved target display text.
    pub target_user: String,
}

impl DebloatHelperOutcome {
    /// Failure outcome with the message and no values.
    #[must_use]
    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            ..Self::default()
        }
    }
}
