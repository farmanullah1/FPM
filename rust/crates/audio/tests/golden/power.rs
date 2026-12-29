// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R4-02 quiet-hours, battery-reader and audio-facts golden vectors.

use std::sync::Arc;

use fpm_audio::{
    AudioBatteryReading, AudioFactSource, AudioGuardFactSource, AudioQuietHours, BatteryReader,
    BluetoothBatteryDevice, DeviceWatcher, LocalMoment, PowerSnapshot, PowerWatcher,
    SessionController,
};
use fpm_rules::AudioFacts;
use serde_json::{Value, json};

use crate::common::fakes::FakeDeviceWatcher;
use crate::common::fakes::FakeSessionController;
use crate::common::fakes_power::{
    FakeAudioClock, FakeBatteryReader, FakeBatterySource, FakePowerWatcher,
};
use crate::common::support::{assert_json_eq, bool_of, golden_expected, i32_of, text};

fn optional_i32(value: &Value, key: &str) -> Option<i32> {
    value
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
}

fn optional_bool(value: &Value, key: &str) -> Option<bool> {
    value.get(key).and_then(Value::as_bool)
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

#[test]
fn quiet_hours_golden_is_replayed() {
    let expected = golden_expected("quiet-hours");
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let days: Vec<i32> = case["days"]
            .as_array()
            .expect("days")
            .iter()
            .map(|day| i32::try_from(day.as_i64().unwrap_or(0)).unwrap_or(0))
            .collect();
        let quiet = AudioQuietHours::new(
            bool_of(case, "enabled"),
            u16::try_from(i32_of(case, "start")).unwrap_or(0),
            u16::try_from(i32_of(case, "end")).unwrap_or(0),
            &days,
        );
        for moment in case["moments"].as_array().expect("moments") {
            let local = LocalMoment {
                weekday: u8::try_from(i32_of(moment, "weekday")).unwrap_or(0),
                minutes_of_day: u16::try_from(i32_of(moment, "minutes")).unwrap_or(0),
            };
            assert_eq!(
                quiet.is_active(local),
                bool_of(moment, "active"),
                "{name} weekday {} minutes {}",
                local.weekday,
                local.minutes_of_day
            );
        }
    }
}

#[test]
fn battery_reader_golden_is_replayed() {
    let expected = golden_expected("battery-reader");
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let source = FakeBatterySource::new();
        source.set_fail(bool_of(case, "throw"));
        for device in case["devices"].as_array().expect("devices") {
            source.add(BluetoothBatteryDevice {
                device_id: text(device, "deviceId").to_owned(),
                name: optional_string(device, "name"),
                percent: optional_i32(device, "percent"),
                status: optional_i32(device, "status"),
            });
        }
        let reading = BatteryReader::new(Arc::new(source)).read();
        let actual = json!({
            "available": reading.available,
            "overallPercent": reading.overall_percent,
            "leftPercent": reading.left_percent,
            "rightPercent": reading.right_percent,
            "casePercent": reading.case_percent,
            "charging": reading.charging,
            "deviceName": reading.device_name,
            "unavailableReason": reading.unavailable_reason,
        });
        assert_json_eq(&actual, &case["reading"], name);
    }
}

fn battery_from_reading(source: &Value) -> Option<AudioBatteryReading> {
    if source.is_null() {
        return None;
    }
    let reading = AudioBatteryReading {
        available: bool_of(source, "available"),
        overall_percent: optional_i32(source, "overallPercent"),
        left_percent: optional_i32(source, "leftPercent"),
        right_percent: optional_i32(source, "rightPercent"),
        case_percent: optional_i32(source, "casePercent"),
        charging: optional_bool(source, "charging"),
        device_name: String::new(),
        unavailable_reason: None,
    };
    Some(reading)
}

fn facts_from_reading(reading: &AudioBatteryReading) -> Value {
    json!({
        "available": reading.available,
        "overallPercent": reading.overall_percent,
        "leftPercent": reading.left_percent,
        "rightPercent": reading.right_percent,
        "casePercent": reading.case_percent,
        "charging": reading.charging,
    })
}

#[test]
fn audio_facts_golden_is_replayed() {
    let expected = golden_expected("audio-facts");
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let setup = &case["snapshot"];
        let watcher = Arc::new(FakeDeviceWatcher::new());
        let endpoint_count = i32_of(setup, "endpointCount");
        for index in 0..endpoint_count {
            watcher.add_endpoint(fpm_audio::AudioEndpoint {
                id: format!("sp{}", index + 1),
                friendly_name: format!("Speaker {}", index + 1),
                is_playback: true,
                is_bluetooth: false,
                is_default_playback: index == 0,
                is_default_capture: false,
            });
        }
        watcher.set_default_playback(Some("sp1"));
        watcher.set_default_playback_is_bluetooth(bool_of(setup, "defaultPlaybackIsBluetooth"));
        watcher.set_connected(bool_of(setup, "connected"));
        watcher.start();
        let sessions = Arc::new(FakeSessionController::new());
        for index in 0..i32_of(setup, "captures") {
            sessions.add_session(fpm_audio::AudioSession {
                id: format!("s{}", index + 1),
                process_id: 42,
                process_name: "meeting.exe".to_owned(),
                endpoint_id: "sp1".to_owned(),
                is_muted: false,
                volume_percent: 80.0,
                has_active_capture: true,
            });
        }
        sessions.start();
        let battery_reading = battery_from_reading(&setup["battery"]);
        let battery = Arc::new(FakeBatteryReader::new(
            battery_reading
                .clone()
                .unwrap_or_else(|| AudioBatteryReading::unavailable("unavailable")),
        ));
        let power_json = &setup["power"];
        let power = Arc::new(FakePowerWatcher::new(PowerSnapshot {
            battery_percent: optional_i32(power_json, "batteryPercent"),
            charging: optional_bool(power_json, "charging"),
            battery_saver_active: bool_of(power_json, "batterySaverActive"),
            lid_closed: bool_of(power_json, "lidClosed"),
            session_locked: bool_of(power_json, "sessionLocked"),
        }));
        let quiet_json = &setup["quiet"];
        let days: Vec<i32> = quiet_json["days"]
            .as_array()
            .expect("quiet days")
            .iter()
            .map(|day| i32::try_from(day.as_i64().unwrap_or(0)).unwrap_or(0))
            .collect();
        let quiet = AudioQuietHours::new(
            bool_of(quiet_json, "enabled"),
            u16::try_from(i32_of(quiet_json, "start")).unwrap_or(0),
            u16::try_from(i32_of(quiet_json, "end")).unwrap_or(0),
            &days,
        );
        let clock = Arc::new(FakeAudioClock::new(
            0.0,
            u8::try_from(i32_of(setup, "weekday")).unwrap_or(0),
            u16::try_from(i32_of(setup, "minutes")).unwrap_or(0),
        ));
        let source = AudioGuardFactSource::new(
            watcher as Arc<dyn fpm_audio::DeviceWatcher>,
            sessions as Arc<dyn fpm_audio::SessionController>,
            battery as Arc<dyn fpm_audio::EarphoneBatteryReader>,
            power as Arc<dyn PowerWatcher>,
            quiet,
            clock as Arc<dyn fpm_audio::AudioClock>,
        );
        let facts: Option<AudioFacts> = source.get_facts();
        let actual = match facts {
            Some(facts) => json!({
                "endpointCount": facts.endpoint_count,
                "defaultPlaybackIsBluetooth": facts.default_playback_is_bluetooth,
                "earphonesConnected": facts.earphones_connected,
                "earphoneBatteryPercent": facts.earphone_battery_percent,
                "earphoneCharging": facts.earphone_charging,
                "batterySaverActive": facts.battery_saver_active,
                "lidClosed": facts.lid_closed,
                "sessionLocked": facts.session_locked,
                "captureSessionCount": facts.capture_session_count,
                "quietHoursActive": facts.quiet_hours_active,
            }),
            None => Value::Null,
        };
        assert_json_eq(&actual, &case["facts"], name);

        // Keep the battery fixture compare tied to the reading the oracle supplied.
        if let Some(reading) = &battery_reading {
            assert_json_eq(
                &facts_from_reading(reading),
                &setup["battery"],
                &format!("{name} battery fixture"),
            );
        }
    }
}
