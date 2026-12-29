// SPDX-License-Identifier: GPL-3.0-or-later
//! Power, quiet-hours and fact-source logic (card V10-R4-02).
//!
//! Ports the pure parts of C# `PCManager.Core.Audio` (`AudioGuardMode`, `AudioQuietHours`,
//! `AudioBatteryReading`, `AudioFacts`) and `PCManager.Services.Audio` (`BatteryReader`,
//! `AudioGuardFactSource`, `IPowerWatcher` snapshot). Every OS or COM call sits behind a trait;
//! production implementations live in `fpm-win` and tests use fakes.

use std::collections::BTreeSet;
use std::sync::{Arc, RwLock};

use fpm_rules::AudioFacts;

use crate::battery::EarphoneBatteryReader;
use crate::traits::{DeviceWatcher, SessionController};

/// Whether Audio Guard acts on the default speaker or on individual apps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioGuardMode {
    /// Act on the default playback device.
    #[default]
    WholeSystem,
    /// Act on the configured app process names.
    PerApp,
}

impl AudioGuardMode {
    /// C# enum member name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WholeSystem => "WholeSystem",
            Self::PerApp => "PerApp",
        }
    }
}

/// Power facts the Audio Guard rules read. `None` means Windows did not report the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PowerSnapshot {
    /// Battery percentage, or `None` when not reported.
    pub battery_percent: Option<i32>,
    /// Whether the PC is charging, or `None` when not reported.
    pub charging: Option<bool>,
    /// The PC battery saver is active.
    pub battery_saver_active: bool,
    /// The laptop lid is closed.
    pub lid_closed: bool,
    /// The Windows session is locked.
    pub session_locked: bool,
}

/// Local weekday (0 = Sunday) and minute of day used by quiet hours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LocalMoment {
    /// Day of week matching .NET `DayOfWeek`: Sunday = 0 through Saturday = 6.
    pub weekday: u8,
    /// Minutes since local midnight (`0..=1439`).
    pub minutes_of_day: u16,
}

/// Time source for rule cooldowns and quiet hours.
pub trait AudioClock: Send + Sync {
    /// Current instant as Unix seconds for rule hold and cooldown compares.
    fn now_seconds(&self) -> f64;
    /// Current local weekday and minute of day.
    fn local_moment(&self) -> LocalMoment;
}

/// Weekly quiet-hours schedule; overnight ranges anchor to the day they start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioQuietHours {
    /// Schedule enabled.
    pub enabled: bool,
    /// Start minute after midnight (`0..=1439`).
    pub start_minutes: u16,
    /// End minute after midnight (`0..=1439`).
    pub end_minutes: u16,
    /// Selected weekdays (0 = Sunday through 6 = Saturday).
    pub days: BTreeSet<u8>,
}

impl Default for AudioQuietHours {
    fn default() -> Self {
        Self {
            enabled: false,
            start_minutes: 22 * 60,
            end_minutes: 7 * 60,
            days: BTreeSet::new(),
        }
    }
}

impl AudioQuietHours {
    /// Disabled schedule with the C# defaults (`22:00` to `07:00`, no days).
    #[must_use]
    pub fn disabled() -> Self {
        Self::default()
    }

    /// Creates a schedule, keeping only weekdays `0..=6`.
    #[must_use]
    pub fn new(enabled: bool, start_minutes: u16, end_minutes: u16, days: &[i32]) -> Self {
        Self {
            enabled,
            start_minutes,
            end_minutes,
            days: days
                .iter()
                .filter(|day| (0..=6).contains(*day))
                .map(|day| u8::try_from(*day).unwrap_or(0))
                .collect(),
        }
    }

    /// True when the schedule covers the given local moment.
    #[must_use]
    pub fn is_active(&self, moment: LocalMoment) -> bool {
        if !self.enabled || self.days.is_empty() {
            return false;
        }
        let today = moment.weekday % 7;
        let time = moment.minutes_of_day;
        if self.start_minutes == self.end_minutes {
            return self.days.contains(&today);
        }
        if self.start_minutes < self.end_minutes {
            return self.days.contains(&today)
                && time >= self.start_minutes
                && time < self.end_minutes;
        }
        if time >= self.start_minutes {
            return self.days.contains(&today);
        }
        if time < self.end_minutes {
            let yesterday = (today + 6) % 7;
            return self.days.contains(&yesterday);
        }
        false
    }
}

/// Read-only power/session watcher behind a trait; inert until started.
pub trait PowerWatcher: Send + Sync {
    /// True while the watcher is running.
    fn is_running(&self) -> bool;
    /// Reads the current battery and power/session state.
    fn read(&self) -> PowerSnapshot;
    /// Starts watching (no-op until called).
    fn start(&self);
    /// Stops watching and releases notifications.
    fn stop(&self);
    /// Receives change notifications; replaces any previous listener.
    fn set_listener(&self, listener: Option<Arc<dyn PowerListener>>);
}

/// Receives power and session changes from a [`PowerWatcher`].
pub trait PowerListener: Send + Sync {
    /// Called after a power or session change, with the reason for the log.
    fn power_changed(&self, reason: &str);
}

/// Supplies the Audio Guard facts the central rule engine reads.
pub trait AudioFactSource: Send + Sync {
    /// One reading pass; `None` means the source is unavailable.
    fn get_facts(&self) -> Option<AudioFacts>;
}

/// Builds the Audio Guard fact reading from live watchers, battery, power and quiet hours.
pub struct AudioGuardFactSource {
    devices: Arc<dyn DeviceWatcher>,
    sessions: Arc<dyn SessionController>,
    battery: Arc<dyn EarphoneBatteryReader>,
    power: Arc<dyn PowerWatcher>,
    quiet_hours: RwLock<AudioQuietHours>,
    clock: Arc<dyn AudioClock>,
}

impl AudioGuardFactSource {
    /// Creates a fact source over the live subsystems.
    pub fn new(
        devices: Arc<dyn DeviceWatcher>,
        sessions: Arc<dyn SessionController>,
        battery: Arc<dyn EarphoneBatteryReader>,
        power: Arc<dyn PowerWatcher>,
        quiet_hours: AudioQuietHours,
        clock: Arc<dyn AudioClock>,
    ) -> Self {
        Self {
            devices,
            sessions,
            battery,
            power,
            quiet_hours: RwLock::new(quiet_hours),
            clock,
        }
    }

    /// Replaces the live quiet-hours schedule when settings change.
    pub fn set_quiet_hours(&self, quiet_hours: AudioQuietHours) {
        if let Ok(mut guard) = self.quiet_hours.write() {
            *guard = quiet_hours;
        }
    }

    fn quiet_hours_active(&self) -> bool {
        let moment = self.clock.local_moment();
        let quiet = self
            .quiet_hours
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        quiet.is_active(moment)
    }
}

impl AudioFactSource for AudioGuardFactSource {
    fn get_facts(&self) -> Option<AudioFacts> {
        let battery = self.battery.read();
        let battery_percent = if battery.available {
            battery.overall_percent.or_else(|| {
                minimum(&[
                    battery.left_percent,
                    battery.right_percent,
                    battery.case_percent,
                ])
            })
        } else {
            None
        };
        let endpoints = self.devices.enumerate_endpoints();
        let capture_count = self
            .sessions
            .enumerate_sessions()
            .into_iter()
            .filter(|session| session.has_active_capture)
            .count();
        let power = self.power.read();
        Some(AudioFacts {
            endpoint_count: i32::try_from(endpoints.len()).ok(),
            default_playback_is_bluetooth: Some(self.devices.default_playback_is_bluetooth()),
            earphones_connected: Some(self.devices.earphones_connected()),
            earphone_battery_percent: battery_percent,
            earphone_charging: if battery.available {
                battery.charging
            } else {
                None
            },
            battery_saver_active: Some(power.battery_saver_active),
            lid_closed: Some(power.lid_closed),
            session_locked: Some(power.session_locked),
            capture_session_count: i32::try_from(capture_count).ok(),
            quiet_hours_active: self.quiet_hours_active(),
        })
    }
}

fn minimum(values: &[Option<i32>]) -> Option<i32> {
    values.iter().flatten().copied().min()
}
