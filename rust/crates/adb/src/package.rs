// SPDX-License-Identifier: GPL-3.0-or-later
//! Android package models (C# `Core/Android/PackageModels.cs`).

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::catalog::{FpmPackageEntry, FpmRemovalTier};

pub use crate::package_rules::{
    DENYLIST_MESSAGE, action_result, already_in_state, apply_verified_states, build_summary,
    can_apply, command_for, dependency_warnings, empty_result, is_denylisted, process_message,
    scan_failure,
};

/// Installed state for one user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageState {
    /// Enabled.
    Enabled,
    /// Disabled for user.
    Disabled,
    /// Uninstalled for user.
    Uninstalled,
}

/// Package action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageAction {
    /// Uninstall for user.
    Uninstall,
    /// Disable for user.
    Disable,
    /// Restore existing package.
    Restore,
    /// Enable for user.
    Enable,
}

impl fmt::Display for PackageAction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Uninstall => "Uninstall",
            Self::Disable => "Disable",
            Self::Restore => "Restore",
            Self::Enable => "Enable",
        })
    }
}

/// Per-package result status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageResultStatus {
    /// Applied.
    Ok,
    /// Already in requested state.
    Already,
    /// Failed.
    Failed,
    /// Refused by denylist.
    BlockedDenylist,
}

/// Scan status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageScanStatus {
    /// Scan ready.
    Ready,
    /// Device not usable.
    Unavailable,
    /// Device disconnected.
    Disconnected,
    /// Scan failed.
    Failed,
}

/// Batch status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageBatchStatus {
    /// Batch completed.
    Completed,
    /// Device disconnected.
    StoppedDisconnected,
    /// Cancelled.
    Cancelled,
    /// Not started.
    NotStarted,
}

/// Dependency warning kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageDependencyKind {
    /// Package requires others.
    DependsOn,
    /// Others need this package.
    NeededBy,
}

/// One package on a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AndroidPackage {
    /// Package id.
    pub id: String,
    /// State.
    pub state: PackageState,
    /// True when system package.
    pub is_system: bool,
    /// Catalog metadata when known.
    pub metadata: Option<FpmPackageEntry>,
}

impl AndroidPackage {
    /// List/source text.
    #[must_use]
    pub fn list_text(&self) -> &'static str {
        self.metadata
            .as_ref()
            .map_or("Unlisted", |entry| entry.source_text())
    }

    /// Tier text.
    #[must_use]
    pub fn tier_text(&self) -> &'static str {
        self.metadata
            .as_ref()
            .map_or("Unlisted", |entry| entry.tier_text())
    }

    /// Description or fallback.
    #[must_use]
    pub fn description(&self) -> &str {
        self.metadata
            .as_ref()
            .filter(|entry| !entry.description.is_empty())
            .map_or("No description available.", |entry| {
                entry.description.as_str()
            })
    }

    /// Dependencies metadata.
    #[must_use]
    pub fn dependencies(&self) -> &[String] {
        self.metadata
            .as_ref()
            .map_or(&[], |entry| entry.dependencies.as_slice())
    }

    /// Needed-by metadata.
    #[must_use]
    pub fn needed_by(&self) -> &[String] {
        self.metadata
            .as_ref()
            .map_or(&[], |entry| entry.needed_by.as_slice())
    }

    /// True when protected by the denylist or Expert tier.
    #[must_use]
    pub fn is_denylisted(&self) -> bool {
        is_denylisted(&self.id)
            || self
                .metadata
                .as_ref()
                .is_some_and(|entry| entry.tier == FpmRemovalTier::Expert)
    }

    /// True when selectable in normal/expert mode.
    #[must_use]
    pub fn is_selectable(&self, expert_mode: bool) -> bool {
        expert_mode
            || self
                .metadata
                .as_ref()
                .is_some_and(|entry| entry.tier != FpmRemovalTier::Unlisted)
    }

    /// State label.
    #[must_use]
    pub fn state_text(&self) -> &'static str {
        state_text(self.state)
    }
}

fn state_text(state: PackageState) -> &'static str {
    match state {
        PackageState::Enabled => "Enabled",
        PackageState::Disabled => "Disabled",
        PackageState::Uninstalled => "Uninstalled",
    }
}

/// A scan of all packages for one user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageScan {
    /// Device serial.
    pub serial: String,
    /// User id.
    pub user_id: i32,
    /// Packages in scan order.
    pub packages: Vec<AndroidPackage>,
}

impl PackageScan {
    /// Lookup by id.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&AndroidPackage> {
        self.packages.iter().find(|package| package.id == id)
    }

    /// Packages indexed by id.
    #[must_use]
    pub fn by_id(&self) -> BTreeMap<&str, &AndroidPackage> {
        self.packages
            .iter()
            .map(|package| (package.id.as_str(), package))
            .collect()
    }

    /// System package count.
    #[must_use]
    pub fn system_count(&self) -> usize {
        self.packages
            .iter()
            .filter(|package| package.is_system)
            .count()
    }

    /// Enabled count.
    #[must_use]
    pub fn enabled_count(&self) -> usize {
        self.count_state(PackageState::Enabled)
    }

    /// Disabled count.
    #[must_use]
    pub fn disabled_count(&self) -> usize {
        self.count_state(PackageState::Disabled)
    }

    /// Uninstalled count.
    #[must_use]
    pub fn uninstalled_count(&self) -> usize {
        self.count_state(PackageState::Uninstalled)
    }

    fn count_state(&self, state: PackageState) -> usize {
        self.packages
            .iter()
            .filter(|package| package.state == state)
            .count()
    }
}

/// Scan result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageScanResult {
    /// Status.
    pub status: PackageScanStatus,
    /// Message.
    pub message: String,
    /// Scan.
    pub scan: Option<PackageScan>,
}

/// One requested action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageActionRequest {
    /// Package id.
    pub package_id: String,
    /// Requested action.
    pub action: PackageAction,
}

/// Batch options.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageApplyOptions {
    /// Turn Uninstall into Disable.
    pub disable_instead_of_uninstall: bool,
    /// Allow Expert packages with exact confirmation.
    pub expert_mode: bool,
    /// Exact typed package id.
    pub expert_confirmation: Option<String>,
}

/// One action result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageActionResult {
    /// Requested package.
    pub package_id: String,
    /// Originally requested action.
    pub requested_action: PackageAction,
    /// Action actually used.
    pub action: PackageAction,
    /// State before.
    pub before: PackageState,
    /// State after when verified/already.
    pub after: Option<PackageState>,
    /// Result status.
    pub status: PackageResultStatus,
    /// Message.
    pub message: String,
}

/// One dependency warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageDependencyWarning {
    /// Kind.
    pub kind: PackageDependencyKind,
    /// Package id.
    pub package_id: String,
    /// Related ids.
    pub related_ids: Vec<String>,
    /// Warning text.
    pub message: String,
}

/// Batch result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageBatchResult {
    /// Status.
    pub status: PackageBatchStatus,
    /// Message.
    pub message: String,
    /// Per-action results.
    pub results: Vec<PackageActionResult>,
    /// Remaining count.
    pub remaining_count: usize,
    /// True when re-scan verified the state.
    pub verified: bool,
    /// Verification scan.
    pub verified_scan: Option<PackageScan>,
    /// Dependency warnings.
    pub dependency_warnings: Vec<PackageDependencyWarning>,
}

impl PackageBatchResult {
    /// Count of Ok results.
    #[must_use]
    pub fn ok_count(&self) -> usize {
        self.count_status(PackageResultStatus::Ok)
    }

    /// Count of Already results.
    #[must_use]
    pub fn already_count(&self) -> usize {
        self.count_status(PackageResultStatus::Already)
    }

    /// Count of Failed results.
    #[must_use]
    pub fn failed_count(&self) -> usize {
        self.count_status(PackageResultStatus::Failed)
    }

    /// Count of blocked results.
    #[must_use]
    pub fn blocked_count(&self) -> usize {
        self.count_status(PackageResultStatus::BlockedDenylist)
    }

    /// True when at least one change happened.
    #[must_use]
    pub fn has_changes(&self) -> bool {
        self.ok_count() > 0
    }

    /// True when there are failures or blocked items.
    #[must_use]
    pub fn has_failures(&self) -> bool {
        self.failed_count() > 0 || self.blocked_count() > 0
    }

    fn count_status(&self, status: PackageResultStatus) -> usize {
        self.results
            .iter()
            .filter(|result| result.status == status)
            .count()
    }
}
