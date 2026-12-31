// SPDX-License-Identifier: GPL-3.0-or-later
//! Package scan and sequential apply engine (C# `Services/Android/PackageEngine.cs`): four
//! read-only list commands, sequential actions, and a verification re-scan after changes.

use std::collections::HashSet;

use crate::catalog::{
    FpmPackageCatalog, FpmPackageLoadResult, FpmPackageLoadStatus, load_embedded,
};
use crate::command::{AdbCommand, PackageListFilter, is_valid_package_id};
use crate::model::AdbDevice;
use crate::package::{
    AndroidPackage, DENYLIST_MESSAGE, PackageAction, PackageActionRequest, PackageActionResult,
    PackageApplyOptions, PackageBatchResult, PackageBatchStatus, PackageDependencyWarning,
    PackageResultStatus, PackageScan, PackageScanResult, PackageScanStatus, PackageState,
    already_in_state, apply_verified_states, build_summary, can_apply, command_for,
    dependency_warnings, empty_result, process_message, scan_failure,
};
use crate::parsers::parse_package_list;
use crate::service::{AdbProcessResult, is_device_disconnect};

/// Catalog source used by the scan.
pub trait PackageListProvider {
    /// Current loaded catalog, if any.
    fn current(&self) -> Option<&FpmPackageCatalog>;
    /// Loads the built-in catalog.
    fn load_built_in(&mut self) -> FpmPackageLoadResult;
}

/// Executes one typed command on a usable device.
pub trait AdbCommandExecutor {
    /// Runs `command` for `device`.
    fn execute(&mut self, device: &AdbDevice, command: &AdbCommand) -> AdbProcessResult;
}

/// Built-in catalog provider with a cached current catalog.
#[derive(Debug, Default)]
pub struct BuiltInPackageListProvider {
    current: Option<FpmPackageCatalog>,
}

impl BuiltInPackageListProvider {
    /// Creates an empty provider.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a provider with a preloaded catalog.
    #[must_use]
    pub fn with_catalog(catalog: FpmPackageCatalog) -> Self {
        Self {
            current: Some(catalog),
        }
    }

    /// Current catalog.
    #[must_use]
    pub fn current_catalog(&self) -> Option<&FpmPackageCatalog> {
        self.current.as_ref()
    }

    /// Sets the cached catalog.
    pub fn set_current(&mut self, catalog: FpmPackageCatalog) {
        self.current = Some(catalog);
    }
}

impl PackageListProvider for BuiltInPackageListProvider {
    fn current(&self) -> Option<&FpmPackageCatalog> {
        self.current.as_ref()
    }

    fn load_built_in(&mut self) -> FpmPackageLoadResult {
        let result = load_embedded();
        if result.status == FpmPackageLoadStatus::Ready {
            self.current.clone_from(&result.catalog);
        }
        result
    }
}

/// Package scan and batch engine.
pub struct PackageEngine<'a> {
    lists: &'a mut dyn PackageListProvider,
    adb: &'a mut dyn AdbCommandExecutor,
}

impl<'a> PackageEngine<'a> {
    /// Creates an engine over a catalog provider and command executor.
    pub fn new(
        lists: &'a mut dyn PackageListProvider,
        adb: &'a mut dyn AdbCommandExecutor,
    ) -> Self {
        Self { lists, adb }
    }

    /// Scans packages for one device and user.
    pub fn scan(
        &mut self,
        device: &AdbDevice,
        user_id: i32,
        is_cancelled: &dyn Fn() -> bool,
    ) -> PackageScanResult {
        if !device.is_usable() {
            return PackageScanResult {
                status: PackageScanStatus::Unavailable,
                message: "The Android device is not authorized; package scanning is read-only and needs a ready device.".to_owned(),
                scan: None,
            };
        }
        if user_id < 0 {
            return PackageScanResult {
                status: PackageScanStatus::Failed,
                message: "Android user id must be zero or greater.".to_owned(),
                scan: None,
            };
        }
        if is_cancelled() {
            return PackageScanResult {
                status: PackageScanStatus::Failed,
                message: "Package scan was cancelled.".to_owned(),
                scan: None,
            };
        }
        let catalog = if let Some(current) = self.lists.current() {
            current.clone()
        } else {
            let loaded = self.lists.load_built_in();
            match (loaded.status, loaded.catalog) {
                (FpmPackageLoadStatus::Ready, Some(catalog)) => catalog,
                _ => {
                    return PackageScanResult {
                        status: PackageScanStatus::Failed,
                        message: format!("The FPM package list is unavailable: {}", loaded.message),
                        scan: None,
                    };
                }
            }
        };
        let mut outputs = std::collections::BTreeMap::new();
        for filter in [
            PackageListFilter::All,
            PackageListFilter::System,
            PackageListFilter::Enabled,
            PackageListFilter::Disabled,
        ] {
            let result = self.adb.execute(
                device,
                &AdbCommand::list_packages(&device.serial, user_id, filter),
            );
            if !result.success() {
                return scan_failure(&result, "Package scan failed");
            }
            outputs.insert(filter, result.standard_output);
        }
        let to_set = |filter: PackageListFilter| -> HashSet<String> {
            parse_package_list(outputs.get(&filter).map_or("", String::as_str))
                .into_iter()
                .collect()
        };
        let all = to_set(PackageListFilter::All);
        let system = to_set(PackageListFilter::System);
        let enabled = to_set(PackageListFilter::Enabled);
        let disabled = to_set(PackageListFilter::Disabled);
        let mut packages: Vec<AndroidPackage> = all
            .iter()
            .map(|id| AndroidPackage {
                id: id.clone(),
                state: if enabled.contains(id) {
                    PackageState::Enabled
                } else if disabled.contains(id) {
                    PackageState::Disabled
                } else {
                    PackageState::Uninstalled
                },
                is_system: system.contains(id),
                metadata: catalog.find(id).cloned(),
            })
            .collect();
        packages.sort_by(|left, right| {
            left.id
                .to_ascii_lowercase()
                .cmp(&right.id.to_ascii_lowercase())
                .then_with(|| left.id.cmp(&right.id))
        });
        let count = packages.len();
        PackageScanResult {
            status: PackageScanStatus::Ready,
            message: format!("{count} package(s) scanned."),
            scan: Some(PackageScan {
                serial: device.serial.clone(),
                user_id,
                packages,
            }),
        }
    }

    /// Applies requested actions after a fresh scan and verifies successful changes.
    #[allow(clippy::too_many_lines)]
    pub fn apply(
        &mut self,
        device: &AdbDevice,
        user_id: i32,
        requests: &[PackageActionRequest],
        options: &PackageApplyOptions,
        is_cancelled: &dyn Fn() -> bool,
    ) -> PackageBatchResult {
        let scan_result = self.scan(device, user_id, is_cancelled);
        let Some(scan) = scan_result
            .scan
            .as_ref()
            .filter(|_| scan_result.status == PackageScanStatus::Ready)
        else {
            return PackageBatchResult {
                status: if scan_result.status == PackageScanStatus::Disconnected {
                    PackageBatchStatus::StoppedDisconnected
                } else {
                    PackageBatchStatus::NotStarted
                },
                message: scan_result.message,
                results: Vec::new(),
                remaining_count: requests.len(),
                verified: false,
                verified_scan: None,
                dependency_warnings: Vec::new(),
            };
        };
        let mut results: Vec<PackageActionResult> = Vec::new();
        let mut status = PackageBatchStatus::Completed;
        let mut remaining = 0_usize;
        let mut message = String::new();
        for request in requests {
            if is_cancelled() {
                status = PackageBatchStatus::Cancelled;
                remaining = requests.len().saturating_sub(results.len());
                message.clear();
                message.push_str("Package batch cancelled.");
                break;
            }
            let Some(package) = scan.find(&request.package_id) else {
                results.push(empty_result(
                    request,
                    PackageState::Uninstalled,
                    PackageResultStatus::Failed,
                    "The package was not present in the scan.",
                ));
                continue;
            };
            if !is_valid_package_id(&request.package_id) {
                results.push(empty_result(
                    request,
                    package.state,
                    PackageResultStatus::Failed,
                    "The package id is malformed.",
                ));
                continue;
            }
            let expert_confirmed = options.expert_mode
                && options
                    .expert_confirmation
                    .as_deref()
                    .is_some_and(|confirmation| confirmation == package.id);
            if package.is_denylisted() && !expert_confirmed {
                results.push(empty_result(
                    request,
                    package.state,
                    PackageResultStatus::BlockedDenylist,
                    DENYLIST_MESSAGE,
                ));
                continue;
            }
            let action = if options.disable_instead_of_uninstall
                && request.action == PackageAction::Uninstall
            {
                PackageAction::Disable
            } else {
                request.action
            };
            let (already, already_message) = already_in_state(package, action);
            if already {
                results.push(crate::package::action_result(
                    request,
                    action,
                    package.state,
                    Some(package.state),
                    PackageResultStatus::Already,
                    already_message,
                ));
                continue;
            }
            let (can, invalid_message) = can_apply(package, action);
            if !can {
                results.push(empty_result(
                    request,
                    package.state,
                    PackageResultStatus::Failed,
                    invalid_message,
                ));
                continue;
            }
            let command = command_for(device, &package.id, action, user_id);
            if let Err(error) = crate::command::build(&command) {
                results.push(empty_result(
                    request,
                    package.state,
                    PackageResultStatus::Failed,
                    &error.exception_message(),
                ));
                continue;
            }
            let result = self.adb.execute(device, &command);
            if result.success() {
                results.push(crate::package::action_result(
                    request,
                    action,
                    package.state,
                    None,
                    PackageResultStatus::Ok,
                    &format!("{action} command completed."),
                ));
                continue;
            }
            let failure = process_message(&result);
            results.push(empty_result(
                request,
                package.state,
                PackageResultStatus::Failed,
                &failure,
            ));
            if is_device_disconnect(&result) {
                status = PackageBatchStatus::StoppedDisconnected;
                remaining = requests.len().saturating_sub(results.len());
                message.clear();
                message.push_str(
                    "The device disconnected; the remaining package actions were not run.",
                );
                break;
            }
        }
        let changed = results
            .iter()
            .any(|result| result.status == PackageResultStatus::Ok);
        let mut verified = false;
        let mut verified_scan = None;
        let mut verification_message = None;
        if status == PackageBatchStatus::Completed && changed {
            let verify = self.scan(device, user_id, is_cancelled);
            if verify.status == PackageScanStatus::Ready {
                if let Some(scan) = verify.scan {
                    verified = true;
                    apply_verified_states(&mut results, &scan);
                    verified_scan = Some(scan);
                }
            } else {
                verification_message =
                    Some(format!("State verification failed: {}", verify.message));
                if verify.status == PackageScanStatus::Disconnected {
                    status = PackageBatchStatus::StoppedDisconnected;
                }
            }
        }
        let selected: Vec<AndroidPackage> = scan
            .packages
            .iter()
            .filter(|package| {
                requests
                    .iter()
                    .any(|action| action.package_id == package.id)
            })
            .cloned()
            .collect();
        let warnings: Vec<PackageDependencyWarning> = dependency_warnings(&selected);
        message = match status {
            PackageBatchStatus::StoppedDisconnected | PackageBatchStatus::Cancelled => message,
            _ => build_summary(&results),
        };
        if let Some(verification) = verification_message {
            message.push(' ');
            message.push_str(&verification);
        }
        PackageBatchResult {
            status,
            message,
            results,
            remaining_count: remaining,
            verified,
            verified_scan,
            dependency_warnings: warnings,
        }
    }
}
