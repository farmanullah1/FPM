// SPDX-License-Identifier: GPL-3.0-or-later
//! Battery and temperature sensor pure logic (card V10-R3-09).
//!
//! Ports the pure parts of C# `PCManager.Services.Sensors.SensorService`, `BatteryText`,
//! `TemperatureText` and the sensor models. Absence of a reading is a real answer: no function
//! here invents a percentage or a temperature. Windows probes live in `fpm-win` and the Tauri
//! shell; this crate has no OS dependencies and forbids `unsafe`.

#![forbid(unsafe_code)]

mod models;
mod service;
mod texts;

pub use models::{
    BatteryPowerLine, BatteryProbeResult, BatteryReading, SensorStatus, TemperatureProbeReading,
    TemperatureProbeResult, TemperatureReading, TemperatureSeverity, TemperatureUnit,
};
pub use service::{
    BatteryView, TemperatureView, battery_changed, build_battery, build_temperatures,
    temperature_changed,
};
pub use texts::{BatteryText, TemperatureText, temperature_from_tenths_kelvin};
