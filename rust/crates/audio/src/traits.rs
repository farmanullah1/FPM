// SPDX-License-Identifier: GPL-3.0-or-later
//! Backend interfaces for the Audio Guard controller (card V10-R4-01).
//!
//! Every COM or hardware call sits behind these traits so the controller is pure logic and tests
//! use fakes without audio hardware. The production implementations live in `fpm-win`.

use crate::models::{AudioEndpoint, AudioEndpointState, AudioGuardState, AudioSession};

/// Minimal error sink for journal failures (mirrors the C# `IAppLogger.Error` usage).
pub trait AudioLogger: Send + Sync {
    /// Records one error message.
    fn error(&self, message: &str);
}

/// Endpoint audio controller (C# `IEndpointController` / `IAudioEndpointVolume`).
pub trait EndpointController: Send + Sync {
    /// Current endpoint mute and volume state, or `None` when the endpoint is unavailable.
    fn get_state(&self, endpoint_id: &str) -> Option<AudioEndpointState>;
    /// Mutes the endpoint; false when the endpoint is gone or the call fails.
    fn mute(&self, endpoint_id: &str) -> bool;
    /// Restores mute and volume without touching any other endpoint.
    fn restore(&self, endpoint_id: &str, was_muted: bool, previous_volume_percent: f32) -> bool;
    /// Sets the volume without touching mute state (used by the safe-volume cap).
    fn set_volume(&self, endpoint_id: &str, volume_percent: f32) -> bool;
}

/// Per-app session audio controller (C# `ISessionController`).
pub trait SessionController: Send + Sync {
    /// Enumerates current render sessions; empty while stopped.
    fn enumerate_sessions(&self) -> Vec<AudioSession>;
    /// Mutes one render session by its session instance id.
    fn mute_session(&self, session_id: &str) -> bool;
    /// Restores mute and volume for one session by its session instance id.
    fn restore_session(
        &self,
        session_id: &str,
        was_muted: bool,
        previous_volume_percent: f32,
    ) -> bool;
    /// Starts session enumeration capability.
    fn start(&self);
    /// Stops session enumeration; enumeration returns empty afterwards.
    fn stop(&self);
    /// Releases any resources; the controller is not reused afterwards.
    fn dispose(&self);
}

/// Receives debounced earphone connection events from a [`DeviceWatcher`].
pub trait DeviceListener: Send + Sync {
    /// Fired after the debounce when Bluetooth earphones stay disconnected.
    fn earphones_disconnected(&self, reason: &str);
    /// Fired after the debounce when Bluetooth earphones stay reconnected.
    fn earphones_reconnected(&self, reason: &str);
}

/// Device watcher (C# `IDeviceWatcher`): Bluetooth connect/disconnect with debounce and endpoint
/// enumeration. Rust adds explicit subscribe/unsubscribe in place of C# events.
pub trait DeviceWatcher: Send + Sync {
    /// Active endpoints known to the watcher.
    fn enumerate_endpoints(&self) -> Vec<AudioEndpoint>;
    /// Default playback endpoint id, or `None` when unavailable.
    fn default_playback_endpoint_id(&self) -> Option<String>;
    /// True when Bluetooth earphones are currently connected.
    fn earphones_connected(&self) -> bool;
    /// True when the default playback endpoint is Bluetooth.
    fn default_playback_is_bluetooth(&self) -> bool;
    /// Starts watching (inert until started).
    fn start(&self);
    /// Stops watching and cancels pending debounce.
    fn stop(&self);
    /// Registers the one listener that receives debounced events.
    fn subscribe(&self, listener: std::sync::Arc<dyn DeviceListener>);
    /// Adds a listener beside the controller subscriber (used by the rule coordinator).
    fn add_listener(&self, listener: std::sync::Arc<dyn DeviceListener>) {
        self.subscribe(listener);
    }
    /// Removes the listener registered with [`DeviceWatcher::subscribe`].
    fn unsubscribe(&self);
    /// Releases resources.
    fn dispose(&self);
}

/// Read-only coexistence probe for the owner's separate Audio Guardian app.
pub trait GuardianProbe: Send + Sync {
    /// True when an Audio Guardian process is running.
    fn is_running(&self) -> bool;
}

/// Receives controller effects outside the controller lock, in flush order.
pub trait AudioGuardObserver: Send + Sync {
    /// A state transition completed.
    fn state_changed(&self, state: AudioGuardState);
    /// A user-visible event message was raised.
    fn event_raised(&self, message: &str);
    /// A warning message was raised.
    fn warning_raised(&self, message: &str);
}
