// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure Android tab view texts and selection rules ported from the C# view models
//! (`AndroidDebloatViewModel`, `AndroidPackageViewModel`, `PackageListViewModel`).

use crate::catalog::FpmPackageCatalog;
use crate::model::{AdbConnectionKind, AdbDevice, AdbDeviceInfo, AdbStatusKind, AdbUser};
use crate::package::{AndroidPackage, PackageScan, dependency_warnings};

/// Initial ADB status line.
pub const ADB_STATUS_NOT_CHECKED: &str = "ADB status: not checked.";
/// Status line while ADB is being checked.
pub const ADB_STATUS_CHECKING: &str = "ADB status: checking…";
/// Path line when ADB was not located.
pub const ADB_NOT_LOCATED: &str = "ADB: not located";
/// Device info line when no device is selected.
pub const NO_DEVICE_SELECTED: &str = "No Android device selected.";
/// Profile line before users are read.
pub const PROFILES_NOT_READ: &str = "Profiles: not read.";
/// Profile line while users are read.
pub const PROFILES_READING: &str = "Profiles: reading…";
/// Profile line when the user list is empty.
pub const PROFILES_NONE_REPORTED: &str = "Profiles: none reported.";
/// Device count line when no device is listed.
pub const NO_DEVICE_LISTED: &str = "No device listed";
/// Device info line while identity is read.
pub const READING_DEVICE_IDENTITY: &str = "Reading device identity…";
/// Device info line when identity could not be read.
pub const DEVICE_IDENTITY_UNAVAILABLE: &str =
    "Device identity is unavailable; refresh after authorizing the phone.";
/// Health line before a device is selected.
pub const HEALTH_PRE_CHECK: &str = "Health pre-check: refresh after selecting a device.";
/// Initial package status line.
pub const PACKAGES_UNAVAILABLE: &str = "Packages unavailable.";
/// Package status line when no device is authorized.
pub const PACKAGES_UNAVAILABLE_AUTHORIZED: &str =
    "Packages unavailable until a device is authorized.";
/// Package status line after a device is selected.
pub const DEVICE_SELECTED_REFRESH: &str = "Device selected. Refresh packages to scan.";
/// Package status line while a scan runs.
pub const SCANNING_PACKAGES: &str = "Scanning Android packages…";
/// Initial review text.
pub const REVIEW_DEFAULT: &str = "Select packages, then review.";
/// Review text when review is requested with nothing selected.
pub const REVIEW_NOTHING_SELECTED: &str = "Nothing selected.";
/// Review text when a protected package is applied outside expert rules.
pub const APPLY_BLOCKED_MESSAGE: &str =
    "Blocked: protected or Unsafe packages require Expert mode and the exact package id.";
/// Initial result text.
pub const RESULT_DEFAULT: &str = "No package actions have run.";
/// Result text while a batch runs.
pub const APPLYING_PACKAGE_ACTIONS: &str = "Applying package actions…";
/// Result text when the apply confirmation is declined.
pub const BATCH_CANCELLED: &str = "Batch cancelled. No package commands ran.";
/// Result text when undo finds no successful actions.
pub const UNDO_NOTHING: &str = "Nothing in the last batch can be undone.";
/// Result text when the undo confirmation is declined.
pub const UNDO_CANCELLED: &str = "Undo cancelled.";
/// Result text when the snapshot restore confirmation is declined.
pub const SNAPSHOT_RESTORE_CANCELLED: &str = "Snapshot restore cancelled.";
/// Result text when a snapshot cannot be read.
pub const SNAPSHOT_UNAVAILABLE: &str = "Snapshot is unavailable.";
/// Result text after selecting the safe preset.
pub const SAFE_PRESET_MESSAGE: &str = "Safe preset selected. Review before applying.";
/// Initial package list status.
pub const PACKAGE_LIST_NOT_LOADED: &str = "FPM package list: not loaded.";
/// Default package list info line.
pub const PACKAGE_LIST_INFO: &str = "The built-in first-party list loads automatically. Import a UAD list file you obtained yourself; FPM never bundles or downloads it.";
/// Default package list diff line.
pub const PACKAGE_LIST_DIFF: &str =
    "No list imported. FPM does not contact any network endpoint automatically.";
/// Package list status while loading.
pub const PACKAGE_LIST_LOADING: &str = "FPM package list: loading…";
/// Package list status when loading failed.
pub const PACKAGE_LIST_UNAVAILABLE: &str = "FPM package list: unavailable.";
/// Package list status while importing.
pub const PACKAGE_LIST_IMPORTING: &str = "FPM package list: importing…";
/// Package list status when import failed.
pub const PACKAGE_LIST_IMPORT_FAILED: &str = "FPM package list: import failed.";
/// Chinese OEM package-name warning.
pub const CHINESE_OEM_NOTE: &str = "Chinese OEM note: Xiaomi, Huawei and some other manufacturers can reuse AOSP package names for modified apps. Treat an AOSP recommendation as a hint to verify on the device, not as permission to remove it.";
/// Honest no-download note for this build.
pub const NO_DOWNLOAD_NOTE: &str = "FPM does not download platform-tools in this build. Install Google's platform-tools yourself and set the path to adb.exe.";
/// Honest wireless-ADB note for this build.
pub const WIRELESS_NOT_OFFERED_NOTE: &str = "Wireless ADB is not offered in this build because network use is outside the approved allow-list. Use a USB cable.";

/// C# enum name for an ADB status kind.
#[must_use]
pub fn status_name(kind: AdbStatusKind) -> &'static str {
    match kind {
        AdbStatusKind::Ready => "Ready",
        AdbStatusKind::Missing => "Missing",
        AdbStatusKind::Unverified => "Unverified",
        AdbStatusKind::Declined => "Declined",
        AdbStatusKind::DownloadFailed => "DownloadFailed",
        AdbStatusKind::ChecksumMismatch => "ChecksumMismatch",
        AdbStatusKind::NoDevice => "NoDevice",
        AdbStatusKind::Unauthorized => "Unauthorized",
        AdbStatusKind::Offline => "Offline",
        AdbStatusKind::NoPermissions => "NoPermissions",
        AdbStatusKind::ProcessFailed => "ProcessFailed",
    }
}

/// Platform-tools version line.
#[must_use]
pub fn version_text() -> String {
    format!(
        "Google platform-tools {} · SHA-256 {}…",
        crate::model::AdbPackage::VERSION,
        &crate::model::AdbPackage::SHA256[..12]
    )
}

/// `ADB status: {Kind} — {Message}`.
#[must_use]
pub fn adb_status_text(kind: AdbStatusKind, message: &str) -> String {
    format!("ADB status: {} — {message}", status_name(kind))
}

/// `ADB status: {Kind}` (locate failure line).
#[must_use]
pub fn adb_kind_status_text(kind: AdbStatusKind) -> String {
    format!("ADB status: {}", status_name(kind))
}

/// `ADB status: failed — {message}`.
#[must_use]
pub fn adb_failed_text(message: &str) -> String {
    format!("ADB status: failed — {message}")
}

/// `ADB: {path}` or `ADB: not located`.
#[must_use]
pub fn adb_path_text(path: Option<&str>) -> String {
    path.map_or_else(|| ADB_NOT_LOCATED.to_owned(), |path| format!("ADB: {path}"))
}

/// `{n} device(s) · {usable} authorized` or `No device listed`.
#[must_use]
pub fn device_count_text(devices: &[AdbDevice]) -> String {
    if devices.is_empty() {
        return NO_DEVICE_LISTED.to_owned();
    }
    let authorized = devices.iter().filter(|device| device.is_usable()).count();
    format!("{} device(s) · {authorized} authorized", devices.len())
}

/// Info text for an unauthorized/offline selected device.
#[must_use]
pub fn unusable_device_info_text(device: &AdbDevice) -> String {
    format!(
        "{} · {}. Authorize the phone to read device info.",
        device.display_name(),
        device.state_text()
    )
}

/// Three-line device identity text.
#[must_use]
pub fn device_info_text(info: &AdbDeviceInfo) -> String {
    format!(
        "{} · {}\nAndroid {} (SDK {}) · {}\nSerial {} · patch {} · build {}",
        info.display_name,
        info.brand,
        info.android_version,
        info.sdk_level,
        info.transport,
        info.serial,
        info.security_patch,
        info.incremental
    )
}

/// One user row line.
#[must_use]
pub fn user_row_text(user: &AdbUser) -> String {
    format!(
        "{} · id {} · {} · flags {}{}",
        if user.is_work_profile {
            "Work profile"
        } else {
            "User"
        },
        user.id,
        user.name,
        user.flags,
        if user.is_running { " · running" } else { "" }
    )
}

/// Profile count line.
#[must_use]
pub fn profile_text(users: &[AdbUser]) -> String {
    if users.is_empty() {
        return PROFILES_NONE_REPORTED.to_owned();
    }
    let work = users.iter().filter(|user| user.is_work_profile).count();
    format!("{} profile(s) · {work} work profile(s)", users.len())
}

/// Battery line.
#[must_use]
pub fn battery_text(percent: Option<i32>) -> String {
    percent.map_or_else(
        || "Battery: unavailable".to_owned(),
        |value| format!("Battery: {value}%"),
    )
}

/// Device health pre-check line.
#[must_use]
pub fn health_text(device: &AdbDevice, percent: Option<i32>) -> String {
    let connection = if device.connection == AdbConnectionKind::Wireless {
        "Wireless connection stable"
    } else {
        "USB connection stable"
    };
    let warning = if percent.is_some_and(|value| value < 30) {
        " · Warning: below 30%; charging is recommended."
    } else {
        " · Apply is allowed."
    };
    format!(
        "{} · USB debugging authorized · screen-unlock status unavailable · {connection}{warning}",
        battery_text(percent)
    )
}

/// Formats an integer with C#-style thousands commas.
#[must_use]
pub fn format_count(value: usize) -> String {
    let digits = value.to_string();
    let mut output = String::new();
    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            output.push(',');
        }
        output.push(character);
    }
    output
}

/// Ready package list status and info lines.
#[must_use]
pub fn catalog_texts(catalog: &FpmPackageCatalog) -> (String, String) {
    let status = format!(
        "FPM package list: {} package entries ready.",
        format_count(catalog.packages.len())
    );
    let hash = &catalog.sha256[..catalog.sha256.len().min(12)];
    let info = format!(
        "{} built-in, {} imported, {} from device · SHA-256 {hash}…",
        format_count(catalog.count_source(crate::catalog::FpmPackageListSource::BuiltIn)),
        format_count(catalog.count_source(crate::catalog::FpmPackageListSource::Imported)),
        format_count(catalog.count_source(crate::catalog::FpmPackageListSource::Device)),
    );
    (status, info)
}

/// True when a package matches the C# list/removal/state/search/selected filters.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn matches_filters(
    package: &AndroidPackage,
    search: &str,
    list: &str,
    removal: &str,
    state: &str,
    selected_only: bool,
    selected: bool,
) -> bool {
    let equals = |left: &str, right: &str| left.eq_ignore_ascii_case(right);
    let list_ok = list == "All" || equals(package.list_text(), list);
    let removal_ok = removal == "All" || equals(package.tier_text(), removal);
    let state_ok = state == "All" || equals(package.state_text(), state);
    let search_ok = if search.trim().is_empty() {
        true
    } else {
        let needle = search.to_lowercase();
        package.id.to_lowercase().contains(&needle)
            || package.description().to_lowercase().contains(&needle)
    };
    list_ok && removal_ok && state_ok && search_ok && (!selected_only || selected)
}

/// Automation name for one package row.
#[must_use]
pub fn package_automation_name(package: &AndroidPackage) -> String {
    format!(
        "Package {}, {}, {}, {}",
        package.id,
        package.list_text(),
        package.tier_text(),
        package.state_text()
    )
}

/// Scan summary status line.
#[must_use]
pub fn scan_summary_text(scan: &PackageScan) -> String {
    format!(
        "{} package(s) · {} enabled · {} disabled · {} uninstalled.",
        scan.packages.len(),
        scan.enabled_count(),
        scan.disabled_count(),
        scan.uninstalled_count()
    )
}

/// Review text and its `IsReviewOpen` flag.
#[must_use]
pub fn review_text(selected: &[AndroidPackage]) -> String {
    if selected.is_empty() {
        return REVIEW_NOTHING_SELECTED.to_owned();
    }
    let warnings = dependency_warnings(selected);
    let protected = selected
        .iter()
        .filter(|package| package.is_denylisted())
        .count();
    let mut text = format!(
        "{} package(s) selected · {protected} protected/Unsafe block(s).",
        selected.len()
    );
    for warning in warnings {
        text.push('\n');
        text.push_str(&warning.message);
    }
    text
}

pub use crate::view_actions::*;
