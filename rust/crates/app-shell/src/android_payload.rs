// SPDX-License-Identifier: GPL-3.0-or-later
//! JSON payload builders for the Android tab (card V10-R4-08).
#![allow(clippy::map_unwrap_or)]

use fpm_adb::backup::AndroidPackageSnapshot;
use fpm_adb::model::AdbUser;
use fpm_adb::package::{AndroidPackage, PackageState};
use fpm_adb::view;
use serde_json::{Value, json};

use crate::android_state::AndroidSession;

/// Payload returned when Android extras is turned off.
#[must_use]
pub(crate) fn disabled_payload() -> String {
    json!({
        "androidAvailable": false,
        "featureOff": true,
        "disabledMessage": "Android extras is turned off in Settings → Features.",
        "statusMessage": "Android extras is turned off in Settings → Features.",
    })
    .to_string()
}

/// Builds the full Android tab payload.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_payload(
    session: &AndroidSession,
    snapshots: &[AndroidPackageSnapshot],
    selected_snapshot: Option<&str>,
) -> String {
    let selected_device = session.selected_device();
    let selected_user = session.selected_user();
    let devices: Vec<Value> = session
        .devices
        .iter()
        .map(|device| {
            json!({
                "serial": device.serial,
                "displayName": device.display_name(),
                "stateText": device.state_text(),
                "usable": device.is_usable(),
                "connection": format!("{:?}", device.connection),
                "selected": session.selected_serial.as_deref() == Some(device.serial.as_str()),
            })
        })
        .collect();
    let user_rows: Vec<String> = session.users.iter().map(view::user_row_text).collect();
    let users: Vec<Value> = session
        .users
        .iter()
        .map(|user| json!({"id": user.id, "displayName": user_display(user)}))
        .collect();
    let packages: Vec<Value> = session.scan.as_ref().map_or_default(|scan| {
        scan.packages
            .iter()
            .map(|package| package_row(package, session.selected_packages.contains(&package.id)))
            .collect()
    });
    let visible: Vec<Value> = session.scan.as_ref().map_or_default(|scan| {
        scan.packages
            .iter()
            .filter(|package| {
                view::matches_filters(
                    package,
                    &session.search_text,
                    &session.list_filter,
                    &session.removal_filter,
                    &session.state_filter,
                    session.selected_only,
                    session.selected_packages.contains(&package.id),
                )
            })
            .map(|package| package_row(package, session.selected_packages.contains(&package.id)))
            .collect()
    });
    let snapshot_rows: Vec<Value> = snapshots
        .iter()
        .map(|snapshot| {
            json!({
                "id": snapshot.id,
                "createdAt": snapshot.created_at,
                "deviceModel": snapshot.device_model,
                "userName": snapshot.user_name,
                "packageCount": snapshot.packages.len(),
                "selected": selected_snapshot == Some(snapshot.id.as_str()),
            })
        })
        .collect();
    let android_dir = crate::shell::data_dir().join("android");
    let default_list_path = android_dir
        .join("fpm_package_list.json")
        .to_string_lossy()
        .into_owned();
    let default_selection_path = android_dir
        .join("fpm_android_selection.json")
        .to_string_lossy()
        .into_owned();
    let has_selection = !session.selected_packages.is_empty();
    let can_refresh = session.safety_acknowledged
        && selected_device.is_some_and(fpm_adb::AdbDevice::is_usable)
        && selected_user.is_some();
    json!({
        "androidAvailable": true,
        "featureOff": false,
        "versionText": view::version_text(),
        "licenseText": fpm_adb::model::AdbPackage::LICENSE_NOTICE,
        "licenseUrl": fpm_adb::model::AdbPackage::LICENSE_URL,
        "downloadNote": view::NO_DOWNLOAD_NOTE,
        "wirelessNote": view::WIRELESS_NOT_OFFERED_NOTE,
        "adbStatusText": session.adb_status_text,
        "adbPathText": session.adb_path_text,
        "onboardingText": session.onboarding,
        "adbPathOverride": session.adb_path_override,
        "deviceCountText": view::device_count_text(&session.devices),
        "deviceInfoText": session.device_info_text,
        "profileText": session.profile_text,
        "deviceHealthText": session.health_text,
        "userRows": user_rows,
        "chineseOemNote": view::CHINESE_OEM_NOTE,
        "packageListStatus": session.package_list_status,
        "packageListInfo": session.package_list_info,
        "packageListDiff": session.package_list_diff,
        "devices": devices,
        "selectedDevice": session.selected_serial,
        "selectedDeviceUsable": selected_device.is_some_and(fpm_adb::AdbDevice::is_usable),
        "selectedUser": session.selected_user_id,
        "users": users,
        "packages": packages,
        "visiblePackages": visible,
        "packageStatusText": session.status_text,
        "searchText": session.search_text,
        "selectedList": session.list_filter,
        "selectedRemoval": session.removal_filter,
        "selectedState": session.state_filter,
        "selectedOnly": session.selected_only,
        "safetyAcknowledged": session.safety_acknowledged,
        "disableInsteadOfUninstall": session.disable_instead_of_uninstall,
        "expertMode": session.expert_mode,
        "expertConfirmation": session.expert_confirmation,
        "reviewText": session.review_text,
        "reviewOpen": session.review_open,
        "resultText": session.result_text,
        "hasSelection": has_selection,
        "selectedCount": session.selected_packages.len(),
        "canRefresh": can_refresh,
        "canReview": has_selection,
        "canApply": has_selection && session.review_open,
        "canUndo": !session.last_applied.is_empty(),
        "canCreateSnapshot": selected_device.is_some_and(fpm_adb::AdbDevice::is_usable)
            && selected_user.is_some()
            && session.scan.is_some(),
        "canRestoreSnapshot": selected_snapshot.is_some(),
        "snapshots": snapshot_rows,
        "selectedSnapshot": selected_snapshot,
        "logPath": session.log_path_text,
        "defaultListPath": default_list_path,
        "defaultSelectionPath": default_selection_path,
    })
    .to_string()
}

fn user_display(user: &AdbUser) -> String {
    let role = if user.is_work_profile {
        "Work profile"
    } else {
        "User"
    };
    format!("{role} · id {} · {}", user.id, user.name)
}

fn package_row(package: &AndroidPackage, selected: bool) -> Value {
    json!({
        "id": package.id,
        "listText": package.list_text(),
        "tierText": package.tier_text(),
        "stateText": package.state_text(),
        "description": package.description(),
        "automationName": view::package_automation_name(package),
        "selected": selected,
        "denylisted": package.is_denylisted(),
        "state": match package.state {
            PackageState::Enabled => "Enabled",
            PackageState::Disabled => "Disabled",
            PackageState::Uninstalled => "Uninstalled",
        },
    })
}
