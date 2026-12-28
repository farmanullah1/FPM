// SPDX-License-Identifier: GPL-3.0-or-later
//! Every battery and temperature string, unit and formatting rule from C# `BatteryText` and
//! `TemperatureText`. Unavailable states are explicit; there is no fabricated value.

use crate::models::{
    BatteryPowerLine, BatteryReading, SensorStatus, TemperatureSeverity, TemperatureUnit,
};

/// Temperature thresholds: ok below 70 °C, warm 70 to below 85, hot above 85.
pub const WARM_CELSIUS: f64 = 70.0;
/// Hot threshold in degrees Celsius.
pub const HOT_CELSIUS: f64 = 85.0;

/// Battery strings, units and formatting rules matching C# `BatteryText`.
pub struct BatteryText;

impl BatteryText {
    /// Reason used when Windows reports no battery.
    pub const NO_BATTERY: &'static str = "No battery detected";
    /// Shared unavailable text.
    pub const UNAVAILABLE: &'static str = "Unavailable";
    /// Shown while Windows has not yet calculated the remaining time.
    pub const CALCULATING: &'static str = "Calculating…";
    /// Detail text while plugged in.
    pub const ON_AC: &'static str = "On AC power";
    /// Time text at full charge on AC.
    pub const FULLY_CHARGED: &'static str = "Fully charged";
    /// Detail text while charging.
    pub const CHARGING: &'static str = "Charging";
    /// Detail text while discharging.
    pub const ON_BATTERY: &'static str = "On battery";
    /// Suffix added to estimated remaining times.
    pub const ESTIMATED_SUFFIX: &'static str = " (estimated)";
    /// Health label.
    pub const HEALTH_LABEL: &'static str = "Health";
    /// Source label for `GetSystemPowerStatus`.
    pub const POWER_STATUS_SOURCE: &'static str = "GetSystemPowerStatus";
    /// Source label for the root WMI battery classes.
    pub const WMI_SOURCE: &'static str = "root\\WMI battery classes";
    /// Reason used when Windows reports a battery but no state.
    pub const UNKNOWN_REASON: &'static str = "Windows did not report a battery state";

    /// Formats a percentage, or `Unavailable` when Windows did not report it.
    #[must_use]
    pub fn percent(percent: Option<i32>) -> String {
        percent.map_or_else(|| Self::UNAVAILABLE.to_owned(), |value| format!("{value}%"))
    }

    /// Formats a remaining time in seconds, or `Calculating…` when unknown.
    #[must_use]
    pub fn time(seconds: Option<f64>, estimated: bool) -> String {
        let Some(value) = seconds else {
            return Self::CALCULATING.to_owned();
        };
        let total_minutes = (value / 60.0).round_ties_even();
        let total_minutes = if total_minutes.is_finite() {
            #[allow(clippy::cast_possible_truncation)]
            let minutes = total_minutes as i64;
            minutes
        } else {
            0
        };
        let text = if total_minutes >= 60 {
            format!("{} h {:02} m", total_minutes / 60, total_minutes % 60)
        } else {
            format!("{total_minutes} m")
        };
        if estimated {
            text + Self::ESTIMATED_SUFFIX
        } else {
            text
        }
    }

    /// Formats the battery health, or `Unavailable` when capacity data is absent.
    #[must_use]
    pub fn health(health_percent: Option<f64>) -> String {
        health_percent.map_or_else(
            || Self::UNAVAILABLE.to_owned(),
            |value| format!("{value:.0}%"),
        )
    }

    /// Formats the local sample time as `Sampled HH:mm:ss`.
    #[must_use]
    pub fn sampled_at(sampled_at: &str) -> String {
        format!("Sampled {sampled_at}")
    }

    /// Detail line: AC/charging/on-battery when ok, otherwise the reason or `Unavailable`.
    #[must_use]
    pub fn detail(reading: &BatteryReading) -> String {
        match reading.status {
            SensorStatus::Ok => {
                if reading.power_line == BatteryPowerLine::Online {
                    Self::ON_AC.to_owned()
                } else if reading.charging {
                    Self::CHARGING.to_owned()
                } else {
                    Self::ON_BATTERY.to_owned()
                }
            }
            _ => {
                if reading.reason.is_empty() {
                    Self::UNAVAILABLE.to_owned()
                } else {
                    reading.reason.clone()
                }
            }
        }
    }
}

/// Temperature strings, units and conversions matching C# `TemperatureText`.
pub struct TemperatureText;

impl TemperatureText {
    /// Shared unavailable text.
    pub const UNAVAILABLE: &'static str = "Unavailable";
    /// Label for ACPI system thermal zones.
    pub const SYSTEM_ZONE_NAME: &'static str = "System thermal zone";
    /// Label for an NVIDIA GPU temperature.
    pub const GPU_NAME: &'static str = "GPU";
    /// Source label for the ACPI thermal zone.
    pub const SYSTEM_ZONE_SOURCE: &'static str =
        "ACPI thermal zone (root\\WMI MSAcpi_ThermalZoneTemperature)";
    /// Source label for NVIDIA NVML.
    pub const NVML_SOURCE: &'static str = "NVIDIA NVML";
    /// Reason used when Windows exposes no thermal zone.
    pub const NO_ZONE_REASON: &'static str = "Windows exposes no ACPI thermal zone";
    /// Reason used when Windows blocks thermal zone access.
    pub const NEEDS_ADMIN_REASON: &'static str =
        "Windows blocks thermal zone access; hardware sensors need administrator rights";
    /// Reason used when NVIDIA NVML is absent.
    pub const NO_NVML_REASON: &'static str = "NVIDIA NVML is not present on this machine";
    /// Explicit note that an ACPI system zone is not a CPU temperature.
    pub const CPU_NOT_CLAIMED: &'static str = "System thermal zone (ACPI) is not a CPU temperature";

    /// Unit symbol for Celsius or Fahrenheit.
    #[must_use]
    pub const fn unit_symbol(unit: TemperatureUnit) -> &'static str {
        match unit {
            TemperatureUnit::Fahrenheit => "°F",
            TemperatureUnit::Celsius => "°C",
        }
    }

    /// Converts a Celsius value to the chosen display unit.
    #[must_use]
    pub fn convert(celsius: f64, unit: TemperatureUnit) -> f64 {
        match unit {
            TemperatureUnit::Fahrenheit => (celsius * 9.0 / 5.0) + 32.0,
            TemperatureUnit::Celsius => celsius,
        }
    }

    /// Formats a Celsius value in the chosen unit, rounded to whole degrees.
    #[must_use]
    pub fn format(celsius: Option<f64>, unit: TemperatureUnit) -> String {
        celsius.map_or_else(
            || Self::UNAVAILABLE.to_owned(),
            |value| {
                format!(
                    "{:.0} {}",
                    Self::convert(value, unit),
                    Self::unit_symbol(unit)
                )
            },
        )
    }

    /// Severity bucket: normal below 70 °C, warm 70 to below 85, hot 85 and above.
    #[must_use]
    pub fn severity(celsius: Option<f64>) -> TemperatureSeverity {
        match celsius {
            Some(value) if value >= HOT_CELSIUS => TemperatureSeverity::Hot,
            Some(value) if value >= WARM_CELSIUS => TemperatureSeverity::Warm,
            _ => TemperatureSeverity::Normal,
        }
    }

    /// Human label for a severity bucket.
    #[must_use]
    pub const fn severity_label(severity: TemperatureSeverity) -> &'static str {
        match severity {
            TemperatureSeverity::Hot => "Hot",
            TemperatureSeverity::Warm => "Warm",
            TemperatureSeverity::Normal => "Normal",
        }
    }

    /// Formats the local sample time as `Sampled HH:mm:ss`.
    #[must_use]
    pub fn sampled_at(sampled_at: &str) -> String {
        format!("Sampled {sampled_at}")
    }
}

/// ACPI reports tenths of Kelvin; converts to Celsius before anything else sees the value.
#[must_use]
pub fn temperature_from_tenths_kelvin(raw: i32) -> f64 {
    (f64::from(raw) / 10.0) - 273.15
}
