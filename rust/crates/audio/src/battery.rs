// SPDX-License-Identifier: GPL-3.0-or-later
//! Bluetooth earphone battery reading (port of C# `BatteryReader`, card V10-R4-02).

use std::sync::Arc;

/// Reason text when no Bluetooth earphone is connected (C# `BatteryReader.NoDeviceReason`).
pub const NO_DEVICE_REASON: &str = "No Bluetooth earphone is connected.";
/// Reason text when Windows exposes no battery percentage for the headset.
pub const NOT_REPORTED_REASON: &str = "this headset does not report battery to Windows";

const LEFT_TOKENS: &[&str] = &["left", "(l)", "- l", "_l_"];
const RIGHT_TOKENS: &[&str] = &["right", "(r)", "- r", "_r_"];
const CASE_TOKENS: &[&str] = &["case", "charging case", "box"];

/// One Bluetooth device as Windows exposes it. `None` percent/status means not reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothBatteryDevice {
    /// Device instance id.
    pub device_id: String,
    /// Friendly device name, when Windows exposes one.
    pub name: Option<String>,
    /// Battery percentage, when reported.
    pub percent: Option<i32>,
    /// Battery status code, when reported.
    pub status: Option<i32>,
}

/// Earphone battery as Windows exposes it; `available` is false with a reason otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AudioBatteryReading {
    /// True when at least one valid percentage was reported.
    pub available: bool,
    /// Overall battery percentage, when reported.
    pub overall_percent: Option<i32>,
    /// Left earbud percentage, when reported.
    pub left_percent: Option<i32>,
    /// Right earbud percentage, when reported.
    pub right_percent: Option<i32>,
    /// Charging case percentage, when reported.
    pub case_percent: Option<i32>,
    /// Charging state, when reported.
    pub charging: Option<bool>,
    /// Device name, empty when unavailable.
    pub device_name: String,
    /// Why the reading is unavailable.
    pub unavailable_reason: Option<String>,
}

impl AudioBatteryReading {
    /// Unavailable reading with a reason.
    #[must_use]
    pub fn unavailable(reason: &str) -> Self {
        Self {
            available: false,
            unavailable_reason: Some(reason.to_owned()),
            ..Self::default()
        }
    }
}

/// Source of Bluetooth battery devices (real cfgmgr32 or a fake).
pub trait BluetoothBatteryDeviceSource: Send + Sync {
    /// Enumerates earphone-like Bluetooth devices; `None` mirrors a source that throws.
    fn enumerate(&self) -> Option<Vec<BluetoothBatteryDevice>>;
}

/// Reads the phone/earphone battery for Audio Guard rules.
pub trait EarphoneBatteryReader: Send + Sync {
    /// Reads the current earphone battery.
    fn read(&self) -> AudioBatteryReading;
}

/// Pure port of C# `BatteryReader`: turns device properties into one battery reading.
pub struct BatteryReader {
    source: Arc<dyn BluetoothBatteryDeviceSource>,
}

impl EarphoneBatteryReader for BatteryReader {
    fn read(&self) -> AudioBatteryReading {
        BatteryReader::read(self)
    }
}

impl BatteryReader {
    /// Creates a reader over a device source.
    #[must_use]
    pub fn new(source: Arc<dyn BluetoothBatteryDeviceSource>) -> Self {
        Self { source }
    }

    /// Reads and aggregates the device list. Unknown battery is Unavailable, never zero.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn read(&self) -> AudioBatteryReading {
        let Some(devices) = self.source.enumerate() else {
            return AudioBatteryReading::unavailable("The Bluetooth battery could not be read.");
        };
        if devices.is_empty() {
            return AudioBatteryReading::unavailable(NO_DEVICE_REASON);
        }

        let mut overall = None;
        let mut left = None;
        let mut right = None;
        let mut case_percent = None;
        let mut charging = None;
        let mut device_name = String::new();
        let mut any_reported = false;
        let mut any_charging = false;
        let mut any_not_charging = false;

        for device in &devices {
            let Some(value) = device.percent.filter(|value| (0..=100).contains(value)) else {
                continue;
            };
            any_reported = true;
            if device_name.trim().is_empty() {
                device_name = device.name.clone().unwrap_or_default();
            }
            if device.status == Some(3) {
                any_charging = true;
            } else if matches!(device.status, Some(1 | 2)) {
                any_not_charging = true;
            }

            let name = device.name.clone().unwrap_or_default().to_lowercase();
            let id = device.device_id.to_lowercase();
            if matches_tokens(&name, &id, LEFT_TOKENS) {
                left = Some(value);
            } else if matches_tokens(&name, &id, RIGHT_TOKENS) {
                right = Some(value);
            } else if matches_tokens(&name, &id, CASE_TOKENS) {
                case_percent = Some(value);
            } else {
                overall = Some(value);
            }
        }

        if !any_reported {
            return AudioBatteryReading::unavailable(NOT_REPORTED_REASON);
        }
        if any_charging {
            charging = Some(true);
        } else if any_not_charging {
            charging = Some(false);
        }

        AudioBatteryReading {
            available: true,
            overall_percent: overall,
            left_percent: left,
            right_percent: right,
            case_percent,
            charging,
            device_name: if device_name.trim().is_empty() {
                "Bluetooth earphone".to_owned()
            } else {
                device_name
            },
            unavailable_reason: None,
        }
    }
}

fn matches_tokens(name: &str, id: &str, tokens: &[&str]) -> bool {
    tokens
        .iter()
        .any(|token| name.contains(token) || id.contains(token))
}
