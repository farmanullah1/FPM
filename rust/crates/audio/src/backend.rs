// SPDX-License-Identifier: GPL-3.0-or-later
//! Production Windows backends for Audio Guard (card V10-R4-01).
//!
//! The audited WASAPI/COM calls live in `fpm-win`; these adapters implement the trait
//! interfaces used by [`crate::AudioGuardController`]. Nothing here touches hardware until the
//! trait method is called (and the controller only calls them after it is enabled).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use crate::debouncer::{AudioConnectionDebouncer, DebounceObserver};
use crate::guardian::is_guardian_name;
use crate::models::{AudioEndpoint, AudioEndpointState, AudioSession};
use crate::timer::{SystemTimerScheduler, TimerScheduler};
use crate::traits::{
    DeviceListener, DeviceWatcher, EndpointController, GuardianProbe, SessionController,
};

/// Endpoint controller backed by `IAudioEndpointVolume` through `fpm-win`.
#[derive(Debug, Default)]
pub struct WindowsEndpointController;

impl EndpointController for WindowsEndpointController {
    fn get_state(&self, endpoint_id: &str) -> Option<AudioEndpointState> {
        let state = fpm_win::audio_endpoint_state(endpoint_id)?;
        Some(AudioEndpointState {
            endpoint_id: endpoint_id.to_owned(),
            is_muted: state.is_muted,
            volume_percent: state.volume_percent,
        })
    }

    fn mute(&self, endpoint_id: &str) -> bool {
        fpm_win::audio_endpoint_set_mute(endpoint_id, true)
    }

    fn restore(&self, endpoint_id: &str, was_muted: bool, previous_volume_percent: f32) -> bool {
        fpm_win::audio_endpoint_restore(endpoint_id, was_muted, previous_volume_percent)
    }

    fn set_volume(&self, endpoint_id: &str, volume_percent: f32) -> bool {
        fpm_win::audio_endpoint_set_volume(endpoint_id, volume_percent)
    }
}

/// Session controller backed by `IAudioSessionManager2` and `ISimpleAudioVolume`.
#[derive(Debug, Default)]
pub struct WindowsSessionController {
    started: AtomicBool,
}

impl SessionController for WindowsSessionController {
    fn enumerate_sessions(&self) -> Vec<AudioSession> {
        if !self.started.load(Ordering::SeqCst) {
            return Vec::new();
        }
        fpm_win::audio_render_sessions()
            .into_iter()
            .map(|session| AudioSession {
                id: session.id,
                process_id: session.process_id,
                process_name: session.process_name,
                endpoint_id: session.endpoint_id,
                is_muted: session.is_muted,
                volume_percent: session.volume_percent,
                has_active_capture: session.has_active_capture,
            })
            .collect()
    }

    fn mute_session(&self, session_id: &str) -> bool {
        self.started.load(Ordering::SeqCst)
            && fpm_win::audio_session_set_state(session_id, true, None)
    }

    fn restore_session(
        &self,
        session_id: &str,
        was_muted: bool,
        previous_volume_percent: f32,
    ) -> bool {
        self.started.load(Ordering::SeqCst)
            && fpm_win::audio_session_set_state(
                session_id,
                was_muted,
                Some(previous_volume_percent),
            )
    }

    fn start(&self) {
        self.started.store(true, Ordering::SeqCst);
    }

    fn stop(&self) {
        self.started.store(false, Ordering::SeqCst);
    }

    fn dispose(&self) {
        self.stop();
    }
}

struct WatcherState {
    listener: Option<Arc<dyn DeviceListener>>,
    extra_listeners: Vec<Arc<dyn DeviceListener>>,
    started: bool,
    disposed: bool,
    registration: Option<fpm_win::AudioNotifications>,
}

struct WatcherInner {
    state: Mutex<WatcherState>,
    debouncer: AudioConnectionDebouncer,
}

/// Debouncer observer for [`WindowsDeviceWatcher`]; holds a weak reference to avoid a cycle.
struct WatcherDebounce(Weak<WatcherInner>);

impl WatcherDebounce {
    fn listeners(&self) -> Vec<Arc<dyn DeviceListener>> {
        let Some(inner) = self.0.upgrade() else {
            return Vec::new();
        };
        let state = lock(&inner.state);
        let mut listeners = state.extra_listeners.clone();
        if let Some(listener) = &state.listener {
            listeners.push(Arc::clone(listener));
        }
        listeners
    }
}

impl DebounceObserver for WatcherDebounce {
    fn disconnected(&self) {
        for listener in self.listeners() {
            listener.earphones_disconnected("Earphones disconnected");
        }
    }

    fn reconnected(&self) {
        for listener in self.listeners() {
            listener.earphones_reconnected("Earphones reconnected");
        }
    }
}

/// Device watcher backed by `IMMNotificationClient` notifications and WASAPI enumeration.
pub struct WindowsDeviceWatcher {
    inner: Arc<WatcherInner>,
}

impl Default for WindowsDeviceWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsDeviceWatcher {
    /// Creates a watcher that is inert until [`DeviceWatcher::start`] is called.
    #[must_use]
    pub fn new() -> Self {
        let scheduler: Arc<dyn TimerScheduler> = Arc::new(SystemTimerScheduler);
        let inner = Arc::new(WatcherInner {
            state: Mutex::new(WatcherState {
                listener: None,
                extra_listeners: Vec::new(),
                started: false,
                disposed: false,
                registration: None,
            }),
            debouncer: AudioConnectionDebouncer::with_default_delay(scheduler),
        });
        inner
            .debouncer
            .set_observer(Arc::new(WatcherDebounce(Arc::downgrade(&inner))));
        Self { inner }
    }
}

fn earphones_connected_query() -> bool {
    fpm_win::audio_endpoints()
        .iter()
        .any(|endpoint| endpoint.is_playback && endpoint.is_bluetooth)
}

impl DeviceWatcher for WindowsDeviceWatcher {
    fn enumerate_endpoints(&self) -> Vec<AudioEndpoint> {
        let state = lock(&self.inner.state);
        if !state.started {
            return Vec::new();
        }
        drop(state);
        fpm_win::audio_endpoints()
            .into_iter()
            .map(|endpoint| AudioEndpoint {
                id: endpoint.id,
                friendly_name: endpoint
                    .friendly_name
                    .unwrap_or_else(|| "Unavailable".to_owned()),
                is_playback: endpoint.is_playback,
                is_bluetooth: endpoint.is_bluetooth,
                is_default_playback: endpoint.is_default_playback,
                is_default_capture: endpoint.is_default_capture,
            })
            .collect()
    }

    fn default_playback_endpoint_id(&self) -> Option<String> {
        if !lock(&self.inner.state).started {
            return None;
        }
        fpm_win::default_playback_endpoint_id()
    }

    fn earphones_connected(&self) -> bool {
        if !lock(&self.inner.state).started {
            return false;
        }
        earphones_connected_query()
    }

    fn default_playback_is_bluetooth(&self) -> bool {
        if !lock(&self.inner.state).started {
            return false;
        }
        fpm_win::default_playback_is_bluetooth()
    }

    fn start(&self) {
        let mut state = lock(&self.inner.state);
        if state.disposed || state.started {
            return;
        }
        let weak = Arc::downgrade(&self.inner);
        let callback = move || {
            if let Some(inner) = weak.upgrade() {
                let connected = earphones_connected_query();
                inner.debouncer.report(connected);
            }
        };
        let Some(registration) = fpm_win::AudioNotifications::start(callback) else {
            return;
        };
        state.registration = Some(registration);
        state.started = true;
        self.inner
            .debouncer
            .set_initial(earphones_connected_query());
    }

    fn stop(&self) {
        let registration = {
            let mut state = lock(&self.inner.state);
            if !state.started {
                return;
            }
            state.started = false;
            state.registration.take()
        };
        self.inner.debouncer.stop();
        if let Some(registration) = registration {
            registration.stop();
        }
    }

    fn subscribe(&self, listener: Arc<dyn DeviceListener>) {
        lock(&self.inner.state).listener = Some(listener);
    }

    fn add_listener(&self, listener: Arc<dyn DeviceListener>) {
        lock(&self.inner.state).extra_listeners.push(listener);
    }

    fn unsubscribe(&self) {
        lock(&self.inner.state).listener = None;
    }

    fn dispose(&self) {
        let registration = {
            let mut state = lock(&self.inner.state);
            state.disposed = true;
            state.listener = None;
            state.extra_listeners.clear();
            state.started = false;
            state.registration.take()
        };
        self.inner.debouncer.dispose();
        if let Some(registration) = registration {
            registration.stop();
        }
    }
}

/// Coexistence probe backed by a read-only process snapshot.
#[derive(Debug, Default)]
pub struct WindowsGuardianProbe;

impl GuardianProbe for WindowsGuardianProbe {
    fn is_running(&self) -> bool {
        fpm_win::process_snapshot()
            .is_ok_and(|entries| entries.iter().any(|entry| is_guardian_name(&entry.name)))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
