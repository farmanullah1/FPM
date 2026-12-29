// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard rule coordinator (port of C# `AudioRuleCoordinator`, card V10-R4-02).
//!
//! Evaluates the declarative audio rules from `fpm-rules` against measured facts and applies
//! only opt-in audio actions. The controller's ownership journal and meeting guard keep the
//! final veto. Events are wired through the same [`DeviceWatcher`] and [`PowerWatcher`] traits;
//! tests and golden replay drive the public event methods directly.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use fpm_rules::{Rule, RuleEngine, RuleOutcome};

use crate::controller::AudioGuardController;
use crate::power::{AudioClock, AudioFactSource, AudioGuardMode, PowerWatcher};
use crate::traits::{DeviceWatcher, EndpointController};

/// Settings the Audio Guard rule coordinator honours; every action stays opt-in.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioRuleOptions {
    /// Whole-system or per-app audio actions.
    pub mode: AudioGuardMode,
    /// Safe speaker cap percent used by the opt-in cap rule.
    pub safe_volume_cap_percent: f32,
    /// Send the media pause key when earphones disconnect.
    pub pause_media_on_disconnect: bool,
    /// Remember and reapply per-device volume across reconnect.
    pub remember_volume_per_device: bool,
    /// App process names muted in per-app mode.
    pub per_app_process_names: Vec<String>,
}

impl Default for AudioRuleOptions {
    fn default() -> Self {
        Self {
            mode: AudioGuardMode::WholeSystem,
            safe_volume_cap_percent: 40.0,
            pause_media_on_disconnect: false,
            remember_volume_per_device: false,
            per_app_process_names: Vec::new(),
        }
    }
}

/// Sends the media pause key when the opt-in "pause media on disconnect" option is on.
pub trait MediaKeySender: Send + Sync {
    /// Sends a single play/pause media key press.
    fn send_play_pause(&self);
}

pub(crate) type NotifyCallback = Arc<dyn Fn(&str) + Send + Sync>;

pub(crate) struct CoordinatorState {
    pub(crate) engine: RuleEngine,
    pub(crate) options: AudioRuleOptions,
    pub(crate) attached: bool,
    pub(crate) disposed: bool,
    pub(crate) observed_earphones_connected: Option<bool>,
    pub(crate) volume_memory: BTreeMap<String, f32>,
    pub(crate) device_listener_installed: bool,
}

pub(crate) struct CoordinatorShared {
    pub(crate) controller: Arc<AudioGuardController>,
    pub(crate) power: Arc<dyn PowerWatcher>,
    pub(crate) devices: Arc<dyn DeviceWatcher>,
    pub(crate) endpoints: Arc<dyn EndpointController>,
    pub(crate) facts: Arc<dyn AudioFactSource>,
    pub(crate) media_keys: Option<Arc<dyn MediaKeySender>>,
    pub(crate) notify: Option<NotifyCallback>,
    pub(crate) clock: Arc<dyn AudioClock>,
    pub(crate) state: Mutex<CoordinatorState>,
}

/// Evaluates audio rules, applies opt-in actions and honours disconnect/volume-memory options.
pub struct AudioRuleCoordinator {
    shared: Arc<CoordinatorShared>,
}

impl AudioRuleCoordinator {
    /// Creates a coordinator around a rule engine and the live audio subsystems.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        engine: RuleEngine,
        controller: Arc<AudioGuardController>,
        power: Arc<dyn PowerWatcher>,
        devices: Arc<dyn DeviceWatcher>,
        endpoints: Arc<dyn EndpointController>,
        facts: Arc<dyn AudioFactSource>,
        options: AudioRuleOptions,
        media_keys: Option<Arc<dyn MediaKeySender>>,
        notify: Option<NotifyCallback>,
        clock: Arc<dyn AudioClock>,
    ) -> Self {
        Self {
            shared: Arc::new(CoordinatorShared {
                controller,
                power,
                devices,
                endpoints,
                facts,
                media_keys,
                notify,
                clock,
                state: Mutex::new(CoordinatorState {
                    engine,
                    options,
                    attached: false,
                    disposed: false,
                    observed_earphones_connected: None,
                    volume_memory: BTreeMap::new(),
                    device_listener_installed: false,
                }),
            }),
        }
    }

    /// Applies saved rule toggles without recreating the coordinator.
    pub fn reload_rules(&self, rules: Vec<Rule>) {
        lock(&self.shared.state).engine = RuleEngine::new(rules);
    }

    /// Current options.
    #[must_use]
    pub fn options(&self) -> AudioRuleOptions {
        lock(&self.shared.state).options.clone()
    }

    /// Replaces options live when the page saves a change.
    pub fn set_options(&self, options: AudioRuleOptions) {
        lock(&self.shared.state).options = options;
    }

    /// Remembered per-device volume values, keyed by endpoint id.
    #[must_use]
    pub fn volume_memory(&self) -> BTreeMap<String, f32> {
        lock(&self.shared.state).volume_memory.clone()
    }

    /// Reacts to power changes and disconnect events while attached; nothing while off.
    pub fn attach(&self) {
        let (should_install, observed) = {
            let mut state = lock(&self.shared.state);
            if state.disposed || state.attached {
                return;
            }
            let should_install = !state.device_listener_installed;
            state.device_listener_installed = should_install;
            state.observed_earphones_connected = Some(self.shared.devices.earphones_connected());
            state.attached = true;
            (should_install, state.observed_earphones_connected)
        };
        let _ = observed;
        if should_install {
            self.shared
                .devices
                .add_listener(Arc::new(DeviceRuleListener {
                    shared: Arc::downgrade(&self.shared),
                }));
        }
        self.shared
            .power
            .set_listener(Some(Arc::new(PowerRuleListener {
                shared: Arc::downgrade(&self.shared),
            })));
        self.shared.controller.set_auto_mute_on_disconnect(false);
    }

    /// Stops reacting to events and restores the controller's direct disconnect mute.
    pub fn detach(&self) {
        {
            let mut state = lock(&self.shared.state);
            if !state.attached {
                return;
            }
            state.attached = false;
            state.observed_earphones_connected = None;
        }
        self.shared.power.set_listener(None);
        self.shared.controller.set_auto_mute_on_disconnect(true);
    }

    /// Evaluates every rule now and applies fired opt-in audio actions.
    #[must_use]
    pub fn evaluate_now(&self) -> Vec<RuleOutcome> {
        self.shared.evaluate_now()
    }

    /// "Test now": evaluates one rule without applying an action or consuming cooldown.
    #[must_use]
    pub fn test_now(&self, rule_id: &str) -> Option<RuleOutcome> {
        self.shared.test_now(rule_id)
    }

    /// Power watcher callback; evaluates rules while attached.
    pub fn on_power_changed(&self, reason: &str) {
        self.shared.on_power_changed(reason);
    }

    /// Earphone disconnect callback: volume memory, optional media pause, then evaluate.
    pub fn on_earphones_disconnected(&self, reason: &str) {
        self.shared.on_earphones_disconnected(reason);
    }

    /// Earphone reconnect callback: restore remembered volume, then evaluate.
    pub fn on_earphones_reconnected(&self, reason: &str) {
        self.shared.on_earphones_reconnected(reason);
    }

    /// Detaches and marks the coordinator disposed (idempotent).
    pub fn dispose(&self) {
        {
            let mut state = lock(&self.shared.state);
            if state.disposed {
                return;
            }
            state.disposed = true;
        }
        self.detach();
    }
}

pub(crate) struct DeviceRuleListener {
    pub(crate) shared: Weak<CoordinatorShared>,
}

pub(crate) struct PowerRuleListener {
    pub(crate) shared: Weak<CoordinatorShared>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
