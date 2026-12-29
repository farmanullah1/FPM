// SPDX-License-Identifier: GPL-3.0-or-later
//! Test fakes mirroring `app/tests/PCManager.Tests/AudioGuardFakes.cs` (card V10-R4-01).
#![allow(dead_code)]

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use fpm_audio::{
    AudioEndpoint, AudioEndpointState, DeviceListener, DeviceWatcher, EndpointController,
};

pub use super::fakes_extra::{FakeGuardianProbe, RecordingObserver, TestLogger};
pub use super::fakes_session::FakeSessionController;

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Default)]
struct EndpointInner {
    endpoints: BTreeMap<String, AudioEndpointState>,
    get_state_calls: Vec<String>,
    mute_calls: Vec<String>,
    restore_calls: Vec<(String, bool, f32)>,
    set_volume_calls: Vec<(String, f32)>,
    fail_mute: HashSet<String>,
    fail_restore: HashSet<String>,
    fail_set_volume: HashSet<String>,
}

#[derive(Default)]
pub struct FakeEndpointController {
    inner: Mutex<EndpointInner>,
}

impl FakeEndpointController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_endpoint(&self, id: &str, muted: bool, volume_percent: f32) {
        lock(&self.inner).endpoints.insert(
            id.to_owned(),
            AudioEndpointState {
                endpoint_id: id.to_owned(),
                is_muted: muted,
                volume_percent,
            },
        );
    }

    pub fn remove_endpoint(&self, id: &str) {
        lock(&self.inner).endpoints.remove(id);
    }

    pub fn peek(&self, id: &str) -> AudioEndpointState {
        lock(&self.inner)
            .endpoints
            .get(id)
            .unwrap_or_else(|| panic!("missing endpoint {id}"))
            .clone()
    }

    pub fn endpoint_ids(&self) -> Vec<String> {
        lock(&self.inner).endpoints.keys().cloned().collect()
    }

    pub fn set_fail_mute(&self, id: &str, fail: bool) {
        toggle(&mut lock(&self.inner).fail_mute, id, fail);
    }

    pub fn set_fail_restore(&self, id: &str, fail: bool) {
        toggle(&mut lock(&self.inner).fail_restore, id, fail);
    }

    pub fn set_fail_set_volume(&self, id: &str, fail: bool) {
        toggle(&mut lock(&self.inner).fail_set_volume, id, fail);
    }

    pub fn get_state_calls(&self) -> usize {
        lock(&self.inner).get_state_calls.len()
    }

    pub fn mute_calls(&self) -> usize {
        lock(&self.inner).mute_calls.len()
    }

    pub fn restore_calls(&self) -> usize {
        lock(&self.inner).restore_calls.len()
    }

    pub fn set_volume_calls(&self) -> usize {
        lock(&self.inner).set_volume_calls.len()
    }

    /// Mirrors C# `TotalCalls`: set-volume is intentionally excluded.
    pub fn total_calls(&self) -> usize {
        let inner = lock(&self.inner);
        inner.get_state_calls.len() + inner.mute_calls.len() + inner.restore_calls.len()
    }
}

pub(super) fn toggle(set: &mut HashSet<String>, id: &str, fail: bool) {
    if fail {
        set.insert(id.to_owned());
    } else {
        set.remove(id);
    }
}

impl EndpointController for FakeEndpointController {
    fn get_state(&self, endpoint_id: &str) -> Option<AudioEndpointState> {
        let mut inner = lock(&self.inner);
        inner.get_state_calls.push(endpoint_id.to_owned());
        inner.endpoints.get(endpoint_id).cloned()
    }

    fn mute(&self, endpoint_id: &str) -> bool {
        let mut inner = lock(&self.inner);
        inner.mute_calls.push(endpoint_id.to_owned());
        let fail = inner.fail_mute.contains(endpoint_id);
        if fail {
            return false;
        }
        let Some(state) = inner.endpoints.get_mut(endpoint_id) else {
            return false;
        };
        state.is_muted = true;
        true
    }

    fn restore(&self, endpoint_id: &str, was_muted: bool, previous_volume_percent: f32) -> bool {
        let mut inner = lock(&self.inner);
        inner
            .restore_calls
            .push((endpoint_id.to_owned(), was_muted, previous_volume_percent));
        if !inner.endpoints.contains_key(endpoint_id) || inner.fail_restore.contains(endpoint_id) {
            return false;
        }
        inner.endpoints.insert(
            endpoint_id.to_owned(),
            AudioEndpointState {
                endpoint_id: endpoint_id.to_owned(),
                is_muted: was_muted,
                volume_percent: previous_volume_percent,
            },
        );
        true
    }

    fn set_volume(&self, endpoint_id: &str, volume_percent: f32) -> bool {
        let mut inner = lock(&self.inner);
        inner
            .set_volume_calls
            .push((endpoint_id.to_owned(), volume_percent));
        if !inner.endpoints.contains_key(endpoint_id) || inner.fail_set_volume.contains(endpoint_id)
        {
            return false;
        }
        if let Some(state) = inner.endpoints.get_mut(endpoint_id) {
            state.volume_percent = volume_percent;
        }
        true
    }
}

#[derive(Default)]
struct WatcherInner {
    endpoints: Vec<AudioEndpoint>,
    default_playback: Option<String>,
    default_playback_is_bluetooth: bool,
    connected: bool,
    started: bool,
    start_calls: usize,
    stop_calls: usize,
    dispose_calls: usize,
    default_playback_calls: usize,
    listener: Option<Arc<dyn DeviceListener>>,
    extra_listeners: Vec<Arc<dyn DeviceListener>>,
}

#[derive(Default)]
pub struct FakeDeviceWatcher {
    inner: Mutex<WatcherInner>,
}

impl FakeDeviceWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_endpoint(&self, endpoint: AudioEndpoint) {
        lock(&self.inner).endpoints.push(endpoint);
    }

    pub fn set_default_playback(&self, endpoint_id: Option<&str>) {
        lock(&self.inner).default_playback = endpoint_id.map(str::to_owned);
    }

    pub fn set_connected(&self, connected: bool) {
        lock(&self.inner).connected = connected;
    }

    pub fn set_default_playback_is_bluetooth(&self, value: bool) {
        lock(&self.inner).default_playback_is_bluetooth = value;
    }

    fn listeners(&self) -> Vec<Arc<dyn DeviceListener>> {
        let inner = lock(&self.inner);
        let mut listeners = inner.extra_listeners.clone();
        if let Some(listener) = &inner.listener {
            listeners.push(Arc::clone(listener));
        }
        listeners
    }

    pub fn raise_disconnected(&self, reason: &str) {
        for listener in self.listeners() {
            listener.earphones_disconnected(reason);
        }
    }

    pub fn raise_reconnected(&self, reason: &str) {
        for listener in self.listeners() {
            listener.earphones_reconnected(reason);
        }
    }

    pub fn start_calls(&self) -> usize {
        lock(&self.inner).start_calls
    }

    pub fn stop_calls(&self) -> usize {
        lock(&self.inner).stop_calls
    }

    pub fn dispose_calls(&self) -> usize {
        lock(&self.inner).dispose_calls
    }

    pub fn default_playback_calls(&self) -> usize {
        lock(&self.inner).default_playback_calls
    }
}
impl DeviceWatcher for FakeDeviceWatcher {
    fn enumerate_endpoints(&self) -> Vec<AudioEndpoint> {
        lock(&self.inner).endpoints.clone()
    }

    fn default_playback_endpoint_id(&self) -> Option<String> {
        let mut inner = lock(&self.inner);
        inner.default_playback_calls += 1;
        if inner.started {
            inner.default_playback.clone()
        } else {
            None
        }
    }

    fn earphones_connected(&self) -> bool {
        let inner = lock(&self.inner);
        inner.started && inner.connected
    }

    fn default_playback_is_bluetooth(&self) -> bool {
        let inner = lock(&self.inner);
        inner.started && inner.default_playback_is_bluetooth
    }

    fn start(&self) {
        let mut inner = lock(&self.inner);
        inner.start_calls += 1;
        inner.started = true;
    }

    fn stop(&self) {
        let mut inner = lock(&self.inner);
        inner.stop_calls += 1;
        inner.started = false;
    }

    fn subscribe(&self, listener: Arc<dyn DeviceListener>) {
        lock(&self.inner).listener = Some(listener);
    }

    fn add_listener(&self, listener: Arc<dyn DeviceListener>) {
        lock(&self.inner).extra_listeners.push(listener);
    }

    fn unsubscribe(&self) {
        lock(&self.inner).listener = None;
    }

    fn dispose(&self) {
        let mut inner = lock(&self.inner);
        inner.dispose_calls += 1;
        inner.started = false;
        inner.extra_listeners.clear();
    }
}
