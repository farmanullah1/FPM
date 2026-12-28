// SPDX-License-Identifier: GPL-3.0-or-later
//! Sensor data models matching C# `SensorModels.cs`, `TemperatureModels.cs` and the probe
//! result records in `IBatteryProbe.cs` / `ITemperatureProbe.cs`.

/// Outcome of one sensor sample. `Unavailable` is a real answer, never a placeholder value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SensorStatus {
    /// A value was reported.
    Ok,
    /// The source did not report a value; the reason says why.
    #[default]
    Unavailable,
    /// Windows denied access; hardware sensors need administrator rights.
    NeedsPermission,
    /// The sample itself failed.
    Error,
}

impl SensorStatus {
    /// Stable name matching the C# enum member name used in golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "Ok",
            Self::Unavailable => "Unavailable",
            Self::NeedsPermission => "NeedsPermission",
            Self::Error => "Error",
        }
    }
}

/// AC power line state reported by Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BatteryPowerLine {
    /// Windows did not report AC state.
    #[default]
    Unknown,
    /// The PC is plugged in.
    Online,
    /// The PC is running from the battery.
    Offline,
}

impl BatteryPowerLine {
    /// Stable name matching the C# enum member name used in golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Online => "Online",
            Self::Offline => "Offline",
        }
    }
}

/// Raw battery data from Windows. `None` means Windows did not report the value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BatteryProbeResult {
    /// Windows reports a battery on this PC.
    pub has_battery: bool,
    /// AC line state; `None` when unknown.
    pub ac_online: Option<bool>,
    /// Windows says the battery is charging.
    pub charging: bool,
    /// Battery percentage; `None` when unknown.
    pub percent: Option<i32>,
    /// Battery life time in seconds; `None` when Windows does not know.
    pub life_remaining_seconds: Option<f64>,
    /// Battery discharge/charge rate in milliwatts.
    pub rate_milliwatts: Option<u32>,
    /// Remaining capacity in milliwatt-hours.
    pub remaining_milliwatt_hours: Option<u32>,
    /// Design capacity in milliwatt-hours.
    pub designed_milliwatt_hours: Option<u32>,
    /// Full-charged capacity in milliwatt-hours.
    pub full_charged_milliwatt_hours: Option<u32>,
}

/// One battery sample. `percent` is `None` whenever Windows did not report it; the UI shows
/// `Unavailable` with `reason` rather than inventing a number.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BatteryReading {
    /// Sample status.
    pub status: SensorStatus,
    /// Why the sample is unavailable or failed.
    pub reason: String,
    /// Windows reports a battery.
    pub has_battery: bool,
    /// Battery percentage.
    pub percent: Option<i32>,
    /// AC power line state.
    pub power_line: BatteryPowerLine,
    /// Windows says the battery is charging.
    pub charging: bool,
    /// Remaining time in seconds.
    pub time_remaining_seconds: Option<f64>,
    /// The remaining time was estimated from capacity and rate.
    pub time_estimated: bool,
    /// Battery health percentage (`0..=100`).
    pub health_percent: Option<f64>,
    /// Probe source label.
    pub source: String,
    /// Local sample time (`HH:mm:ss`).
    pub sampled_at: String,
}

impl BatteryReading {
    /// Builds the C# `BatteryReading.NoBattery` value.
    #[must_use]
    pub fn no_battery(sampled_at: &str) -> Self {
        Self {
            status: SensorStatus::Unavailable,
            reason: crate::texts::BatteryText::NO_BATTERY.to_owned(),
            has_battery: false,
            power_line: BatteryPowerLine::Unknown,
            source: crate::texts::BatteryText::POWER_STATUS_SOURCE.to_owned(),
            sampled_at: sampled_at.to_owned(),
            ..Self::default()
        }
    }
}

/// Display unit for temperature readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemperatureUnit {
    /// Degrees Celsius.
    #[default]
    Celsius,
    /// Degrees Fahrenheit.
    Fahrenheit,
}

impl TemperatureUnit {
    /// Stable name matching the C# enum member name used in golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Celsius => "Celsius",
            Self::Fahrenheit => "Fahrenheit",
        }
    }
}

/// Severity bucket used for text and colour; never inferred in the views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemperatureSeverity {
    /// Below 70 °C.
    #[default]
    Normal,
    /// 70 °C to below 85 °C.
    Warm,
    /// 85 °C and above.
    Hot,
}

impl TemperatureSeverity {
    /// Stable name matching the C# enum member name used in golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Warm => "Warm",
            Self::Hot => "Hot",
        }
    }
}

/// One temperature sample. ACPI thermal zones are system zones, never presented as "CPU"; the
/// name and source travel with the value so the UI cannot mislabel it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TemperatureReading {
    /// Sample status.
    pub status: SensorStatus,
    /// Why the sample is unavailable or failed.
    pub reason: String,
    /// Human label of the zone, for example `System thermal zone` or `GPU`.
    pub name: String,
    /// Temperature in degrees Celsius.
    pub celsius: Option<f64>,
    /// Probe source label.
    pub source: String,
    /// Local sample time (`HH:mm:ss`). Defaults to C# `DateTime.MinValue` text.
    pub sampled_at: String,
}

impl TemperatureReading {
    /// Builds a reading with the C# default sampled time (`Sampled 00:00:00`).
    #[must_use]
    pub fn default_view() -> Self {
        Self {
            sampled_at: "00:00:00".to_owned(),
            ..Self::default()
        }
    }
}

/// One probe reading with its own label and source.
#[derive(Debug, Clone, PartialEq)]
pub struct TemperatureProbeReading {
    /// Human label of the zone.
    pub name: String,
    /// Temperature in degrees Celsius.
    pub celsius: f64,
    /// Probe source label.
    pub source: String,
}

/// Result of one temperature probe pass. A status other than `Ok` carries the honest reason;
/// `readings` is empty in that case.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TemperatureProbeResult {
    /// Probe status.
    pub status: SensorStatus,
    /// Why no temperature was reported.
    pub reason: String,
    /// Readings when the status is `Ok`.
    pub readings: Vec<TemperatureProbeReading>,
}
