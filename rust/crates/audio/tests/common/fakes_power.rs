// SPDX-License-Identifier: GPL-3.0-or-later
//! Power, battery, clock and media-key fakes for the V10-R4-02 golden replay.
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use fpm_audio::{
    AudioBatteryReading, AudioClock, BluetoothBatteryDevice, BluetoothBatteryDeviceSource,
    EarphoneBatteryReader, LocalMoment, MediaKeySender, PowerListener, PowerSnapshot, PowerWatcher,
};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Default)]
pub struct FakeBatterySource {
    devices: Mutex<Vec<BluetoothBatteryDevice>>,
    fail: Mutex<bool>,
}

impl FakeBatterySource {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&self, device: BluetoothBatteryDevice) {
        lock(&self.devices).push(device);
    }

    pub fn set_fail(&self, fail: bool) {
        *lock(&self.fail) = fail;
    }
}

impl BluetoothBatteryDeviceSource for FakeBatterySource {
    fn enumerate(&self) -> Option<Vec<BluetoothBatteryDevice>> {
        if *lock(&self.fail) {
            None
        } else {
            Some(lock(&self.devices).clone())
        }
    }
}

pub struct FakeBatteryReader {
    reading: Mutex<AudioBatteryReading>,
}

impl FakeBatteryReader {
    pub fn new(reading: AudioBatteryReading) -> Self {
        Self {
            reading: Mutex::new(reading),
        }
    }

    pub fn unavailable() -> Self {
        Self::new(AudioBatteryReading::unavailable(
            fpm_audio::NOT_REPORTED_REASON,
        ))
    }
}

impl EarphoneBatteryReader for FakeBatteryReader {
    fn read(&self) -> AudioBatteryReading {
        lock(&self.reading).clone()
    }
}

struct PowerInner {
    snapshot: PowerSnapshot,
    running: bool,
    listener: Option<Arc<dyn PowerListener>>,
}

pub struct FakePowerWatcher {
    inner: Mutex<PowerInner>,
}

impl FakePowerWatcher {
    pub fn new(snapshot: PowerSnapshot) -> Self {
        Self {
            inner: Mutex::new(PowerInner {
                snapshot,
                running: false,
                listener: None,
            }),
        }
    }

    pub fn raise(&self, reason: &str, snapshot: Option<PowerSnapshot>) {
        let listener = {
            let mut inner = lock(&self.inner);
            if let Some(snapshot) = snapshot {
                inner.snapshot = snapshot;
            }
            inner.listener.clone()
        };
        if let Some(listener) = listener {
            listener.power_changed(reason);
        }
    }
}

impl PowerWatcher for FakePowerWatcher {
    fn is_running(&self) -> bool {
        lock(&self.inner).running
    }

    fn read(&self) -> PowerSnapshot {
        lock(&self.inner).snapshot
    }

    fn start(&self) {
        lock(&self.inner).running = true;
    }

    fn stop(&self) {
        lock(&self.inner).running = false;
    }

    fn set_listener(&self, listener: Option<Arc<dyn PowerListener>>) {
        lock(&self.inner).listener = listener;
    }
}

pub struct FakeAudioClock {
    pub seconds: f64,
    pub moment: LocalMoment,
}

impl FakeAudioClock {
    pub fn new(seconds: f64, weekday: u8, minutes_of_day: u16) -> Self {
        Self {
            seconds,
            moment: LocalMoment {
                weekday,
                minutes_of_day,
            },
        }
    }
}

impl AudioClock for FakeAudioClock {
    fn now_seconds(&self) -> f64 {
        self.seconds
    }

    fn local_moment(&self) -> LocalMoment {
        self.moment
    }
}

#[derive(Default)]
pub struct FakeMediaKeySender {
    calls: AtomicUsize,
}

impl FakeMediaKeySender {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl MediaKeySender for FakeMediaKeySender {
    fn send_play_pause(&self) {
        self.calls.fetch_add(1, Ordering::SeqCst);
    }
}
