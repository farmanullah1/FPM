// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R4-07 ADB core and command golden vectors.

use std::path::Path;

use fpm_adb::command::{
    AdbCommand, PackageListFilter, build, is_private_ip_address, is_valid_package_id,
    is_valid_serial,
};
use fpm_adb::model::{
    AdbConnectionKind, AdbDevice, AdbDeviceState, AdbOnboarding, AdbPackage, AdbStatusKind,
};
use fpm_adb::parsers::{
    build_info, parse_battery_percent, parse_devices, parse_get_prop, parse_package_list,
    parse_users,
};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

fn expected(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../contracts/golden");
    let files = load_golden_dir(root).expect("golden load");
    files
        .into_iter()
        .find(|file| file.component == "fpm-adb" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"))
        .vectors[0]
        .expected
        .clone()
}

#[test]
#[allow(clippy::too_many_lines)]
fn adb_core_matches_oracle() {
    let want = expected("adb-core");
    assert_eq!(
        json!({
            "version": AdbPackage::VERSION,
            "archiveName": AdbPackage::ARCHIVE_NAME,
            "downloadUrl": AdbPackage::DOWNLOAD_URL,
            "sha256": AdbPackage::SHA256,
            "archiveBytes": AdbPackage::ARCHIVE_BYTES,
            "licenseUrl": AdbPackage::LICENSE_URL,
            "licenseNotice": AdbPackage::LICENSE_NOTICE,
        }),
        want["package"]
    );
    let kinds = [
        ("Ready", AdbStatusKind::Ready),
        ("Missing", AdbStatusKind::Missing),
        ("Unverified", AdbStatusKind::Unverified),
        ("Declined", AdbStatusKind::Declined),
        ("DownloadFailed", AdbStatusKind::DownloadFailed),
        ("ChecksumMismatch", AdbStatusKind::ChecksumMismatch),
        ("NoDevice", AdbStatusKind::NoDevice),
        ("Unauthorized", AdbStatusKind::Unauthorized),
        ("Offline", AdbStatusKind::Offline),
        ("NoPermissions", AdbStatusKind::NoPermissions),
        ("ProcessFailed", AdbStatusKind::ProcessFailed),
    ];
    for (name, kind) in kinds {
        assert_eq!(
            AdbOnboarding::text(kind),
            want["onboarding"][name].as_str().unwrap(),
            "{name}"
        );
    }
    for item in want["validity"]["serials"].as_array().unwrap() {
        let value = item["value"].as_str().unwrap();
        assert_eq!(
            is_valid_serial(value),
            item["valid"].as_bool().unwrap(),
            "serial {value}"
        );
    }
    for item in want["validity"]["packages"].as_array().unwrap() {
        let value = item["value"].as_str().unwrap();
        assert_eq!(
            is_valid_package_id(value),
            item["valid"].as_bool().unwrap(),
            "package {value}"
        );
    }
    for item in want["validity"]["hosts"].as_array().unwrap() {
        let value = item["host"].as_str().unwrap();
        assert_eq!(
            is_private_ip_address(value),
            item["isPrivate"].as_bool().unwrap(),
            "host {value}"
        );
    }
    let devices_text = "List of devices attached\nR58M123456 device product:beyond1q model:SM_G973F device:beyond1q transport_id:3\nemulator-5554 device product:sdk_gphone_x86 model:sdk_gphone_x86 device:generic_x86 transport_id:1\n4C:12:34 unauthorized usb:1-2 transport_id:4\n???????????? no permissions (user in plugdev group); see [http://developer.android.com/tools/device.html]\n192.168.1.7:5555 offline transport_id:5\n";
    let devices: Vec<Value> = parse_devices(devices_text)
        .into_iter()
        .map(|device| {
            json!({
                "serial": device.serial,
                "state": format!("{:?}", device.state),
                "rawState": device.raw_state,
                "model": device.model,
                "product": device.product,
                "device": device.device,
                "transportId": device.transport_id,
                "connection": format!("{:?}", device.connection),
                "isUsable": device.is_usable(),
                "displayName": device.display_name(),
                "stateText": device.state_text(),
            })
        })
        .collect();
    assert_eq!(json!(devices), want["devices"]);
    let props = "[ro.product.brand]: [Google]\n[ro.product.manufacturer]: [Google]\n[ro.product.model]: [Pixel 7]\n[ro.product.device]: [panther]\n[ro.build.version.release]: [15]\n[ro.build.version.sdk]: [35]\n[ro.build.fingerprint]: [google/panther/panther:15/AP4A/12345678:user/release-keys]\n[ro.build.version.security_patch]: [2026-11-05]\n[ro.build.version.incremental]: [12345678]\n";
    let device = AdbDevice {
        serial: "R58M123456".to_owned(),
        state: AdbDeviceState::Device,
        raw_state: "device".to_owned(),
        model: Some("Pixel 7".to_owned()),
        product: Some("panther".to_owned()),
        device: Some("panther".to_owned()),
        transport_id: Some("3".to_owned()),
        connection: AdbConnectionKind::Usb,
    };
    let info = build_info(&device, &parse_get_prop(props));
    assert_eq!(
        json!({
            "serial": info.serial, "brand": info.brand, "manufacturer": info.manufacturer,
            "model": info.model, "device": info.device, "androidVersion": info.android_version,
            "sdkLevel": info.sdk_level, "buildFingerprint": info.build_fingerprint,
            "securityPatch": info.security_patch, "incremental": info.incremental,
            "displayName": info.display_name, "transport": info.transport,
        }),
        want["info"]
    );
    let users_text = "Users:\n\tUserInfo{0:Owner:c13} running\n\tUserInfo{10:Work profile:1030} running\n\tUserInfo{11:Guest:404} stopped\n";
    let users: Vec<Value> = parse_users(users_text)
        .into_iter()
        .map(|user| {
            json!({
                "id": user.id, "name": user.name, "flags": user.flags,
                "isRunning": user.is_running, "isWorkProfile": user.is_work_profile,
            })
        })
        .collect();
    assert_eq!(json!(users), want["users"]);
    assert_eq!(
        json!(parse_package_list(
            "package:com.example.b\npackage:com.example.a\npackage:com.example.b\nnoise\n"
        )),
        want["packageList"]
    );
    assert_eq!(
        json!({
            "valid": parse_battery_percent("  level: 87\n  scale: 100\n"),
            "outOfRange": parse_battery_percent("level: 120\n"),
            "missing": parse_battery_percent("scale: 100\n"),
        }),
        want["battery"]
    );
}

#[test]
fn adb_commands_match_oracle() {
    let want = expected("adb-commands");
    let commands = [
        ("start-server", AdbCommand::start_server()),
        ("kill-server", AdbCommand::kill_server()),
        ("devices", AdbCommand::devices()),
        ("getprop", AdbCommand::get_properties("R58M123456")),
        ("list-users", AdbCommand::list_users("R58M123456")),
        (
            "list-all",
            AdbCommand::list_packages("R58M123456", 0, PackageListFilter::All),
        ),
        (
            "list-system",
            AdbCommand::list_packages("R58M123456", 10, PackageListFilter::System),
        ),
        (
            "list-enabled",
            AdbCommand::list_packages("R58M123456", 0, PackageListFilter::Enabled),
        ),
        (
            "list-disabled",
            AdbCommand::list_packages("R58M123456", 0, PackageListFilter::Disabled),
        ),
        (
            "uninstall",
            AdbCommand::uninstall_package("R58M123456", "com.example.app", 10),
        ),
        (
            "disable",
            AdbCommand::disable_package("R58M123456", "com.example.app", 10),
        ),
        (
            "enable",
            AdbCommand::enable_package("R58M123456", "com.example.app", 10),
        ),
        (
            "restore",
            AdbCommand::restore_package("R58M123456", "com.example.app", 10),
        ),
        (
            "pair",
            AdbCommand::pair_wireless("192.168.1.7", 37111, "123456"),
        ),
        ("connect", AdbCommand::connect_wireless("192.168.1.7", 5555)),
        (
            "disconnect",
            AdbCommand::disconnect_wireless("192.168.1.7:5555"),
        ),
        ("battery", AdbCommand::get_battery("R58M123456")),
    ];
    let command_rows: Vec<Value> = commands
        .iter()
        .map(|(name, command)| json!({"name": name, "args": build(command).expect("build")}))
        .collect();
    assert_eq!(json!(command_rows), want["commands"]);
    let error_of = |command: AdbCommand| build(&command).expect_err("error").message;
    assert_eq!(
        json!({
            "badSerial": error_of(AdbCommand::get_properties("bad serial")),
            "emptySerial": error_of(AdbCommand::list_users("")),
            "badUserId": error_of(AdbCommand::list_packages("R58M123456", -1, PackageListFilter::All)),
            "badPackage": error_of(AdbCommand::disable_package("R58M123456", "bad package", 0)),
            "publicHost": error_of(AdbCommand::connect_wireless("8.8.8.8", 5555)),
            "badPort": error_of(AdbCommand::connect_wireless("192.168.1.7", 0)),
            "badCode": error_of(AdbCommand::pair_wireless("192.168.1.7", 37111, "12345a")),
        }),
        want["commandErrors"]
    );
}
