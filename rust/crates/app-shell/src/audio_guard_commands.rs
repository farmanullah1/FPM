// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard page commands and app hooks for card V10-R4-03.

use std::time::Duration;

use fpm_audio::{AudioGuardState as GuardState, validate_hotkey};
use tauri::AppHandle;

use crate::audio_guard::{AudioGuardState, apply_settings, current_settings};
use crate::audio_guard_actions::{auto_start_status_text, pause_for, sync_tray_locked};
use crate::audio_guard_payload::build_payload;

/// Pauses for 15 or 60 minutes from the page and records the page history row.
pub(crate) fn pause_timed(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root: serde_json::Value =
        serde_json::from_str(request).map_err(|_| "The request was not valid JSON.".to_owned())?;
    let minutes = root.get("minutes").and_then(serde_json::Value::as_i64);
    let (message, seconds) = match minutes {
        Some(15) => ("Paused for 15 minutes.", 15_u64 * 60),
        Some(60) => ("Paused for 1 hour.", 60_u64 * 60),
        _ => return Err("Unsupported pause duration.".to_owned()),
    };
    let settings = current_settings();
    let enabled = settings.audio_guard_enabled;
    let mut session = state.lock()?;
    apply_settings(&mut session, &settings);
    let status = if enabled && session.controller.state() != GuardState::Off {
        pause_for(&mut session, Duration::from_secs(seconds));
        session.observer.record("Event", message);
        message.to_owned()
    } else {
        "Audio Guard is not watching.".to_owned()
    };
    sync_tray_locked(&session, enabled);
    Ok(build_payload(&session, enabled, &status))
}

/// Applies a hotkey text from the page: rejects conflicts without saving, otherwise saves and
/// re-registers.
pub(crate) fn apply_hotkey(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root: serde_json::Value =
        serde_json::from_str(request).map_err(|_| "The request was not valid JSON.".to_owned())?;
    let text = root
        .get("text")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let chord = match validate_hotkey(Some(&text), None) {
        Ok(chord) => chord,
        Err(error) => {
            let mut session = state.lock()?;
            let settings = current_settings();
            apply_settings(&mut session, &settings);
            session.hotkey_error = Some(error.clone());
            let status = format!("Hotkey not saved: {error}");
            return Ok(build_payload(
                &session,
                settings.audio_guard_enabled,
                &status,
            ));
        }
    };
    let mut session = state.lock()?;
    let mut settings = current_settings();
    let display = chord.display();
    settings.audio_guard_hotkey.clone_from(&display);
    crate::audio_guard::persist_and_sync(&mut session, &settings)?;
    session.hotkey_error = None;
    let status = format!("Hotkey saved: {display}.");
    sync_tray_locked(&session, settings.audio_guard_enabled);
    Ok(build_payload(
        &session,
        settings.audio_guard_enabled,
        &status,
    ))
}

/// Saves the opt-in sign-in toggle and returns its status text.
pub(crate) fn set_auto_start(state: &AudioGuardState, enabled: bool) -> Result<String, String> {
    let mut session = state.lock()?;
    let mut settings = current_settings();
    settings.audio_guard_auto_start = enabled;
    crate::audio_guard::persist_and_sync(&mut session, &settings)?;
    let status = auto_start_status_text(&session, &settings);
    sync_tray_locked(&session, settings.audio_guard_enabled);
    Ok(build_payload(
        &session,
        settings.audio_guard_enabled,
        &status,
    ))
}

/// Initializes the app handle, tray worker and observer hooks once at startup.
pub fn initialize(state: &AudioGuardState, app: &AppHandle) {
    let tray = crate::audio_guard_tray::start(app.clone());
    if let Ok(mut session) = state.lock() {
        session.app = Some(app.clone());
        session.observer.set_hooks(app.clone(), tray);
    }
}

/// True when Audio Guard is enabled in persisted settings (used by `--background`).
pub fn is_enabled_at_launch() -> bool {
    current_settings().audio_guard_enabled
}

/// Re-applies persisted settings after a Settings -> Features change.
pub fn refresh_from_settings(state: &AudioGuardState) {
    let settings = current_settings();
    if let Ok(mut session) = state.lock() {
        apply_settings(&mut session, &settings);
    }
}
