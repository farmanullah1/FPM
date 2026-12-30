// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard shell state and commands (cards V10-R4-01, V10-R4-02).
//!
//! Wires the pure `fpm-audio` controller and rule coordinator to the audited WASAPI, power and
//! battery wrappers in `fpm-win` behind the feature gate `protect.audio-guard`. The runtime is
//! inert when disabled: no watcher, no COM objects, no timers and no notifications. The page
//! shows measured readings only and says Unavailable with a reason when a reading cannot be made.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use fpm_audio::{
    AudioFactSource, AudioGuardController, AudioGuardFactSource, AudioGuardObserver,
    AudioGuardState as GuardState, AudioLogger, AudioRuleCoordinator, BatteryReader,
    ControllerOptions, DeviceWatcher, EndpointController, PowerWatcher, SessionController,
    SystemAudioClock, WindowsBatteryDeviceSource, WindowsDeviceWatcher, WindowsEndpointController,
    WindowsGuardianProbe, WindowsMediaKeySender, WindowsPowerWatcher, WindowsSessionController,
    journal_path,
};
use fpm_rules::Rule;
use fpm_settings::{AppSettings, SettingsStore};

pub(crate) use crate::audio_guard_payload::build_payload;
use crate::audio_guard_r403::{
    AutoStartState, HotkeyRuntime, ObserverHooks, PauseState, history_row_json,
};
use crate::audio_guard_rules::{
    engine_for, load_audio_rules, options_from_settings, quiet_hours_from_settings,
};

type AudioNotify = Arc<dyn Fn(&str) + Send + Sync>;

struct ShellLogger;

impl AudioLogger for ShellLogger {
    fn error(&self, _message: &str) {}
}

#[derive(Default)]
pub(crate) struct ShellObserver {
    pub(crate) last_event: Mutex<Option<String>>,
    pub(crate) warning: Mutex<Option<String>>,
    pub(crate) history: Mutex<Vec<crate::audio_guard_r403::HistoryRow>>,
    pub(crate) enabled: AtomicBool,
    pub(crate) last_notified: AtomicU64,
    pub(crate) tray_entries: AtomicUsize,
    pub(crate) hooks: Mutex<Option<ObserverHooks>>,
}

impl ShellObserver {
    pub(crate) fn warning(&self) -> Option<String> {
        lock(&self.warning).clone()
    }

    pub(crate) fn last_event(&self) -> Option<String> {
        lock(&self.last_event).clone()
    }

    pub(crate) fn history_json(&self) -> Vec<serde_json::Value> {
        self.history_rows().iter().map(history_row_json).collect()
    }
}

impl AudioGuardObserver for ShellObserver {
    fn state_changed(&self, state: GuardState) {
        self.on_state_changed(state);
    }

    fn event_raised(&self, message: &str) {
        self.on_event_raised(message);
    }

    fn warning_raised(&self, message: &str) {
        *lock(&self.warning) = Some(message.to_owned());
        self.on_warning_raised(message);
    }
}

pub(crate) struct Session {
    pub(crate) controller: Arc<AudioGuardController>,
    pub(crate) observer: Arc<ShellObserver>,
    pub(crate) coordinator: Arc<AudioRuleCoordinator>,
    pub(crate) facts: Arc<AudioGuardFactSource>,
    pub(crate) power: Arc<dyn PowerWatcher>,
    pub(crate) battery: Arc<BatteryReader>,
    pub(crate) rules: Vec<Rule>,
    pub(crate) rules_warning: Option<String>,
    pub(crate) test_results: HashMap<String, String>,
    pub(crate) pause: PauseState,
    pub(crate) auto_start: AutoStartState,
    pub(crate) hotkey: HotkeyRuntime,
    pub(crate) hotkey_error: Option<String>,
    pub(crate) app: Option<tauri::AppHandle>,
    started: bool,
    enabled: bool,
}

/// Shell state shared by the Audio Guard commands.
pub struct AudioGuardState {
    inner: Mutex<Session>,
}

impl Default for AudioGuardState {
    fn default() -> Self {
        let observer = Arc::new(ShellObserver::default());
        let options = ControllerOptions {
            logger: Some(Arc::new(ShellLogger)),
            observer: Some(Arc::clone(&observer) as Arc<dyn AudioGuardObserver>),
            ..ControllerOptions::default()
        };
        let endpoints: Arc<dyn EndpointController> = Arc::new(WindowsEndpointController);
        let sessions: Arc<dyn SessionController> = Arc::new(WindowsSessionController::default());
        let devices: Arc<dyn DeviceWatcher> = Arc::new(WindowsDeviceWatcher::new());
        let power_concrete = Arc::new(WindowsPowerWatcher::new());
        let power: Arc<dyn PowerWatcher> = power_concrete;
        let clock: Arc<dyn fpm_audio::AudioClock> = Arc::new(SystemAudioClock);
        let battery = Arc::new(BatteryReader::new(Arc::new(WindowsBatteryDeviceSource)));
        let facts = Arc::new(AudioGuardFactSource::new(
            Arc::clone(&devices),
            Arc::clone(&sessions),
            Arc::clone(&battery) as Arc<dyn fpm_audio::EarphoneBatteryReader>,
            Arc::clone(&power),
            fpm_audio::AudioQuietHours::disabled(),
            Arc::clone(&clock),
        ));
        let controller = Arc::new(AudioGuardController::new(
            journal_path(&crate::shell::data_dir()),
            Arc::clone(&endpoints),
            Arc::clone(&sessions),
            Arc::clone(&devices),
            Arc::new(WindowsGuardianProbe),
            options,
        ));
        let (rules, rules_warning) = load_audio_rules();
        let notify_observer = Arc::clone(&observer);
        let notify: Option<AudioNotify> = Some(Arc::new(move |message: &str| {
            notify_observer.event_raised(message);
        }));
        let media_keys: Arc<dyn fpm_audio::MediaKeySender> = Arc::new(WindowsMediaKeySender);
        let coordinator = Arc::new(AudioRuleCoordinator::new(
            engine_for(&rules),
            Arc::clone(&controller),
            Arc::clone(&power),
            Arc::clone(&devices),
            Arc::clone(&endpoints),
            Arc::clone(&facts) as Arc<dyn AudioFactSource>,
            fpm_audio::AudioRuleOptions::default(),
            Some(media_keys),
            notify,
            clock,
        ));
        Self {
            inner: Mutex::new(Session {
                controller,
                observer,
                coordinator,
                facts,
                power,
                battery,
                rules,
                rules_warning,
                test_results: HashMap::new(),
                pause: PauseState::default(),
                auto_start: AutoStartState::default(),
                hotkey: HotkeyRuntime::default(),
                hotkey_error: None,
                app: None,
                started: false,
                enabled: false,
            }),
        }
    }
}

impl AudioGuardState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The Audio Guard state is unavailable. Restart the app.".to_owned())
    }
}

/// Applies saved options, quiet hours, restore settings and the enable gate.
pub(crate) fn apply_settings(session: &mut Session, settings: &AppSettings) {
    session
        .coordinator
        .set_options(options_from_settings(settings));
    session
        .facts
        .set_quiet_hours(quiet_hours_from_settings(settings));
    session
        .controller
        .set_restore_on_reconnect(settings.audio_guard_restore_on_reconnect);
    session
        .controller
        .set_restore_delay_seconds(settings.audio_guard_restore_delay_seconds);
    ensure_sync(session, settings.audio_guard_enabled);
    crate::audio_guard_actions::after_settings(session, settings);
}

fn ensure_sync(session: &mut Session, enabled: bool) {
    session.observer.enabled.store(enabled, Ordering::SeqCst);
    if !session.started {
        session.controller.start_from_settings(enabled);
        session.started = true;
        session.enabled = enabled;
        if enabled {
            session.power.start();
            session.coordinator.attach();
        } else {
            session.coordinator.detach();
        }
        return;
    }
    if session.enabled == enabled {
        return;
    }
    if enabled {
        session.controller.enable();
        session.power.start();
        session.coordinator.attach();
    } else {
        crate::audio_guard_actions::cancel_pause(session);
        session.coordinator.detach();
        session.power.stop();
        session.controller.disable();
    }
    session.enabled = enabled;
}

/// Persists settings and applies them to the live Audio Guard runtime.
pub(crate) fn persist_and_sync(
    session: &mut Session,
    settings: &AppSettings,
) -> Result<(), String> {
    let store: SettingsStore = crate::shell::settings_store();
    store.save(settings).map_err(|error| error.to_string())?;
    apply_settings(session, settings);
    Ok(())
}

/// Startup hook called from the Tauri setup closure; off by default means no COM is created.
pub fn start_at_launch(state: &tauri::State<'_, AudioGuardState>) {
    let settings = current_settings();
    if let Ok(mut session) = state.lock() {
        apply_settings(&mut session, &settings);
    }
}

pub(crate) fn current_settings() -> AppSettings {
    let store: SettingsStore = crate::shell::settings_store();
    store.load().settings
}

/// Returns the Audio Guard page payload, syncing the runtime with persisted settings.
pub fn audio_guard_state(state: &AudioGuardState) -> Result<String, String> {
    let settings = current_settings();
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    Ok(build_payload(&session, settings.audio_guard_enabled, ""))
}

/// Refreshes the Audio Guard readings.
pub fn audio_guard_refresh(state: &AudioGuardState) -> Result<String, String> {
    audio_guard_state(state)
}

/// Pauses watching until Resume or restart.
pub fn audio_guard_pause(state: &AudioGuardState) -> Result<String, String> {
    let settings = current_settings();
    let enabled = settings.audio_guard_enabled;
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    crate::audio_guard_actions::cancel_pause(&mut session);
    session.controller.pause();
    let status = if session.controller.state() == GuardState::Paused {
        session
            .observer
            .record("Event", "Paused until FPM restarts.");
        "Paused until FPM restarts.".to_owned()
    } else {
        "Audio Guard is not watching.".to_owned()
    };
    crate::audio_guard_actions::sync_tray_locked(&session, enabled);
    Ok(build_payload(&session, enabled, &status))
}

/// Resumes watching unless another Audio Guardian is running.
pub fn audio_guard_resume(state: &AudioGuardState) -> Result<String, String> {
    let settings = current_settings();
    let enabled = settings.audio_guard_enabled;
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    crate::audio_guard_actions::cancel_pause(&mut session);
    session.controller.resume();
    let status = if session.controller.state() == GuardState::Paused {
        "Still paused: another audio guard is running.".to_owned()
    } else {
        session.observer.record("Event", "Audio Guard resumed.");
        "Audio Guard resumed.".to_owned()
    };
    crate::audio_guard_actions::sync_tray_locked(&session, enabled);
    Ok(build_payload(&session, enabled, &status))
}

/// Mutes the default playback endpoint (or selected apps in per-app mode) after journaling.
pub fn audio_guard_mute_now(state: &AudioGuardState) -> Result<String, String> {
    let settings = current_settings();
    let enabled = settings.audio_guard_enabled;
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    let status = if enabled
        && matches!(
            session.controller.state(),
            GuardState::Watching | GuardState::MutedByFpm
        ) {
        if settings.audio_guard_mode == 1 && !settings.audio_guard_per_app_processes.is_empty() {
            for process in &settings.audio_guard_per_app_processes {
                let _ = session
                    .controller
                    .mute_app(process, "Muted from Audio Guard page");
            }
            "Muted the selected apps.".to_owned()
        } else {
            match fpm_win::default_playback_endpoint_id() {
                Some(endpoint_id) if !endpoint_id.is_empty() => {
                    if session
                        .controller
                        .mute_speaker("Muted from Audio Guard page", &endpoint_id)
                    {
                        "Muted the default playback device.".to_owned()
                    } else {
                        "The mute was skipped; see the last event for why.".to_owned()
                    }
                }
                _ => "Skipped mute: no default playback device.".to_owned(),
            }
        }
    } else {
        "Audio Guard is not watching.".to_owned()
    };
    crate::audio_guard_actions::sync_tray_locked(&session, enabled);
    Ok(build_payload(&session, enabled, &status))
}

/// Restores every change FPM owns.
pub fn audio_guard_restore_all(state: &AudioGuardState) -> Result<String, String> {
    let settings = current_settings();
    let enabled = settings.audio_guard_enabled;
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    session.controller.restore(None);
    let status = if session.controller.active_entries().is_empty() {
        "No owned changes are left to restore.".to_owned()
    } else {
        "Some owned changes could not be restored yet.".to_owned()
    };
    crate::audio_guard_actions::sync_tray_locked(&session, enabled);
    Ok(build_payload(&session, enabled, &status))
}

/// Restores the most recent owned change.
pub fn audio_guard_undo_last(state: &AudioGuardState) -> Result<String, String> {
    let settings = current_settings();
    let enabled = settings.audio_guard_enabled;
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    let last = session.controller.active_entries().last().cloned();
    let status = match last {
        Some(entry) => {
            session.controller.restore(Some(&entry.journal_id));
            session
                .observer
                .record("Restore", &format!("Undo: {}", entry.reason));
            format!("Undo: {}", entry.reason)
        }
        None => "Nothing to undo.".to_owned(),
    };
    crate::audio_guard_actions::sync_tray_locked(&session, enabled);
    Ok(build_payload(&session, enabled, &status))
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
