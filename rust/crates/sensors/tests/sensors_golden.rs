// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C#-exported Sensors golden vectors (`sensors-battery.json`,
//! `sensors-temperature.json`) against the pure `fpm-sensors` logic.

use std::collections::BTreeMap;
use std::path::Path;

use fpm_golden::load_golden_dir;
use fpm_sensors::{
    BatteryProbeResult, BatteryText, BatteryView, SensorStatus, TemperatureProbeReading,
    TemperatureProbeResult, TemperatureText, TemperatureUnit, TemperatureView, build_battery,
    build_temperatures,
};
use serde_json::Value;

fn golden_file(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-sensors" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    let vector = file.vectors.first().expect("vector");
    vector.expected.clone()
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().expect(key).to_owned()
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value[key].as_f64()
}

fn optional_number_eq(got: Option<f64>, expected: &Value, key: &str) -> bool {
    match (got, number(expected, key)) {
        (None, None) => true,
        (Some(a), Some(b)) => (a - b).abs() < 1e-9,
        _ => false,
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn sensors_battery_golden_is_replayed() {
    let expected = golden_file("sensors-battery");
    let sampled_at = text(&expected, "sampledAt");
    let constants = &expected["constants"];
    assert_eq!(BatteryText::NO_BATTERY, text(constants, "noBattery"));
    assert_eq!(BatteryText::UNAVAILABLE, text(constants, "unavailable"));
    assert_eq!(BatteryText::CALCULATING, text(constants, "calculating"));
    assert_eq!(BatteryText::ON_AC, text(constants, "onAc"));
    assert_eq!(BatteryText::FULLY_CHARGED, text(constants, "fullyCharged"));
    assert_eq!(BatteryText::CHARGING, text(constants, "charging"));
    assert_eq!(BatteryText::ON_BATTERY, text(constants, "onBattery"));
    assert_eq!(
        BatteryText::ESTIMATED_SUFFIX,
        text(constants, "estimatedSuffix")
    );
    assert_eq!(BatteryText::HEALTH_LABEL, text(constants, "healthLabel"));
    assert_eq!(
        BatteryText::POWER_STATUS_SOURCE,
        text(constants, "powerStatusSource")
    );
    assert_eq!(BatteryText::WMI_SOURCE, text(constants, "wmiSource"));
    assert_eq!(
        BatteryText::UNKNOWN_REASON,
        text(constants, "unknownReason")
    );

    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let input = &case["input"];
        let raw = BatteryProbeResult {
            has_battery: input["hasBattery"].as_bool().expect("hasBattery"),
            ac_online: input["acOnline"].as_bool(),
            charging: input["charging"].as_bool().expect("charging"),
            percent: input["percent"]
                .as_i64()
                .map(|value| i32::try_from(value).expect("percent")),
            life_remaining_seconds: number(input, "lifeRemainingSeconds"),
            rate_milliwatts: input["rateMilliwatts"]
                .as_u64()
                .map(|value| u32::try_from(value).expect("rate")),
            remaining_milliwatt_hours: input["remainingMilliwattHours"]
                .as_u64()
                .map(|value| u32::try_from(value).expect("remaining")),
            designed_milliwatt_hours: input["designedMilliwattHours"]
                .as_u64()
                .map(|value| u32::try_from(value).expect("designed")),
            full_charged_milliwatt_hours: input["fullChargedMilliwattHours"]
                .as_u64()
                .map(|value| u32::try_from(value).expect("full")),
        };
        let reading = build_battery(&raw, &sampled_at);
        let view = BatteryView::from_reading(&reading);
        let exp = &case["expected"];
        assert_eq!(
            reading.status.as_str(),
            text(exp, "status"),
            "{name} status"
        );
        assert_eq!(reading.reason, text(exp, "reason"), "{name} reason");
        assert_eq!(
            reading.has_battery,
            exp["hasBattery"].as_bool().expect("hasBattery"),
            "{name} hasBattery"
        );
        assert_eq!(
            reading.percent,
            exp["percent"]
                .as_i64()
                .map(|value| i32::try_from(value).expect("percent")),
            "{name} percent"
        );
        assert_eq!(
            reading.power_line.as_str(),
            text(exp, "powerLine"),
            "{name} powerLine"
        );
        assert_eq!(
            reading.charging,
            exp["charging"].as_bool().expect("charging"),
            "{name} charging"
        );
        assert!(
            optional_number_eq(reading.time_remaining_seconds, exp, "timeRemainingSeconds"),
            "{name} timeRemainingSeconds"
        );
        assert_eq!(
            reading.time_estimated,
            exp["timeEstimated"].as_bool().expect("timeEstimated"),
            "{name} timeEstimated"
        );
        assert!(
            optional_number_eq(reading.health_percent, exp, "healthPercent"),
            "{name} healthPercent"
        );
        assert_eq!(reading.source, text(exp, "source"), "{name} source");
        assert_eq!(
            view.percent_text,
            text(exp, "percentText"),
            "{name} percentText"
        );
        assert_eq!(
            view.detail_text,
            text(exp, "detailText"),
            "{name} detailText"
        );
        assert_eq!(view.time_text, text(exp, "timeText"), "{name} timeText");
        assert_eq!(
            view.health_text,
            text(exp, "healthText"),
            "{name} healthText"
        );
        assert_eq!(
            view.health_badge_text,
            text(exp, "healthBadgeText"),
            "{name} healthBadgeText"
        );
        assert_eq!(
            view.sampled_text,
            text(exp, "sampledText"),
            "{name} sampledText"
        );
        assert_eq!(view.tooltip, text(exp, "tooltip"), "{name} tooltip");
        assert_eq!(
            view.automation_name,
            text(exp, "automationName"),
            "{name} automationName"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn sensors_temperature_golden_is_replayed() {
    let expected = golden_file("sensors-temperature");
    let sampled_at = text(&expected, "sampledAt");
    let constants = &expected["constants"];
    assert_eq!(TemperatureText::UNAVAILABLE, text(constants, "unavailable"));
    assert_eq!(
        TemperatureText::SYSTEM_ZONE_NAME,
        text(constants, "systemZoneName")
    );
    assert_eq!(TemperatureText::GPU_NAME, text(constants, "gpuName"));
    assert_eq!(
        TemperatureText::SYSTEM_ZONE_SOURCE,
        text(constants, "systemZoneSource")
    );
    assert_eq!(TemperatureText::NVML_SOURCE, text(constants, "nvmlSource"));
    assert_eq!(
        TemperatureText::NO_ZONE_REASON,
        text(constants, "noZoneReason")
    );
    assert_eq!(
        TemperatureText::NEEDS_ADMIN_REASON,
        text(constants, "needsAdminReason")
    );
    assert_eq!(
        TemperatureText::NO_NVML_REASON,
        text(constants, "noNvmlReason")
    );
    assert_eq!(
        TemperatureText::CPU_NOT_CLAIMED,
        text(constants, "cpuNotClaimed")
    );

    for case in expected["conversions"].as_array().expect("conversions") {
        let raw = i32::try_from(case["raw"].as_i64().expect("raw")).expect("raw i32");
        let got = fpm_sensors::temperature_from_tenths_kelvin(raw);
        let expected_value = case["celsius"].as_f64().expect("celsius");
        assert!((got - expected_value).abs() < 1e-9, "tenths Kelvin {raw}");
    }

    for case in expected["formats"].as_array().expect("formats") {
        let unit = match text(case, "unit").as_str() {
            "Fahrenheit" => TemperatureUnit::Fahrenheit,
            _ => TemperatureUnit::Celsius,
        };
        let celsius = number(case, "celsius");
        assert_eq!(
            TemperatureText::format(celsius, unit),
            text(case, "text"),
            "format {:?}",
            case["celsius"]
        );
    }

    for case in expected["severities"].as_array().expect("severities") {
        let severity = TemperatureText::severity(number(case, "celsius"));
        assert_eq!(severity.as_str(), text(case, "severity"));
        assert_eq!(
            TemperatureText::severity_label(severity),
            text(case, "label")
        );
    }

    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let input = &case["input"];
        let status = match text(input, "status").as_str() {
            "Ok" => SensorStatus::Ok,
            "NeedsPermission" => SensorStatus::NeedsPermission,
            "Error" => SensorStatus::Error,
            _ => SensorStatus::Unavailable,
        };
        let readings: Vec<TemperatureProbeReading> = input["readings"]
            .as_array()
            .expect("readings")
            .iter()
            .map(|reading| TemperatureProbeReading {
                name: text(reading, "name"),
                celsius: reading["celsius"].as_f64().expect("celsius"),
                source: text(reading, "source"),
            })
            .collect();
        let raw = TemperatureProbeResult {
            status,
            reason: text(input, "reason"),
            readings,
        };
        let unit = match text(input, "unit").as_str() {
            "Fahrenheit" => TemperatureUnit::Fahrenheit,
            _ => TemperatureUnit::Celsius,
        };
        let built = build_temperatures(&raw, &sampled_at);
        let view = TemperatureView::from_readings(&built, unit);
        let exp = &case["expected"];
        let count = usize::try_from(exp["count"].as_u64().expect("count")).expect("count");
        assert_eq!(view.count, count, "{name} count");
        assert_eq!(view.status.as_str(), text(exp, "status"), "{name} status");
        assert_eq!(view.reason, text(exp, "reason"), "{name} reason");
        assert_eq!(view.name, text(exp, "name"), "{name} name");
        assert!(
            optional_number_eq(view.celsius, exp, "celsius"),
            "{name} celsius"
        );
        assert_eq!(view.source, text(exp, "source"), "{name} source");
        assert_eq!(
            view.available,
            exp["available"].as_bool().expect("available"),
            "{name} available"
        );
        assert_eq!(view.value_text, text(exp, "valueText"), "{name} valueText");
        assert_eq!(view.label, text(exp, "label"), "{name} label");
        assert_eq!(
            view.status_text,
            text(exp, "statusText"),
            "{name} statusText"
        );
        assert_eq!(
            view.severity.as_str(),
            text(exp, "severity"),
            "{name} severity"
        );
        assert_eq!(
            view.sampled_text,
            text(exp, "sampledText"),
            "{name} sampledText"
        );
        assert_eq!(view.tooltip, text(exp, "tooltip"), "{name} tooltip");
        assert_eq!(
            view.automation_name,
            text(exp, "automationName"),
            "{name} automationName"
        );
    }
}

#[test]
fn sensors_golden_inventory_covers_two_behaviours() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let mut actual: BTreeMap<String, usize> = BTreeMap::new();
    for file in files {
        if file.component == "fpm-sensors" && file.behaviour.starts_with("sensors-") {
            actual.insert(file.behaviour, file.vectors.len());
        }
    }
    let expected = BTreeMap::from([
        ("sensors-battery".to_owned(), 1_usize),
        ("sensors-temperature".to_owned(), 1_usize),
    ]);
    assert_eq!(actual, expected, "sensors golden behaviour inventory");
}
