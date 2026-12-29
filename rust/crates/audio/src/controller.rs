// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard runtime controller (port of C# `AudioGuardController`).
//!
//! Owns lifecycle (`Off`/`Watching`/`MutedByFpm`/`Paused`), ownership journal recovery,
//! debounced device events and Audio Guardian coexistence. The feature is inert when `Off`: no
//! timers, no COM and no events. Mute, cap and restore logic live in [`crate::controller_mute`];
//! device-event handling lives in [`crate::controller_device`].

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Duration;

use crate::clock::Clock;
use crate::journal::AudioGuardJournal;
use crate::models::{AudioGuardJournalEntry, AudioGuardState};
use crate::options::{ControllerOptions, Effects};
use crate::timer::TimerScheduler;
use crate::traits::{
    AudioGuardObserver, DeviceListener, DeviceWatcher, EndpointController, GuardianProbe,
    SessionController,
};

#[allow(clippy::struct_excessive_bools)]
pub(crate) struct ControllerInner {
    pub(crate) journal: AudioGuardJournal,
    pub(crate) endpoint_controller: Arc<dyn EndpointController>,
    pub(crate) session_controller: Arc<dyn SessionController>,
    pub(crate) device_watcher: Arc<dyn DeviceWatcher>,
    pub(crate) guardian_probe: Arc<dyn GuardianProbe>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) scheduler: Arc<dyn TimerScheduler>,
    pub(crate) observer: Option<Arc<dyn AudioGuardObserver>>,
    pub(crate) active_entries: Vec<AudioGuardJournalEntry>,
    pub(crate) state: AudioGuardState,
    pub(crate) coexistence_warned: bool,
    pub(crate) meeting_guard_enabled: bool,
    pub(crate) restore_on_reconnect: bool,
    pub(crate) restore_delay_seconds: i32,
    pub(crate) auto_mute_on_disconnect: bool,
    pub(crate) subscribed: bool,
    pub(crate) disposed: bool,
}

pub(crate) struct AudioGuardSubscriber {
    pub(crate) inner: Weak<Mutex<ControllerInner>>,
}

impl DeviceListener for AudioGuardSubscriber {
    fn earphones_disconnected(&self, reason: &str) {
        if let Some(inner) = self.inner.upgrade() {
            crate::controller_device::handle_disconnected(&inner, reason);
        }
    }

    fn earphones_reconnected(&self, reason: &str) {
        if let Some(inner) = self.inner.upgrade() {
            crate::controller_device::handle_reconnected(&inner, reason);
        }
    }
}

/// Audio Guard controller; all methods take `&self` and are safe to share across threads.
pub struct AudioGuardController {
    pub(crate) inner: Arc<Mutex<ControllerInner>>,
    pub(crate) subscriber: Arc<AudioGuardSubscriber>,
}

impl AudioGuardController {
    /// Creates a controller around injected audio backends; no hardware is touched until enabled.
    #[must_use]
    pub fn new(
        journal_path: impl Into<PathBuf>,
        endpoint_controller: Arc<dyn EndpointController>,
        session_controller: Arc<dyn SessionController>,
        device_watcher: Arc<dyn DeviceWatcher>,
        guardian_probe: Arc<dyn GuardianProbe>,
        options: ControllerOptions,
    ) -> Self {
        let journal = AudioGuardJournal::new(journal_path, options.logger);
        let inner = Arc::new(Mutex::new(ControllerInner {
            journal,
            endpoint_controller,
            session_controller,
            device_watcher,
            guardian_probe,
            clock: options.clock,
            scheduler: options.scheduler,
            observer: options.observer,
            active_entries: Vec::new(),
            state: AudioGuardState::Off,
            coexistence_warned: false,
            meeting_guard_enabled: options.meeting_guard_enabled,
            restore_on_reconnect: true,
            restore_delay_seconds: 0,
            auto_mute_on_disconnect: true,
            subscribed: false,
            disposed: false,
        }));
        let subscriber = Arc::new(AudioGuardSubscriber {
            inner: Arc::downgrade(&inner),
        });
        Self { inner, subscriber }
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn state(&self) -> AudioGuardState {
        lock(&self.inner).state
    }

    /// Entries this session owns (mutes/caps currently applied and not yet restored).
    #[must_use]
    pub fn active_entries(&self) -> Vec<AudioGuardJournalEntry> {
        lock(&self.inner).active_entries.clone()
    }

    /// True when the journal file exists but could not be used and is left untouched.
    #[must_use]
    pub fn is_journal_blocked(&self) -> bool {
        lock(&self.inner).journal.is_blocked()
    }

    /// True when a journal from an earlier run still has entries to recover.
    #[must_use]
    pub fn has_pending_recovery(&self) -> bool {
        !lock(&self.inner).journal.entries().is_empty()
    }

    /// Meeting guard setting.
    #[must_use]
    pub fn meeting_guard_enabled(&self) -> bool {
        lock(&self.inner).meeting_guard_enabled
    }

    /// Sets the meeting guard setting.
    pub fn set_meeting_guard_enabled(&self, value: bool) {
        lock(&self.inner).meeting_guard_enabled = value;
    }

    /// Whether reconnecting restores automatically (default true).
    #[must_use]
    pub fn restore_on_reconnect(&self) -> bool {
        lock(&self.inner).restore_on_reconnect
    }

    /// Sets whether reconnecting restores automatically.
    pub fn set_restore_on_reconnect(&self, value: bool) {
        lock(&self.inner).restore_on_reconnect = value;
    }

    /// Seconds to wait before the reconnect restore (clamped to 0..=60).
    #[must_use]
    pub fn restore_delay_seconds(&self) -> i32 {
        lock(&self.inner).restore_delay_seconds
    }

    /// Sets the reconnect restore delay, clamped to 0..=60.
    pub fn set_restore_delay_seconds(&self, value: i32) {
        lock(&self.inner).restore_delay_seconds = value.clamp(0, 60);
    }

    /// Whether a disconnect mutes directly (default true).
    #[must_use]
    pub fn auto_mute_on_disconnect(&self) -> bool {
        lock(&self.inner).auto_mute_on_disconnect
    }

    /// Sets whether a disconnect mutes directly.
    pub fn set_auto_mute_on_disconnect(&self, value: bool) {
        lock(&self.inner).auto_mute_on_disconnect = value;
    }

    /// Startup hook: enables watching when the setting is on, otherwise recovers a crash journal.
    pub fn start_from_settings(&self, enabled: bool) {
        if enabled {
            self.enable();
        } else {
            self.recover_pending();
        }
    }

    /// Enables watching; no-op when disposed or not `Off`.
    pub fn enable(&self) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            if state.disposed || state.state != AudioGuardState::Off {
                return;
            }
            if !state.subscribed {
                state
                    .device_watcher
                    .subscribe(Arc::clone(&self.subscriber) as Arc<dyn DeviceListener>);
                state.subscribed = true;
            }
            state.device_watcher.start();
            state.session_controller.start();
            let mut effects = Effects::default();
            crate::controller_mute::recover_journal_locked(&mut state, &mut effects, |_| true);
            if state.guardian_probe.is_running() {
                warn_once_locked(&mut state, &mut effects);
                state.state = AudioGuardState::Paused;
            } else {
                state.state = AudioGuardState::Watching;
            }
            effects.states.push(state.state);
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }

    /// Disables watching and restores owned mutes/caps; no-op when disposed or already `Off`.
    pub fn disable(&self) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            if state.disposed || state.state == AudioGuardState::Off {
                return;
            }
            let mut effects = Effects::default();
            disable_locked(&mut state, &mut effects);
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }

    /// Crash recovery for a journal left by an earlier run while the feature is off.
    pub fn recover_pending(&self) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            if state.disposed
                || state.state != AudioGuardState::Off
                || state.journal.entries().is_empty()
            {
                return;
            }
            let mut effects = Effects::default();
            crate::controller_restore::restore_with_temporary_session_locked(
                &mut state,
                &mut effects,
            );
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }

    /// Pauses watching; no-op unless currently `Watching` or `MutedByFpm`.
    pub fn pause(&self) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            if state.disposed
                || !matches!(
                    state.state,
                    AudioGuardState::Watching | AudioGuardState::MutedByFpm
                )
            {
                return;
            }
            state.state = AudioGuardState::Paused;
            let mut effects = Effects::default();
            effects.states.push(state.state);
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }

    /// Resumes from `Paused` unless another Audio Guardian is running.
    pub fn resume(&self) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            let mut effects = Effects::default();
            if !state.disposed && state.state == AudioGuardState::Paused {
                if state.guardian_probe.is_running() {
                    warn_once_locked(&mut state, &mut effects);
                } else {
                    state.state = if state.active_entries.is_empty() {
                        AudioGuardState::Watching
                    } else {
                        AudioGuardState::MutedByFpm
                    };
                    effects.states.push(state.state);
                }
            }
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }

    /// Restores owned changes, releases backends and marks the controller disposed (idempotent).
    pub fn dispose(&self) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            if state.disposed {
                return;
            }
            let mut effects = Effects::default();
            if state.state != AudioGuardState::Off {
                disable_locked(&mut state, &mut effects);
            } else if !state.journal.entries().is_empty() {
                crate::controller_restore::restore_with_temporary_session_locked(
                    &mut state,
                    &mut effects,
                );
            }
            state.disposed = true;
            state.device_watcher.dispose();
            state.session_controller.dispose();
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }
}

fn disable_locked(state: &mut ControllerInner, effects: &mut Effects) {
    crate::controller_mute::recover_journal_locked(state, effects, |_| true);
    if state.subscribed {
        state.device_watcher.unsubscribe();
        state.subscribed = false;
    }
    state.device_watcher.stop();
    state.session_controller.stop();
    state.active_entries.clear();
    state.state = AudioGuardState::Off;
    effects.states.push(state.state);
}

pub(crate) fn warn_once_locked(state: &mut ControllerInner, effects: &mut Effects) {
    if state.coexistence_warned {
        return;
    }
    state.coexistence_warned = true;
    effects
        .warnings
        .push("Another audio guard is running".to_owned());
}

pub(crate) fn restore_after_reconnect_locked(
    state: &mut ControllerInner,
    reason: &str,
    effects: &mut Effects,
) {
    crate::controller_mute::recover_journal_locked(state, effects, |_| true);
    if state.state == AudioGuardState::MutedByFpm && state.active_entries.is_empty() {
        state.state = AudioGuardState::Watching;
        effects.states.push(state.state);
    }
    effects
        .events
        .push(format!("Earphones reconnected: {reason}"));
}

pub(crate) fn schedule_delayed_restore(
    inner: &Arc<Mutex<ControllerInner>>,
    scheduler: &Arc<dyn TimerScheduler>,
    delay_seconds: i32,
    reason: &str,
) {
    let seconds = u64::try_from(delay_seconds).unwrap_or(0);
    let weak = Arc::downgrade(inner);
    let reason = reason.to_owned();
    let _ = scheduler.schedule(
        Duration::from_secs(seconds),
        Box::new(move || {
            if let Some(inner) = weak.upgrade() {
                crate::controller_device::restore_after_delay(&inner, &reason);
            }
        }),
    );
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
