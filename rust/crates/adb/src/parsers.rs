// SPDX-License-Identifier: GPL-3.0-or-later
//! Parsers for recorded/actual ADB text (C# `Core/Android/AdbParsers.cs`).

use std::collections::{BTreeMap, HashSet};

use crate::model::{AdbConnectionKind, AdbDevice, AdbDeviceInfo, AdbDeviceState, AdbUser};

/// Parses `adb devices -l` output.
#[must_use]
pub fn parse_devices(output: &str) -> Vec<AdbDevice> {
    let mut devices = Vec::new();
    for raw_line in output.split('\n') {
        let line = raw_line.trim();
        if line.is_empty()
            || line.to_ascii_lowercase().starts_with("list of devices")
            || line.starts_with('*')
            || line.to_ascii_lowercase().starts_with("adb server")
        {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let serial = parts[0].to_owned();
        let (state, attribute_start) = if parts[1].eq_ignore_ascii_case("no")
            && parts.len() > 2
            && parts[2].eq_ignore_ascii_case("permissions")
        {
            (AdbDeviceState::NoPermissions, 3)
        } else {
            (parse_state(parts[1]), 2)
        };
        let mut model = None;
        let mut product = None;
        let mut device = None;
        let mut transport = None;
        for part in &parts[attribute_start.min(parts.len())..] {
            let Some((key, value)) = part.split_once(':') else {
                continue;
            };
            if key.is_empty() || value.is_empty() {
                continue;
            }
            match key {
                "model" => model = Some(value.to_owned()),
                "product" => product = Some(value.to_owned()),
                "device" => device = Some(value.to_owned()),
                "transport_id" => transport = Some(value.to_owned()),
                _ => {}
            }
        }
        let raw_state = if state == AdbDeviceState::NoPermissions {
            "no permissions".to_owned()
        } else {
            parts[1].to_owned()
        };
        devices.push(AdbDevice {
            connection: connection_for(&serial),
            serial,
            state,
            raw_state,
            model,
            product,
            device,
            transport_id: transport,
        });
    }
    devices
}

/// Parses one device state token.
#[must_use]
pub fn parse_state(value: &str) -> AdbDeviceState {
    match value.to_ascii_lowercase().as_str() {
        "device" => AdbDeviceState::Device,
        "unauthorized" => AdbDeviceState::Unauthorized,
        "offline" => AdbDeviceState::Offline,
        "no" => AdbDeviceState::NoPermissions,
        _ => AdbDeviceState::Unknown,
    }
}

fn connection_for(serial: &str) -> AdbConnectionKind {
    if serial.to_ascii_lowercase().starts_with("emulator-") {
        AdbConnectionKind::Emulator
    } else if serial.contains(':') {
        AdbConnectionKind::Wireless
    } else {
        AdbConnectionKind::Usb
    }
}

/// Parses `getprop` `[key]: [value]` lines.
#[must_use]
pub fn parse_get_prop(output: &str) -> BTreeMap<String, String> {
    let mut properties = BTreeMap::new();
    for raw_line in output.split('\n') {
        let line = raw_line.trim();
        if !line.starts_with('[') {
            continue;
        }
        let Some(close_key) = line.find("]: [") else {
            continue;
        };
        if close_key <= 1 || !line.ends_with(']') {
            continue;
        }
        let key = &line[1..close_key];
        let value = &line[close_key + 4..line.len() - 1];
        properties.insert(key.to_owned(), value.to_owned());
    }
    properties
}

fn property_value(properties: &BTreeMap<String, String>, keys: &[&str]) -> String {
    for key in keys {
        if let Some(value) = properties.get(*key)
            && !value.trim().is_empty()
        {
            return value.clone();
        }
    }
    "Unavailable".to_owned()
}

/// Builds device info from a device row and parsed properties.
#[must_use]
pub fn build_info(device: &AdbDevice, properties: &BTreeMap<String, String>) -> AdbDeviceInfo {
    let model = property_value(
        properties,
        &[
            "ro.product.marketname",
            "ro.product.model",
            "ro.product.device",
        ],
    );
    let display = property_value(
        properties,
        &["ro.product.marketname", "ro.product.model", model.as_str()],
    );
    let transport = match device.connection {
        AdbConnectionKind::Emulator => "Emulator",
        AdbConnectionKind::Wireless => "Wireless debugging",
        AdbConnectionKind::Usb => "USB",
        AdbConnectionKind::Unknown => "Unknown",
    };
    AdbDeviceInfo {
        serial: device.serial.clone(),
        brand: property_value(properties, &["ro.product.brand"]),
        manufacturer: property_value(properties, &["ro.product.manufacturer"]),
        model,
        device: property_value(properties, &["ro.product.device"]),
        android_version: property_value(properties, &["ro.build.version.release"]),
        sdk_level: property_value(properties, &["ro.build.version.sdk"]),
        build_fingerprint: property_value(properties, &["ro.build.fingerprint"]),
        security_patch: property_value(properties, &["ro.build.version.security_patch"]),
        incremental: property_value(properties, &["ro.build.version.incremental"]),
        display_name: display,
        transport: transport.to_owned(),
    }
}

/// Parses `pm list users` `UserInfo{id:name:flags} ...` lines.
#[must_use]
pub fn parse_users(output: &str) -> Vec<AdbUser> {
    let mut users = Vec::new();
    for raw_line in output.split('\n') {
        let line = raw_line.trim();
        let Some(start) = line.find("UserInfo{") else {
            continue;
        };
        let after = &line[start + "UserInfo{".len()..];
        let Some(end) = after.find('}') else {
            continue;
        };
        let body = &after[..end];
        let rest = &after[end + 1..];
        let Some((id_text, remainder)) = body.split_once(':') else {
            continue;
        };
        if id_text.is_empty() || !id_text.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        let Ok(id) = id_text.parse::<i32>() else {
            continue;
        };
        let Some((name, flags)) = remainder.split_once(':') else {
            continue;
        };
        if flags.contains(':') {
            continue;
        }
        let name = name.trim();
        let flags = flags.trim();
        let bits = u32::from_str_radix(flags, 16).unwrap_or(0);
        let work = (bits & 0x20) != 0 || name.to_ascii_lowercase().contains("work");
        users.push(AdbUser {
            id,
            name: name.to_owned(),
            flags: flags.to_owned(),
            is_running: rest.to_ascii_lowercase().contains("running"),
            is_work_profile: work,
        });
    }
    users
}

/// Parses only `package:<id>` lines; distinct in first-seen order.
#[must_use]
pub fn parse_package_list(output: &str) -> Vec<String> {
    let mut packages = Vec::new();
    let mut seen = HashSet::new();
    for raw_line in output.split('\n') {
        let line = raw_line.trim();
        let Some(rest) = line.strip_prefix("package:") else {
            continue;
        };
        let package_id = rest.trim();
        if !package_id.is_empty() && seen.insert(package_id.to_owned()) {
            packages.push(package_id.to_owned());
        }
    }
    packages
}

/// Parses the first `level:` line; returns `None` outside 0..=100.
#[must_use]
pub fn parse_battery_percent(output: &str) -> Option<i32> {
    for raw_line in output.split('\n') {
        let line = raw_line.trim();
        if line.len() < "level:".len() || !line[..6].eq_ignore_ascii_case("level:") {
            continue;
        }
        let value = line[6..].trim();
        let Ok(percent) = value.parse::<i32>() else {
            return None;
        };
        return (0..=100).contains(&percent).then_some(percent);
    }
    None
}
