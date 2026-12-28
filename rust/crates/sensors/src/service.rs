// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure sensor decisions and view texts from C# `SensorService`, `BatteryStatusViewModel` and
//! `TemperatureStatusViewModel`. No timer or OS call lives here; the shell schedules sampling.

use crate::models::{
    BatteryPowerLine, BatteryProbeResult, BatteryReading, SensorStatus, TemperatureProbeResult,
    TemperatureReading, TemperatureSeverity, TemperatureUnit,
};
use crate::texts::{BatteryText, TemperatureText};

/// Builds one battery reading from raw Windows probe data and a local sample time (`HH:mm:ss`).
#[must_use]
pub fn build_battery(raw: &BatteryProbeResult, sampled_at: &str) -> BatteryReading {
    if !raw.has_battery {
        return BatteryReading::no_battery(sampled_at);
    }

    let line = match raw.ac_online {
        Some(true) => BatteryPowerLine::Online,
        Some(false) => BatteryPowerLine::Offline,
        None => BatteryPowerLine::Unknown,
    };

    if raw.percent.is_none()
        && raw.life_remaining_seconds.is_none()
        && line == BatteryPowerLine::Unknown
    {
        return BatteryReading {
            status: SensorStatus::Unavailable,
            reason: BatteryText::UNKNOWN_REASON.to_owned(),
            has_battery: true,
            power_line: line,
            source: BatteryText::POWER_STATUS_SOURCE.to_owned(),
            sampled_at: sampled_at.to_owned(),
            ..BatteryReading::default()
        };
    }

    let mut time = raw.life_remaining_seconds;
    let mut estimated = false;

    if let Some(rate) = raw.rate_milliwatts.filter(|rate| *rate > 0)
        && time.is_none()
    {
        let rate = f64::from(rate);
        if raw.charging {
            if let (Some(full), Some(remaining)) = (
                raw.full_charged_milliwatt_hours,
                raw.remaining_milliwatt_hours,
            ) && full > remaining
            {
                time = Some(f64::from(full - remaining) / rate * 3600.0);
                estimated = true;
            }
        } else if line == BatteryPowerLine::Offline
            && let Some(capacity) = raw.remaining_milliwatt_hours.filter(|value| *value > 0)
        {
            time = Some(f64::from(capacity) / rate * 3600.0);
            estimated = true;
        }
    }

    let health = raw
        .designed_milliwatt_hours
        .filter(|value| *value > 0)
        .zip(raw.full_charged_milliwatt_hours)
        .map(|(designed, charged)| {
            (f64::from(charged) * 100.0 / f64::from(designed)).clamp(0.0, 100.0)
        });

    let source =
        if raw.designed_milliwatt_hours.is_none() && raw.full_charged_milliwatt_hours.is_none() {
            BatteryText::POWER_STATUS_SOURCE
        } else {
            BatteryText::WMI_SOURCE
        };

    BatteryReading {
        status: SensorStatus::Ok,
        reason: String::new(),
        has_battery: true,
        percent: raw.percent,
        power_line: line,
        charging: raw.charging,
        time_remaining_seconds: time,
        time_estimated: estimated,
        health_percent: health,
        source: source.to_owned(),
        sampled_at: sampled_at.to_owned(),
    }
}

/// Converts one temperature probe pass into readings, keeping honest unavailable states.
#[must_use]
pub fn build_temperatures(
    raw: &TemperatureProbeResult,
    sampled_at: &str,
) -> Vec<TemperatureReading> {
    if raw.status == SensorStatus::Ok {
        return raw
            .readings
            .iter()
            .map(|reading| TemperatureReading {
                status: SensorStatus::Ok,
                reason: String::new(),
                name: reading.name.clone(),
                celsius: Some(reading.celsius),
                source: reading.source.clone(),
                sampled_at: sampled_at.to_owned(),
            })
            .collect();
    }
    vec![TemperatureReading {
        status: raw.status,
        reason: raw.reason.clone(),
        name: TemperatureText::SYSTEM_ZONE_NAME.to_owned(),
        celsius: None,
        source: TemperatureText::SYSTEM_ZONE_SOURCE.to_owned(),
        sampled_at: sampled_at.to_owned(),
    }]
}

/// True when a battery reading differs in a field that changes the log line.
#[must_use]
pub fn battery_changed(previous: &BatteryReading, next: &BatteryReading) -> bool {
    previous.status != next.status
        || previous.percent != next.percent
        || previous.power_line != next.power_line
        || previous.charging != next.charging
        || previous.time_remaining_seconds != next.time_remaining_seconds
        || previous.health_percent != next.health_percent
}

/// True when the temperature readings differ in status, value or reason.
#[must_use]
pub fn temperature_changed(previous: &[TemperatureReading], next: &[TemperatureReading]) -> bool {
    if previous.len() != next.len() {
        return true;
    }
    previous
        .iter()
        .zip(next)
        .any(|(a, b)| a.status != b.status || a.celsius != b.celsius || a.reason != b.reason)
}

/// Presentation texts for the shared battery tile, matching `BatteryStatusViewModel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatteryView {
    /// Percentage text.
    pub percent_text: String,
    /// AC/charging/on-battery/reason text.
    pub detail_text: String,
    /// Remaining-time or line text.
    pub time_text: String,
    /// Health text.
    pub health_text: String,
    /// `Health <health>`.
    pub health_badge_text: String,
    /// `Sampled HH:mm:ss`.
    pub sampled_text: String,
    /// Multi-line tooltip.
    pub tooltip: String,
    /// Automation name for screen readers.
    pub automation_name: String,
}

impl BatteryView {
    /// Builds every derived battery text from one reading.
    #[must_use]
    pub fn from_reading(reading: &BatteryReading) -> Self {
        let percent_text = BatteryText::percent(reading.percent);
        let detail_text = BatteryText::detail(reading);
        let time_text = if reading.status == SensorStatus::Ok {
            match reading.power_line {
                BatteryPowerLine::Online if reading.charging => {
                    BatteryText::time(reading.time_remaining_seconds, reading.time_estimated)
                }
                BatteryPowerLine::Online if reading.percent.is_some_and(|value| value >= 100) => {
                    BatteryText::FULLY_CHARGED.to_owned()
                }
                BatteryPowerLine::Online => BatteryText::ON_AC.to_owned(),
                _ => BatteryText::time(reading.time_remaining_seconds, reading.time_estimated),
            }
        } else {
            BatteryText::UNAVAILABLE.to_owned()
        };
        let health_text = BatteryText::health(reading.health_percent);
        let health_badge_text = format!("{} {health_text}", BatteryText::HEALTH_LABEL);
        let sampled_text = BatteryText::sampled_at(&reading.sampled_at);
        let tooltip = format!(
            "{detail_text}\nTime: {time_text}\n{}: {health_text}\nSource: {}\n{sampled_text}",
            BatteryText::HEALTH_LABEL,
            reading.source
        );
        let automation_name = format!("Battery {percent_text}, {detail_text}");
        Self {
            percent_text,
            detail_text,
            time_text,
            health_text,
            health_badge_text,
            sampled_text,
            tooltip,
            automation_name,
        }
    }
}

/// Presentation texts for the primary temperature tile, matching `TemperatureStatusViewModel`.
#[derive(Debug, Clone, PartialEq)]
pub struct TemperatureView {
    /// Number of readings supplied.
    pub count: usize,
    /// Primary reading status.
    pub status: SensorStatus,
    /// Primary reading reason.
    pub reason: String,
    /// Primary reading name (`""` when the default reading is used).
    pub name: String,
    /// Primary reading value in Celsius.
    pub celsius: Option<f64>,
    /// Primary reading source.
    pub source: String,
    /// True when the primary reading is `Ok` with a value.
    pub available: bool,
    /// Formatted value in the chosen unit.
    pub value_text: String,
    /// Display label, falling back to `System thermal zone`.
    pub label: String,
    /// Severity label when available, otherwise the reason or `Unavailable`.
    pub status_text: String,
    /// Severity bucket of the primary reading.
    pub severity: TemperatureSeverity,
    /// `Sampled HH:mm:ss`.
    pub sampled_text: String,
    /// Multi-line tooltip.
    pub tooltip: String,
    /// Automation name for screen readers.
    pub automation_name: String,
}

impl TemperatureView {
    /// Builds the primary tile texts from the readings list and display unit.
    #[must_use]
    pub fn from_readings(readings: &[TemperatureReading], unit: TemperatureUnit) -> Self {
        let primary = readings
            .first()
            .cloned()
            .unwrap_or_else(TemperatureReading::default_view);
        let available = primary.status == SensorStatus::Ok && primary.celsius.is_some();
        let value_text = TemperatureText::format(primary.celsius, unit);
        let label = if primary.name.is_empty() {
            TemperatureText::SYSTEM_ZONE_NAME.to_owned()
        } else {
            primary.name.clone()
        };
        let severity = TemperatureText::severity(primary.celsius);
        let status_text = if available {
            TemperatureText::severity_label(severity).to_owned()
        } else if primary.reason.is_empty() {
            TemperatureText::UNAVAILABLE.to_owned()
        } else {
            primary.reason.clone()
        };
        let sampled_text = TemperatureText::sampled_at(&primary.sampled_at);
        let tooltip = format!(
            "{label}\n{value_text} \u{00b7} {status_text}\nSource: {}\n{sampled_text}\n{}",
            primary.source,
            TemperatureText::CPU_NOT_CLAIMED
        );
        let automation_name = format!("Temperature {value_text}, {label}");
        Self {
            count: readings.len(),
            status: primary.status,
            reason: primary.reason,
            name: primary.name,
            celsius: primary.celsius,
            source: primary.source,
            available,
            value_text,
            label,
            status_text,
            severity,
            sampled_text,
            tooltip,
            automation_name,
        }
    }
}
