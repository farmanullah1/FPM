// SPDX-License-Identifier: GPL-3.0-or-later
//! Denylist, dependency warnings and package engine rules
//! (C# `Core/Android/PackageDenylist.cs`, `PackageDependencyWarnings.cs`,
//! `Services/Android/PackageEngineRules.cs`).

use std::collections::HashSet;

use crate::command::AdbCommand;
use crate::model::AdbDevice;
use crate::package::{
    AndroidPackage, PackageAction, PackageActionRequest, PackageActionResult,
    PackageDependencyKind, PackageDependencyWarning, PackageResultStatus, PackageScan,
    PackageScanResult, PackageScanStatus, PackageState,
};
use crate::service::AdbProcessResult;

/// Protected system package message.
pub const DENYLIST_MESSAGE: &str = "Protected system package. It cannot be uninstalled or disabled without Expert mode and typing the exact package name; removing it can cause a bootloop or factory reset.";

const CRITICAL_PACKAGES: &[&str] = &[
    "android",
    "com.android.systemui",
    "com.android.phone",
    "com.android.server.telecom",
    "com.android.providers.settings",
    "com.android.providers.telephony",
    "com.android.settings",
    "com.android.shell",
    "com.android.packageinstaller",
    "com.google.android.packageinstaller",
    "com.android.permissioncontroller",
    "com.google.android.permissioncontroller",
    "com.android.launcher",
    "com.android.launcher3",
    "com.google.android.apps.nexuslauncher",
    "com.android.setupwizard",
    "com.google.android.setupwizard",
    "com.android.provision",
    "com.android.certinstaller",
    "com.android.keychain",
    "com.android.location.fused",
    "com.android.mms.service",
    "com.android.phone.a_overlay",
    "com.android.server.telecom.a_overlay",
    "com.sec.android.app.launcher",
    "com.miui.home",
    "com.huawei.android.launcher",
    "com.oneplus.launcher",
    "com.coloros.launcher",
    "com.oppo.launcher",
    "com.vivo.launcher",
    "com.transsion.XOSLauncher",
    "com.tcl.launcher",
    "com.motorola.launcher3",
    "com.sonymobile.home",
    "com.samsung.android.SettingsReceiver",
    "com.miui.securitycenter",
    "com.miui.securitycore",
    "com.miui.securityadd",
    "com.miui.core",
    "com.miui.rom",
    "com.xiaomi.misettings",
    "com.coloros.securitypermission",
    "com.samsung.android.kgclient",
    "com.samsung.android.storage.watchstoragemanager",
    "com.motorola.android.providers.settings",
    "com.android.updater",
];

/// True when the package id is on the critical denylist.
#[must_use]
pub fn is_denylisted(package_id: &str) -> bool {
    CRITICAL_PACKAGES.contains(&package_id)
}

/// Builds dependency warnings for the selected packages.
#[must_use]
pub fn dependency_warnings(selected: &[AndroidPackage]) -> Vec<PackageDependencyWarning> {
    let mut warnings = Vec::new();
    for package in selected {
        add_warning(
            &mut warnings,
            package,
            PackageDependencyKind::DependsOn,
            package.dependencies(),
            "requires",
        );
        add_warning(
            &mut warnings,
            package,
            PackageDependencyKind::NeededBy,
            package.needed_by(),
            "is needed by",
        );
    }
    warnings
}

fn add_warning(
    warnings: &mut Vec<PackageDependencyWarning>,
    package: &AndroidPackage,
    kind: PackageDependencyKind,
    related: &[String],
    relationship: &str,
) {
    let mut seen = HashSet::new();
    let ids: Vec<String> = related
        .iter()
        .filter(|id| !id.trim().is_empty() && seen.insert((*id).clone()))
        .cloned()
        .collect();
    if ids.is_empty() {
        return;
    }
    warnings.push(PackageDependencyWarning {
        kind,
        package_id: package.id.clone(),
        message: format!(
            "{} {relationship} {}; review the related packages before applying this batch.",
            package.id,
            ids.join(", ")
        ),
        related_ids: ids,
    });
}

/// Result of the already-in-state check.
#[must_use]
pub fn already_in_state(package: &AndroidPackage, action: PackageAction) -> (bool, &'static str) {
    let message = match (action, package.state) {
        (PackageAction::Uninstall, PackageState::Uninstalled) => {
            "The package is already uninstalled for this user."
        }
        (PackageAction::Disable, PackageState::Disabled) => "The package is already disabled.",
        (PackageAction::Restore, state) if state != PackageState::Uninstalled => {
            "The package is already installed."
        }
        (PackageAction::Enable, PackageState::Enabled) => "The package is already enabled.",
        _ => return (false, ""),
    };
    (true, message)
}

/// Result of the can-apply check.
#[must_use]
pub fn can_apply(package: &AndroidPackage, action: PackageAction) -> (bool, &'static str) {
    if action == PackageAction::Disable && package.state == PackageState::Uninstalled {
        return (
            false,
            "The package is uninstalled; restore it before disabling it.",
        );
    }
    if action == PackageAction::Enable && package.state == PackageState::Uninstalled {
        return (
            false,
            "The package is uninstalled; restore it before enabling it.",
        );
    }
    (true, "")
}

/// Builds the typed command for a package action.
#[must_use]
pub fn command_for(
    device: &AdbDevice,
    package_id: &str,
    action: PackageAction,
    user_id: i32,
) -> AdbCommand {
    match action {
        PackageAction::Uninstall => {
            AdbCommand::uninstall_package(&device.serial, package_id, user_id)
        }
        PackageAction::Disable => AdbCommand::disable_package(&device.serial, package_id, user_id),
        PackageAction::Restore => AdbCommand::restore_package(&device.serial, package_id, user_id),
        PackageAction::Enable => AdbCommand::enable_package(&device.serial, package_id, user_id),
    }
}

/// Creates an action result.
#[must_use]
pub fn action_result(
    request: &PackageActionRequest,
    action: PackageAction,
    before: PackageState,
    after: Option<PackageState>,
    status: PackageResultStatus,
    message: &str,
) -> PackageActionResult {
    PackageActionResult {
        package_id: request.package_id.clone(),
        requested_action: request.action,
        action,
        before,
        after,
        status,
        message: message.to_owned(),
    }
}

/// Creates a result with no after state (failed, blocked or not present).
#[must_use]
pub fn empty_result(
    request: &PackageActionRequest,
    before: PackageState,
    status: PackageResultStatus,
    message: &str,
) -> PackageActionResult {
    action_result(request, request.action, before, None, status, message)
}

/// Replaces `after` on Ok results with the verified scan state.
pub fn apply_verified_states(results: &mut [PackageActionResult], verified_scan: &PackageScan) {
    for result in results {
        if result.status == PackageResultStatus::Ok
            && let Some(package) = verified_scan.find(&result.package_id)
        {
            result.after = Some(package.state);
        }
    }
}

/// Builds the oracle batch summary line.
#[must_use]
pub fn build_summary(results: &[PackageActionResult]) -> String {
    let count = |status| {
        results
            .iter()
            .filter(|result| result.status == status)
            .count()
    };
    format!(
        "{} succeeded, {} already, {} failed, {} blocked.",
        count(PackageResultStatus::Ok),
        count(PackageResultStatus::Already),
        count(PackageResultStatus::Failed),
        count(PackageResultStatus::BlockedDenylist)
    )
}

/// Failure message used by scan and batch rules.
#[must_use]
pub fn process_message(result: &AdbProcessResult) -> String {
    if result.cancelled {
        "cancelled".to_owned()
    } else if result.timed_out {
        "timed out".to_owned()
    } else {
        let combined = result.combined();
        if combined.is_empty() {
            format!("exit code {}", result.exit_code)
        } else {
            combined
        }
    }
}

/// Failed scan result helper.
#[must_use]
pub fn scan_failure(result: &AdbProcessResult, prefix: &str) -> PackageScanResult {
    PackageScanResult {
        status: if crate::service::is_device_disconnect(result) {
            PackageScanStatus::Disconnected
        } else {
            PackageScanStatus::Failed
        },
        message: format!("{prefix}: {}", process_message(result)),
        scan: None,
    }
}
