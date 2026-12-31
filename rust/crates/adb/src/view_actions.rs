// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure package selection, review, apply and snapshot text rules ported from the C#
//! view models (`AndroidPackageViewModel`, `AndroidPackageViewModel.Backup`).

use std::collections::BTreeSet;

use crate::package::{
    AndroidPackage, PackageAction, PackageActionRequest, PackageActionResult, PackageBatchResult,
    PackageResultStatus, PackageState,
};

/// Selection actions accepted from the Android tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionAction {
    /// Select every visible package.
    SelectAll,
    /// Clear the selection.
    Clear,
    /// Toggle every visible package.
    Invert,
    /// Select every package whose tier is `Safe`.
    Recommended,
}

impl SelectionAction {
    /// Parses a request action token.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "select-all" => Some(Self::SelectAll),
            "clear" => Some(Self::Clear),
            "invert" => Some(Self::Invert),
            "recommended" => Some(Self::Recommended),
            _ => None,
        }
    }
}

/// Applies a selection action to the selected id set using the visible ids.
pub fn apply_selection_action(
    action: SelectionAction,
    packages: &[AndroidPackage],
    visible: &[String],
    selected: &mut BTreeSet<String>,
) {
    match action {
        SelectionAction::SelectAll => selected.extend(visible.iter().cloned()),
        SelectionAction::Clear => selected.clear(),
        SelectionAction::Invert => {
            for id in visible {
                if !selected.remove(id) {
                    selected.insert(id.clone());
                }
            }
        }
        SelectionAction::Recommended => {
            *selected = packages
                .iter()
                .filter(|package| package.tier_text().eq_ignore_ascii_case("Safe"))
                .map(|package| package.id.clone())
                .collect();
        }
    }
}

/// True when a selected package is blocked by the Expert/denylist rule.
#[must_use]
pub fn package_blocked(
    package: &AndroidPackage,
    expert_mode: bool,
    expert_confirmation: &str,
) -> bool {
    package.is_denylisted() && !(expert_mode && expert_confirmation == package.id)
}

/// Action requested for a package's current state.
#[must_use]
pub fn request_for_package(package: &AndroidPackage) -> PackageActionRequest {
    PackageActionRequest {
        package_id: package.id.clone(),
        action: match package.state {
            PackageState::Uninstalled => PackageAction::Restore,
            PackageState::Enabled => PackageAction::Uninstall,
            PackageState::Disabled => PackageAction::Enable,
        },
    }
}

/// Inverse request for one successful action result.
#[must_use]
pub fn inverse_request(result: &PackageActionResult) -> PackageActionRequest {
    PackageActionRequest {
        package_id: result.package_id.clone(),
        action: match result.before {
            PackageState::Uninstalled => PackageAction::Restore,
            PackageState::Disabled => PackageAction::Disable,
            PackageState::Enabled => PackageAction::Enable,
        },
    }
}

/// Inverse requests for all `Ok` results in a batch.
#[must_use]
pub fn inverse_requests(results: &[PackageActionResult]) -> Vec<PackageActionRequest> {
    results
        .iter()
        .filter(|result| result.status == PackageResultStatus::Ok)
        .map(inverse_request)
        .collect()
}

/// Apply result text with verified flag.
#[must_use]
pub fn apply_result_text(result: &PackageBatchResult) -> String {
    format!(
        "{}\n{} applied · {} already · {} failed · {} blocked · verified: {}",
        result.message,
        result.ok_count(),
        result.already_count(),
        result.failed_count(),
        result.blocked_count(),
        if result.verified { "yes" } else { "no" }
    )
}

/// Snapshot restore result text.
#[must_use]
pub fn restore_result_text(result: &PackageBatchResult) -> String {
    format!(
        "Snapshot restore: {}\n{} applied · {} already · {} failed · {} blocked",
        result.message,
        result.ok_count(),
        result.already_count(),
        result.failed_count(),
        result.blocked_count()
    )
}

/// `Snapshot created: {id}`.
#[must_use]
pub fn snapshot_created_text(id: &str) -> String {
    format!("Snapshot created: {id}")
}

/// `Undo: {message}`.
#[must_use]
pub fn undo_result_text(message: &str) -> String {
    format!("Undo: {message}")
}

/// `Selection exported: {count} package id(s).`
#[must_use]
pub fn selection_exported_text(count: usize) -> String {
    format!("Selection exported: {count} package id(s).")
}

/// `Could not load FPM package list: {message}`.
#[must_use]
pub fn package_list_load_error_text(message: &str) -> String {
    format!("Could not load FPM package list: {message}")
}

/// `Could not open the Android action log: {error}`.
#[must_use]
pub fn open_log_error_text(error: &str) -> String {
    format!("Could not open the Android action log: {error}")
}

/// `Package batch failed: {error}`.
#[must_use]
pub fn package_batch_failed_text(error: &str) -> String {
    format!("Package batch failed: {error}")
}
