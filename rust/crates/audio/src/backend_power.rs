// SPDX-License-Identifier: GPL-3.0-or-later
//! Production Windows backends for Audio Guard power, battery and media keys (card V10-R4-02).

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::battery::{BluetoothBatteryDevice, BluetoothBatteryDeviceSource};
use crate::power::{AudioClock, LocalMoment, PowerListener, PowerSnapshot, PowerWatcher};
use crate::rules::MediaKeySender;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Power watcher backed by `RegisterPowerSettingNotification` and WTS session notifications.
pub struct WindowsPowerWatcher {
    notifications: Mutex<Option<fpm_win::PowerNotifications>>,
    listener: Arc<Mutex<Option<Arc<dyn PowerListener>>>>,
}

impl Default for WindowsPowerWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsPowerWatcher {
    /// Creates an inert watcher; nothing starts until [`PowerWatcher::start`] is called.
    #[must_use]
    pub fn new() -> Self {
        Self {
            notifications: Mutex::new(None),
            listener: Arc::new(Mutex::new(None)),
        }
    }
}

impl PowerWatcher for WindowsPowerWatcher {
    fn is_running(&self) -> bool {
        lock(&self.notifications)
            .as_ref()
            .is_some_and(fpm_win::PowerNotifications::is_running)
    }

    fn read(&self) -> PowerSnapshot {
        let status = fpm_win::power_status();
        let has_battery = status.ok
            && status.has_battery
            && status
                .percent
                .is_some_and(|percent| (0..=100).contains(&percent));
        let (percent, charging) = if has_battery {
            (status.percent, Some(status.charging))
        } else {
            (None, None)
        };
        let status_saver = fpm_win::system_battery_saver_active();
        let notifications = lock(&self.notifications);
        let (saver, lid, locked) =
            notifications
                .as_ref()
                .map_or((status_saver, false, false), |notifications| {
                    (
                        notifications.battery_saver_active() || status_saver,
                        notifications.lid_closed(),
                        notifications.session_locked(),
                    )
                });
        PowerSnapshot {
            battery_percent: percent,
            charging,
            battery_saver_active: saver,
            lid_closed: lid,
            session_locked: locked,
        }
    }

    fn start(&self) {
        let mut guard = lock(&self.notifications);
        if guard.is_some() {
            return;
        }
        let listener = Arc::clone(&self.listener);
        let callback: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(move |reason: &str| {
            let current = lock(&listener).clone();
            if let Some(current) = current {
                current.power_changed(reason);
            }
        });
        *guard = fpm_win::PowerNotifications::start(callback);
    }

    fn stop(&self) {
        if let Some(notifications) = lock(&self.notifications).take() {
            notifications.stop();
        }
    }

    fn set_listener(&self, listener: Option<Arc<dyn PowerListener>>) {
        *lock(&self.listener) = listener;
    }
}

impl Drop for WindowsPowerWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Bluetooth battery device source backed by read-only cfgmgr32 queries.
#[derive(Debug, Default)]
pub struct WindowsBatteryDeviceSource;

impl BluetoothBatteryDeviceSource for WindowsBatteryDeviceSource {
    fn enumerate(&self) -> Option<Vec<BluetoothBatteryDevice>> {
        Some(
            fpm_win::bluetooth_battery_devices()
                .into_iter()
                .map(|device| BluetoothBatteryDevice {
                    device_id: device.device_id,
                    name: Some(device.name).filter(|name| !name.trim().is_empty()),
                    percent: device.percent,
                    status: device.status,
                })
                .collect(),
        )
    }
}

/// Time source for rule cooldowns and quiet hours using the system clock.
#[derive(Debug, Default)]
pub struct SystemAudioClock;

impl AudioClock for SystemAudioClock {
    fn now_seconds(&self) -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |duration| duration.as_secs_f64())
    }

    fn local_moment(&self) -> LocalMoment {
        let moment = fpm_win::local_moment();
        LocalMoment {
            weekday: moment.weekday,
            minutes_of_day: moment.minutes_of_day,
        }
    }
}

/// Media key sender backed by the audited `keybd_event` wrapper.
#[derive(Debug, Default)]
pub struct WindowsMediaKeySender;

impl MediaKeySender for WindowsMediaKeySender {
    fn send_play_pause(&self) {
        fpm_win::send_media_play_pause();
    }
}
