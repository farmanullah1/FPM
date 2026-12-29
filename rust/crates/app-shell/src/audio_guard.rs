// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard shell state and commands (card V10-R4-01).
//!
//! Wires the pure `fpm-audio` controller to the audited WASAPI wrappers in `fpm-win` behind the
//! feature gate `protect.audio-guard`. The controller is inert when disabled: no watcher, no
//! COM objects and no events. The page shows measured readings only and says Unavailable with a
//! reason when a reading cannot be made.

use std::sync::{Arc, Mutex, MutexGuard};

use fpm_audio::{
    AudioGuardController, AudioGuardObserver, AudioGuardState as GuardState, AudioLogger,
    ControllerOptions, WindowsDeviceWatcher, WindowsEndpointController, WindowsGuardianProbe,
    WindowsSessionController, journal_path,
};
use fpm_settings::SettingsStore;
use serde_json::{Value, json};

struct ShellLogger;

impl AudioLogger for ShellLogger {
    fn error(&self, _message: &str) {}
}

#[derive(Default)]
struct ShellObserver {
    last_event: Mutex<Option<String>>,
    warning: Mutex<Option<String>>,
}

impl AudioGuardObserver for ShellObserver {
    fn state_changed(&self, _state: GuardState) {}

    fn event_raised(&self, message: &str) {
        *lock(&self.last_event) = Some(message.to_owned());
    }

    fn warning_raised(&self, message: &str) {
        *lock(&self.warning) = Some(message.to_owned());
    }
}

struct Session {
    controller: Arc<AudioGuardController>,
    observer: Arc<ShellObserver>,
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
        let controller = Arc::new(AudioGuardController::new(
            journal_path(&crate::shell::data_dir()),
            Arc::new(WindowsEndpointController),
            Arc::new(WindowsSessionController::default()),
            Arc::new(WindowsDeviceWatcher::new()),
            Arc::new(WindowsGuardianProbe),
            options,
        ));
        Self {
            inner: Mutex::new(Session {
                controller,
                observer,
                started: false,
                enabled: false,
            }),
        }
    }
}

impl AudioGuardState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The Audio Guard state is unavailable. Restart the app.".to_owned())
    }
}

/// Applies the saved `AudioGuardEnabled` setting once at launch and whenever it changes.
fn ensure_sync(session: &mut Session, enabled: bool) {
    if !session.started {
        session.controller.start_from_settings(enabled);
        session.started = true;
        session.enabled = enabled;
        return;
    }
    if session.enabled == enabled {
        return;
    }
    if enabled {
        session.controller.enable();
    } else {
        session.controller.disable();
    }
    session.enabled = enabled;
}

/// Startup hook called from the Tauri setup closure; off by default means no COM is created.
pub fn start_at_launch(state: &tauri::State<'_, AudioGuardState>) {
    let enabled = crate::shell::settings_store()
        .load()
        .settings
        .audio_guard_enabled;
    if let Ok(mut session) = state.lock() {
        ensure_sync(&mut session, enabled);
    }
}

fn state_label(state: GuardState) -> &'static str {
    match state {
        GuardState::Watching => "Watching",
        GuardState::MutedByFpm => "Muted by FPM",
        GuardState::Paused => "Paused",
        GuardState::Off => "Off",
    }
}

fn state_detail(state: GuardState, enabled: bool, warning: bool) -> String {
    if !enabled {
        return "Audio Guard is off. Choose Settings → Features to turn it on.".to_owned();
    }
    if warning {
        return "Another audio guard is running. Audio Guard only watches; it does not change sound."
            .to_owned();
    }
    match state {
        GuardState::Watching => {
            "Watching your audio devices. No sound is changed until a rule acts.".to_owned()
        }
        GuardState::MutedByFpm => {
            "FPM muted your sound and keeps the original state in its journal.".to_owned()
        }
        GuardState::Paused => "Paused. Rules do not run until you resume.".to_owned(),
        GuardState::Off => "Audio Guard is off.".to_owned(),
    }
}

fn journal_text(controller: &AudioGuardController) -> String {
    if controller.is_journal_blocked() {
        return "The audio guard journal exists but could not be used. It was left untouched."
            .to_owned();
    }
    if controller.has_pending_recovery() {
        return "An earlier journal has entries waiting to be restored. Refresh to recover them."
            .to_owned();
    }
    "No pending journal recovery.".to_owned()
}

fn entry_json(entry: &fpm_audio::AudioGuardJournalEntry) -> Value {
    json!({
        "journalId": entry.journal_id,
        "endpointId": entry.endpoint_id,
        "reason": entry.reason,
        "recordedAt": entry.recorded_at,
        "isSession": entry.is_session,
        "wasMuted": entry.was_muted,
        "previousVolumeText": format!("{:.0}%", entry.previous_volume_percent),
        "targetVolumeText": entry.target_volume_percent.map(|value| format!("{value:.0}%")),
    })
}

fn endpoint_json(endpoint: &fpm_audio::AudioEndpoint) -> Value {
    json!({
        "id": endpoint.id,
        "name": endpoint.friendly_name,
        "isPlayback": endpoint.is_playback,
        "isBluetooth": endpoint.is_bluetooth,
        "isDefaultPlayback": endpoint.is_default_playback,
        "isDefaultCapture": endpoint.is_default_capture,
    })
}

fn session_json(session: &fpm_win::AudioSessionInfo) -> Value {
    let name = if session.process_name.trim().is_empty() {
        "Unknown app".to_owned()
    } else {
        session.process_name.clone()
    };
    json!({
        "id": session.id,
        "processName": name,
        "isMuted": session.is_muted,
        "volumeText": format!("{:.0}%", session.volume_percent),
        "hasActiveCapture": session.has_active_capture,
    })
}

fn build_payload(session: &Session, enabled: bool, status: &str) -> String {
    let controller = &session.controller;
    let state = controller.state();
    let active = controller.active_entries();
    let warning = lock(&session.observer.warning).clone();
    let last_event = lock(&session.observer.last_event)
        .clone()
        .unwrap_or_else(|| "No event yet this session.".to_owned());
    let endpoints = if state == GuardState::Off {
        Vec::new()
    } else {
        // DeviceWatcher::enumerate_endpoints is behind the controller; the shell reads the same
        // audited snapshot while watching, and an empty list when Off (no COM).
        fpm_win::audio_endpoints()
            .into_iter()
            .map(|endpoint| fpm_audio::AudioEndpoint {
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
    };
    let default_device = if state == GuardState::Off {
        "Unavailable — Audio Guard is off.".to_owned()
    } else {
        endpoints
            .iter()
            .find(|endpoint| endpoint.is_default_playback)
            .map_or_else(
                || "Unavailable — no default playback device.".to_owned(),
                |endpoint| {
                    let suffix = if endpoint.is_bluetooth {
                        " (Bluetooth)"
                    } else {
                        ""
                    };
                    format!("{}{suffix}", endpoint.friendly_name)
                },
            )
    };
    let connection = if state == GuardState::Off {
        "Unavailable — Audio Guard is off.".to_owned()
    } else if fpm_win::default_playback_is_bluetooth() {
        "Bluetooth earphones connected.".to_owned()
    } else {
        "No Bluetooth earphones connected.".to_owned()
    };
    let sessions = if state == GuardState::Off {
        Vec::new()
    } else {
        fpm_win::audio_render_sessions()
    };
    let can_act = enabled && matches!(state, GuardState::Watching | GuardState::MutedByFpm);
    json!({
        "enabled": enabled,
        "state": state.as_str(),
        "stateText": state_label(state),
        "stateDetail": state_detail(state, enabled, warning.is_some()),
        "warningText": warning.unwrap_or_default(),
        "lastEventText": last_event,
        "defaultDeviceText": default_device,
        "connectionText": connection,
        "journalText": journal_text(controller),
        "journalBlocked": controller.is_journal_blocked(),
        "pendingRecovery": controller.has_pending_recovery(),
        "activeEntries": active.iter().map(entry_json).collect::<Vec<_>>(),
        "endpoints": endpoints.iter().map(endpoint_json).collect::<Vec<_>>(),
        "sessions": sessions.iter().map(session_json).collect::<Vec<_>>(),
        "canAct": can_act,
        "canUndo": !active.is_empty(),
        "isPaused": enabled && state == GuardState::Paused,
        "statusMessage": status,
    })
    .to_string()
}

fn current_settings() -> fpm_settings::AppSettings {
    let store: SettingsStore = crate::shell::settings_store();
    store.load().settings
}

/// Returns the Audio Guard page payload, syncing the controller with the feature setting.
pub fn audio_guard_state(state: &AudioGuardState) -> Result<String, String> {
    let enabled = current_settings().audio_guard_enabled;
    let mut session = state.lock()?;
    ensure_sync(&mut session, enabled);
    Ok(build_payload(&session, enabled, ""))
}

/// Refreshes the Audio Guard readings (same reset, clears the last event warning only on state).
pub fn audio_guard_refresh(state: &AudioGuardState) -> Result<String, String> {
    audio_guard_state(state)
}

/// Pauses watching until Resume or restart.
pub fn audio_guard_pause(state: &AudioGuardState) -> Result<String, String> {
    let enabled = current_settings().audio_guard_enabled;
    let mut session = state.lock()?;
    ensure_sync(&mut session, enabled);
    session.controller.pause();
    let status = if session.controller.state() == GuardState::Paused {
        "Paused until resumed or until FPM restarts.".to_owned()
    } else {
        "Audio Guard is not watching.".to_owned()
    };
    Ok(build_payload(&session, enabled, &status))
}

/// Resumes watching unless another Audio Guardian is running.
pub fn audio_guard_resume(state: &AudioGuardState) -> Result<String, String> {
    let enabled = current_settings().audio_guard_enabled;
    let mut session = state.lock()?;
    ensure_sync(&mut session, enabled);
    session.controller.resume();
    let status = if session.controller.state() == GuardState::Paused {
        "Still paused: another audio guard is running.".to_owned()
    } else {
        "Audio Guard resumed.".to_owned()
    };
    Ok(build_payload(&session, enabled, &status))
}

/// Mutes the default playback endpoint now, after journaling ownership.
pub fn audio_guard_mute_now(state: &AudioGuardState) -> Result<String, String> {
    let enabled = current_settings().audio_guard_enabled;
    let mut session = state.lock()?;
    ensure_sync(&mut session, enabled);
    let status = if enabled
        && matches!(
            session.controller.state(),
            GuardState::Watching | GuardState::MutedByFpm
        ) {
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
    } else {
        "Audio Guard is not watching.".to_owned()
    };
    Ok(build_payload(&session, enabled, &status))
}

/// Restores every change FPM owns.
pub fn audio_guard_restore_all(state: &AudioGuardState) -> Result<String, String> {
    let enabled = current_settings().audio_guard_enabled;
    let mut session = state.lock()?;
    ensure_sync(&mut session, enabled);
    session.controller.restore(None);
    let status = if session.controller.active_entries().is_empty() {
        "No owned changes are left to restore.".to_owned()
    } else {
        "Some owned changes could not be restored yet.".to_owned()
    };
    Ok(build_payload(&session, enabled, &status))
}

/// Restores the most recent owned change.
pub fn audio_guard_undo_last(state: &AudioGuardState) -> Result<String, String> {
    let enabled = current_settings().audio_guard_enabled;
    let mut session = state.lock()?;
    ensure_sync(&mut session, enabled);
    let last = session.controller.active_entries().last().cloned();
    let status = match last {
        Some(entry) => {
            session.controller.restore(Some(&entry.journal_id));
            format!("Undo attempted for: {}", entry.reason)
        }
        None => "Nothing to undo.".to_owned(),
    };
    Ok(build_payload(&session, enabled, &status))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
