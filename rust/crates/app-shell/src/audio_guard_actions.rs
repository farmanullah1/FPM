// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard runtime actions for card V10-R4-03: timed pause, sign-in sync, hotkey
//! registration, tray actions and page commands.

use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use fpm_audio::{AudioGuardState as GuardState, RunValueStore, sync_auto_start, validate_hotkey};
use fpm_settings::AppSettings;
use tauri::{AppHandle, Emitter, Manager};

use crate::audio_guard::{AudioGuardState, Session, apply_settings, current_settings};
use crate::audio_guard_r403::HotkeyState;

/// Portable mode blocks sign-in registration, matching C# `PortableModeService`.
pub(crate) const PORTABLE_BLOCKED_REASON: &str = "Portable mode leaves the registry alone, so \
Start with Windows is unavailable. Create a shortcut in your Startup folder instead.";

/// Production HKCU Run store backed by the audited `fpm-win` helpers.
struct ShellRunStore;

impl RunValueStore for ShellRunStore {
    fn get(&self, name: &str) -> Option<String> {
        fpm_win::run_value_get(name)
    }

    fn set(&self, name: &str, value: &str) -> bool {
        fpm_win::run_value_set(name, value)
    }

    fn delete(&self, name: &str) -> bool {
        fpm_win::run_value_delete(name)
    }
}

pub(crate) fn is_portable_mode() -> bool {
    let argument = std::env::args().any(|arg| arg.eq_ignore_ascii_case("--portable"));
    if argument {
        return true;
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("portable.flag")))
        .is_some_and(|flag| flag.is_file())
}

fn executable_path() -> Option<String> {
    std::env::current_exe()
        .ok()
        .map(|path| path.to_string_lossy().into_owned())
}

/// Cancels any pending timed pause; the next timer wake sees a new generation and exits.
pub(crate) fn cancel_pause(session: &mut Session) {
    session.pause.generation = session.pause.generation.wrapping_add(1);
    session.pause.until = None;
}

/// Pauses watching for `duration` and schedules an automatic resume.
pub(crate) fn pause_for(session: &mut Session, duration: Duration) {
    cancel_pause(session);
    session.controller.pause();
    session.pause.until = Some(SystemTime::now() + duration);
    let generation = session.pause.generation;
    let Some(app) = session.app.clone() else {
        return;
    };
    thread::spawn(move || {
        thread::sleep(duration);
        let state = app.state::<AudioGuardState>();
        let Ok(mut session) = state.lock() else {
            return;
        };
        if session.pause.generation != generation || session.pause.until.is_none() {
            return;
        }
        session.pause.until = None;
        if session.controller.state() == GuardState::Paused {
            session.controller.resume();
        }
        let settings = current_settings();
        sync_tray_locked(&session, settings.audio_guard_enabled);
        session.observer.emit_changed();
    });
}

/// Applies saved options and then keeps tray, hotkey and sign-in state in sync.
pub(crate) fn after_settings(session: &mut Session, settings: &AppSettings) {
    sync_auto_start_state(session, settings);
    sync_hotkey(session, settings);
    sync_tray_locked(session, settings.audio_guard_enabled);
}

/// Keeps the tray icon in sync with the current state and owned entry count.
pub(crate) fn sync_tray_locked(session: &Session, enabled: bool) {
    if session.app.is_none() {
        return;
    }
    session.observer.sync_tray(
        enabled,
        session.controller.state(),
        session.controller.active_entries().len(),
    );
}

fn sync_auto_start_state(session: &mut Session, settings: &AppSettings) {
    if session.app.is_none() {
        return;
    }
    let want = settings.audio_guard_enabled && settings.audio_guard_auto_start;
    if session.auto_start.last_want == Some(want) {
        return;
    }
    if !want && !session.auto_start.applied {
        session.auto_start.last_want = Some(false);
        return;
    }
    let outcome = sync_auto_start(
        &ShellRunStore,
        is_portable_mode(),
        PORTABLE_BLOCKED_REASON,
        executable_path().as_deref(),
        want,
    );
    session.auto_start.error = (!outcome.success).then_some(outcome.message);
    if outcome.success {
        session.auto_start.applied = want;
    }
    session.auto_start.last_want = Some(want);
}

/// Status line for the sign-in option, matching the C# `ViewModel`.
pub(crate) fn auto_start_status_text(session: &Session, settings: &AppSettings) -> String {
    if let Some(error) = &session.auto_start.error {
        return error.clone();
    }
    if settings.audio_guard_auto_start {
        "On. FPM starts in the background at sign-in (FPM.exe --background).".to_owned()
    } else {
        "Off. FPM does not start at sign-in for Audio Guard.".to_owned()
    }
}

fn sync_hotkey(session: &mut Session, settings: &AppSettings) {
    let Some(app) = session.app.clone() else {
        return;
    };
    if !settings.audio_guard_enabled || !settings.audio_guard_hotkey_enabled {
        if let Some(registration) = session.hotkey.registration.take() {
            registration.stop();
        }
        session.hotkey.requested = None;
        session.hotkey.state = HotkeyState::Off;
        return;
    }
    let chord = match validate_hotkey(Some(&settings.audio_guard_hotkey), None) {
        Ok(chord) => chord,
        Err(error) => {
            if let Some(registration) = session.hotkey.registration.take() {
                registration.stop();
            }
            session.hotkey.requested = None;
            session.hotkey.state = HotkeyState::Invalid(error);
            return;
        }
    };
    if session.hotkey.requested == Some(chord)
        && matches!(
            session.hotkey.state,
            HotkeyState::Registered(_) | HotkeyState::Unavailable(_)
        )
    {
        return;
    }
    if let Some(registration) = session.hotkey.registration.take() {
        registration.stop();
    }
    let callback_app = app.clone();
    let callback: fpm_win::HotkeyCallback = Arc::new(move || {
        let app = callback_app.clone();
        thread::spawn(move || on_hotkey_pressed(&app));
    });
    match fpm_win::HotkeyRegistration::start(chord.modifiers, chord.virtual_key, callback) {
        Some(registration) => {
            session.hotkey.registration = Some(registration);
            session.hotkey.state = HotkeyState::Registered(chord);
        }
        None => session.hotkey.state = HotkeyState::Unavailable(chord),
    }
    session.hotkey.requested = Some(chord);
}

/// Hotkey status line. `Invalid` shows the validation error with an `Unavailable.` prefix.
pub(crate) fn hotkey_status_text(session: &Session) -> String {
    match &session.hotkey.state {
        HotkeyState::Registered(chord) => {
            format!(
                "On. {} mutes or unmutes Audio Guard from any app.",
                chord.display()
            )
        }
        HotkeyState::Unavailable(chord) => {
            format!("Unavailable. Another app already uses {}.", chord.display())
        }
        HotkeyState::Invalid(error) => format!("Unavailable. {error}"),
        HotkeyState::Off => "Off. The hotkey is not registered.".to_owned(),
    }
}

/// Mutes from the shared runtime path (tray and hotkey), matching C# reason text.
fn runtime_mute_now(session: &mut Session, settings: &AppSettings) {
    if !settings.audio_guard_enabled {
        return;
    }
    if matches!(
        session.controller.state(),
        GuardState::Off | GuardState::Paused
    ) {
        return;
    }
    if settings.audio_guard_mode == 1 && !settings.audio_guard_per_app_processes.is_empty() {
        for process in &settings.audio_guard_per_app_processes {
            let _ = session.controller.mute_app(process, "Muted from tray");
        }
    } else if let Some(endpoint_id) = fpm_win::default_playback_endpoint_id()
        && !endpoint_id.is_empty()
    {
        let _ = session
            .controller
            .mute_speaker("Muted from tray", &endpoint_id);
    }
}

fn on_hotkey_pressed(app: &AppHandle) {
    let state = app.state::<AudioGuardState>();
    let Ok(mut session) = state.lock() else {
        return;
    };
    let settings = current_settings();
    apply_settings(&mut session, &settings);
    if !settings.audio_guard_enabled {
        return;
    }
    match session.controller.state() {
        GuardState::Off | GuardState::Paused => return,
        GuardState::MutedByFpm => {
            session.controller.restore(None);
        }
        GuardState::Watching => runtime_mute_now(&mut session, &settings),
    }
    sync_tray_locked(&session, true);
    session.observer.emit_changed();
}

/// Handles one tray menu action (called on the Tauri event loop).
pub(crate) fn handle_tray_action(app: &AppHandle, action: &str) {
    match action {
        "open" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            let _ = app.emit("fpm-open-page", "audio-guard");
        }
        "quit" => app.exit(0),
        "pause15" => tray_pause(app, 15),
        "pause60" => tray_pause(app, 60),
        "pause-until-restart" => tray_pause_until_restart(app),
        "resume" => tray_resume(app),
        "mute" => tray_mute_unmute(app, true),
        "unmute" => tray_mute_unmute(app, false),
        _ => {}
    }
}

fn tray_with_state(app: &AppHandle, mut action: impl FnMut(&mut Session, &AppSettings)) {
    let state = app.state::<AudioGuardState>();
    let Ok(mut session) = state.lock() else {
        return;
    };
    let settings = current_settings();
    apply_settings(&mut session, &settings);
    action(&mut session, &settings);
    sync_tray_locked(&session, settings.audio_guard_enabled);
    session.observer.emit_changed();
}

fn tray_pause(app: &AppHandle, minutes: u64) {
    tray_with_state(app, |session, settings| {
        if settings.audio_guard_enabled && session.controller.state() != GuardState::Off {
            pause_for(session, Duration::from_secs(minutes * 60));
        }
    });
}

fn tray_pause_until_restart(app: &AppHandle) {
    tray_with_state(app, |session, settings| {
        if settings.audio_guard_enabled && session.controller.state() != GuardState::Off {
            cancel_pause(session);
            session.controller.pause();
        }
    });
}

fn tray_resume(app: &AppHandle) {
    tray_with_state(app, |session, _settings| {
        cancel_pause(session);
        session.controller.resume();
    });
}

fn tray_mute_unmute(app: &AppHandle, mute: bool) {
    tray_with_state(app, |session, settings| {
        if mute {
            runtime_mute_now(session, settings);
        } else {
            session.controller.restore(None);
        }
    });
}
