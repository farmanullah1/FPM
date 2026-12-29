// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden rule fixture parsers split from `rules.rs` (card V10-R4-02).

use fpm_audio::PowerSnapshot;
use serde_json::Value;

use crate::common::support::bool_of;

fn optional_i32(value: &Value, key: &str) -> Option<i32> {
    value
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
}

fn optional_bool(value: &Value, key: &str) -> Option<bool> {
    value.get(key).and_then(Value::as_bool)
}

pub(crate) fn read_power(value: &Value) -> PowerSnapshot {
    PowerSnapshot {
        battery_percent: optional_i32(value, "batteryPercent"),
        charging: optional_bool(value, "charging"),
        battery_saver_active: bool_of(value, "batterySaverActive"),
        lid_closed: bool_of(value, "lidClosed"),
        session_locked: bool_of(value, "sessionLocked"),
    }
}

pub(crate) fn read_battery(value: &Value) -> fpm_audio::AudioBatteryReading {
    fpm_audio::AudioBatteryReading {
        available: bool_of(value, "available"),
        overall_percent: optional_i32(value, "overallPercent"),
        left_percent: optional_i32(value, "leftPercent"),
        right_percent: optional_i32(value, "rightPercent"),
        case_percent: optional_i32(value, "casePercent"),
        charging: optional_bool(value, "charging"),
        device_name: value
            .get("deviceName")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        unavailable_reason: value
            .get("unavailableReason")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}
