// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only battery power state through `GetSystemPowerStatus` (card V10-R3-09).
//!
//! Mirrors C# `WindowsBatteryProbe`'s kernel32 part. The WMI capacity queries live in the Tauri
//! shell and use fixed arguments, like the other probes in the Rust port.

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

const NO_BATTERY_FLAG: u8 = 0x80;
const CHARGING_FLAG: u8 = 0x08;
const PERCENT_UNKNOWN: u8 = 0xFF;
const UNKNOWN_LIFE_SECONDS: u32 = 0xFFFF_FFFF;

/// Read-only power state reported by Windows. `None` means Windows did not report the value;
/// callers show `Unavailable` instead of inventing a number.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PowerStatus {
    /// `GetSystemPowerStatus` succeeded.
    pub ok: bool,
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
}

/// Reads the current power state through `GetSystemPowerStatus`.
#[must_use]
pub fn power_status() -> PowerStatus {
    let mut raw = SYSTEM_POWER_STATUS::default();
    // SAFETY: `raw` is a valid writable `SYSTEM_POWER_STATUS` on the stack and the call takes
    // only that out-pointer. `GetSystemPowerStatus` has no other preconditions.
    let ok = unsafe { GetSystemPowerStatus(&raw mut raw) }.is_ok();
    map_status(ok, &raw)
}

fn map_status(ok: bool, status: &SYSTEM_POWER_STATUS) -> PowerStatus {
    let has_battery = ok && (status.BatteryFlag & NO_BATTERY_FLAG) == 0;
    let percent = if ok && status.BatteryLifePercent != PERCENT_UNKNOWN {
        Some(i32::from(status.BatteryLifePercent))
    } else {
        None
    };
    let ac_online = if ok {
        match status.ACLineStatus {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    } else {
        None
    };
    let life_remaining_seconds = if ok && status.BatteryLifeTime != UNKNOWN_LIFE_SECONDS {
        Some(f64::from(status.BatteryLifeTime))
    } else {
        None
    };
    PowerStatus {
        ok,
        has_battery,
        ac_online,
        charging: ok && (status.BatteryFlag & CHARGING_FLAG) != 0,
        percent,
        life_remaining_seconds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(ac: u8, flags: u8, percent: u8, life: u32) -> SYSTEM_POWER_STATUS {
        SYSTEM_POWER_STATUS {
            ACLineStatus: ac,
            BatteryFlag: flags,
            BatteryLifePercent: percent,
            SystemStatusFlag: 0,
            BatteryLifeTime: life,
            BatteryFullLifeTime: 0,
        }
    }

    #[test]
    fn failed_call_is_unavailable() {
        let status = map_status(false, &raw(1, 0, 50, 100));
        assert!(!status.ok);
        assert!(!status.has_battery);
        assert_eq!(status.ac_online, None);
        assert_eq!(status.percent, None);
        assert_eq!(status.life_remaining_seconds, None);
    }

    #[test]
    fn no_battery_flag_and_unknown_bytes_map_to_none() {
        let status = map_status(
            true,
            &raw(0xFF, NO_BATTERY_FLAG, PERCENT_UNKNOWN, UNKNOWN_LIFE_SECONDS),
        );
        assert!(status.ok);
        assert!(!status.has_battery);
        assert_eq!(status.ac_online, None);
        assert_eq!(status.percent, None);
        assert_eq!(status.life_remaining_seconds, None);
    }

    #[test]
    fn online_charging_percent_and_life_are_mapped() {
        let status = map_status(true, &raw(1, CHARGING_FLAG, 87, 4500));
        assert!(status.has_battery);
        assert_eq!(status.ac_online, Some(true));
        assert!(status.charging);
        assert_eq!(status.percent, Some(87));
        assert_eq!(status.life_remaining_seconds, Some(4500.0));
    }
}
