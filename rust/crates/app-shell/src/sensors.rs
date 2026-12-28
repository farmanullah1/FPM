// SPDX-License-Identifier: GPL-3.0-or-later
//! Tauri state and commands for the Sensors card (card V10-R3-09).
//!
//! Samples the battery and temperature probes on demand and caches the last reading. The UI polls
//! every 5 s while Home is visible (the C# service also has a 30 s background cadence; the Rust
//! shell has no other sensor surface yet, so it does not poll in the background).

use std::sync::Mutex;
use std::time::SystemTime;

use fpm_features::{FeatureState, Registry};
use fpm_sensors::{
    BatteryReading, BatteryText, BatteryView, SensorStatus, TemperatureReading, TemperatureText,
    TemperatureUnit as SensorUnit, TemperatureView, build_battery, build_temperatures,
};
use fpm_settings::TemperatureUnit;
use serde::Deserialize;
use serde_json::{Value, json};

struct Readings {
    battery: BatteryReading,
    temperatures: Vec<TemperatureReading>,
    include_gpu: bool,
}

/// Cached sensor readings held by the Tauri app.
#[derive(Default)]
pub struct SensorsState {
    inner: Mutex<Option<Readings>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UnitRequest {
    fahrenheit: bool,
}

fn local_time_text() -> String {
    fpm_win::local_timestamp(SystemTime::now())
        .ok()
        .and_then(|text| text.get(11..19).map(str::to_owned))
        .unwrap_or_else(|| "00:00:00".to_owned())
}

fn hardware_sensors_enabled() -> bool {
    let Ok(registry) = Registry::embedded() else {
        return false;
    };
    let settings = crate::shell::settings_store().load().settings;
    FeatureState::resolve(&registry, &settings, false).is_enabled("speed.sensors")
}

fn sample() -> Readings {
    let sampled_at = local_time_text();
    let include_gpu = hardware_sensors_enabled();
    let raw_battery = crate::sensors_data::sample_battery_raw();
    let battery = build_battery(&raw_battery, &sampled_at);
    let raw_temperatures = crate::sensors_data::sample_temperature_probe(include_gpu);
    let temperatures = build_temperatures(&raw_temperatures, &sampled_at);
    Readings {
        battery,
        temperatures,
        include_gpu,
    }
}

fn sensor_unit(unit: TemperatureUnit) -> SensorUnit {
    match unit {
        TemperatureUnit::Celsius => SensorUnit::Celsius,
        TemperatureUnit::Fahrenheit => SensorUnit::Fahrenheit,
    }
}

fn temperature_reading_json(reading: &TemperatureReading, unit: SensorUnit) -> Value {
    let value_text = TemperatureText::format(reading.celsius, unit);
    let status_text = if reading.status == SensorStatus::Ok && reading.celsius.is_some() {
        TemperatureText::severity_label(TemperatureText::severity(reading.celsius)).to_owned()
    } else if reading.reason.is_empty() {
        TemperatureText::UNAVAILABLE.to_owned()
    } else {
        reading.reason.clone()
    };
    json!({
        "status": reading.status.as_str(),
        "available": reading.status == SensorStatus::Ok && reading.celsius.is_some(),
        "name": reading.name,
        "valueText": value_text,
        "statusText": status_text,
        "source": reading.source,
    })
}

fn payload_for(readings: &Readings, unit: TemperatureUnit) -> String {
    let sensor_unit = sensor_unit(unit);
    let battery_view = BatteryView::from_reading(&readings.battery);
    let temperature_view = TemperatureView::from_readings(&readings.temperatures, sensor_unit);
    let list: Vec<Value> = readings
        .temperatures
        .iter()
        .map(|reading| temperature_reading_json(reading, sensor_unit))
        .collect();
    json!({
        "sampledAt": readings.battery.sampled_at,
        "battery": {
            "hasBattery": readings.battery.has_battery,
            "status": readings.battery.status.as_str(),
            "source": readings.battery.source,
            "percentText": battery_view.percent_text,
            "detailText": battery_view.detail_text,
            "timeText": battery_view.time_text,
            "healthText": battery_view.health_text,
            "healthBadgeText": battery_view.health_badge_text,
            "sampledText": battery_view.sampled_text,
            "tooltip": battery_view.tooltip,
            "automationName": battery_view.automation_name,
        },
        "temperature": {
            "status": temperature_view.status.as_str(),
            "available": temperature_view.available,
            "valueText": temperature_view.value_text,
            "label": temperature_view.label,
            "statusText": temperature_view.status_text,
            "severity": temperature_view.severity.as_str(),
            "sampledText": temperature_view.sampled_text,
            "tooltip": temperature_view.tooltip,
            "automationName": temperature_view.automation_name,
            "unit": sensor_unit.as_str(),
            "unitSymbol": TemperatureText::unit_symbol(sensor_unit),
            "hardwareSensorEnabled": readings.include_gpu,
            "cpuNotClaimed": TemperatureText::CPU_NOT_CLAIMED,
            "readings": list,
        },
        "constants": {
            "healthLabel": BatteryText::HEALTH_LABEL,
        }
    })
    .to_string()
}

fn payload(readings: &Readings) -> String {
    let unit = crate::shell::settings_store()
        .load()
        .settings
        .temperature_unit;
    payload_for(readings, unit)
}

fn locked(state: &SensorsState) -> Result<std::sync::MutexGuard<'_, Option<Readings>>, String> {
    state
        .inner
        .lock()
        .map_err(|_| "Sensor state is unavailable.".to_owned())
}

/// Returns the cached readings, or samples now when no sample exists yet.
///
/// # Errors
///
/// Returns an error only when the state lock is poisoned.
pub fn sensors_state(state: &SensorsState) -> Result<String, String> {
    let mut guard = locked(state)?;
    if guard.is_none() {
        *guard = Some(sample());
    }
    let payload = guard.as_ref().map_or_else(String::new, payload);
    Ok(payload)
}

/// Samples the probes again and returns the fresh payload.
///
/// # Errors
///
/// Returns an error only when the state lock is poisoned.
pub fn sensors_refresh(state: &SensorsState) -> Result<String, String> {
    let mut guard = locked(state)?;
    let readings = sample();
    let payload = payload(&readings);
    *guard = Some(readings);
    Ok(payload)
}

/// Saves the Celsius/Fahrenheit choice (`request` JSON `{fahrenheit}`) and returns fresh state.
///
/// # Errors
///
/// Returns an error for a bad request, a failed settings save or a poisoned state lock.
pub fn sensors_set_unit(state: &SensorsState, request: &str) -> Result<String, String> {
    let request: UnitRequest = serde_json::from_str(request)
        .map_err(|error| format!("bad temperature unit request: {error}"))?;
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    settings.temperature_unit = if request.fahrenheit {
        TemperatureUnit::Fahrenheit
    } else {
        TemperatureUnit::Celsius
    };
    store.save(&settings).map_err(|error| error.to_string())?;
    let mut guard = locked(state)?;
    if guard.is_none() {
        *guard = Some(sample());
    }
    let payload = guard.as_ref().map_or_else(String::new, |readings| {
        payload_for(readings, settings.temperature_unit)
    });
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readings() -> Readings {
        let battery = BatteryReading::no_battery("14:30:05");
        let temperatures = build_temperatures(
            &fpm_sensors::TemperatureProbeResult {
                status: SensorStatus::NeedsPermission,
                reason: TemperatureText::NEEDS_ADMIN_REASON.to_owned(),
                readings: Vec::new(),
            },
            "14:30:05",
        );
        Readings {
            battery,
            temperatures,
            include_gpu: false,
        }
    }

    #[test]
    fn payload_exposes_honest_unavailable_battery_and_temperature() {
        let payload: Value =
            serde_json::from_str(&payload_for(&readings(), TemperatureUnit::Celsius))
                .expect("json");
        assert_eq!(payload["battery"]["hasBattery"], false);
        assert_eq!(payload["battery"]["percentText"], "Unavailable");
        assert_eq!(payload["temperature"]["available"], false);
        assert_eq!(payload["temperature"]["label"], "System thermal zone");
        assert_eq!(payload["temperature"]["valueText"], "Unavailable");
        assert_eq!(
            payload["temperature"]["statusText"],
            TemperatureText::NEEDS_ADMIN_REASON
        );
        assert_eq!(payload["temperature"]["unit"], "Celsius");
        assert_eq!(payload["temperature"]["severity"], "Normal");
    }

    #[test]
    fn payload_uses_fahrenheit_when_selected() {
        let payload: Value =
            serde_json::from_str(&payload_for(&readings(), TemperatureUnit::Fahrenheit))
                .expect("json");
        assert_eq!(payload["temperature"]["unit"], "Fahrenheit");
        assert_eq!(payload["temperature"]["unitSymbol"], "°F");
    }
}
