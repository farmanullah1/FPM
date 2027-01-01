// SPDX-License-Identifier: GPL-3.0-or-later
//! System-wide Health check hotkey (port of C# `GlobalHotkeyService` / V8-21c9):
//! `Ctrl+Alt+Shift+H` shows the main window and opens Home with a fresh Health check.
//! One owner per chord on Windows; when registration fails we report it honestly.

use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::shell_surfaces::HEALTH_CHECK_HOTKEY;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Disabled,
    Registered,
    Unavailable,
}

struct Runtime {
    registration: Option<fpm_win::HotkeyRegistration>,
    status: Status,
}

static RUNTIME: Mutex<Option<Runtime>> = Mutex::new(None);

/// Live shortcut status line for Settings, matching C# `HotkeyStatusText`.
#[must_use]
pub fn status_text() -> String {
    let status = RUNTIME.lock().map_or(Status::Disabled, |guard| {
        guard
            .as_ref()
            .map_or(Status::Disabled, |runtime| runtime.status)
    });
    let display = HEALTH_CHECK_HOTKEY.display();
    match status {
        Status::Registered => format!("On. {display} opens Health check from any app."),
        Status::Unavailable => format!("Unavailable. Another app already uses {display}."),
        Status::Disabled => "Off. The shortcut is not registered.".to_owned(),
    }
}

fn on_pressed(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    let _ = app.emit("fpm-open-health", ());
}

/// Registers or releases the shortcut to match the saved setting.
pub fn sync(app: &AppHandle, enabled: bool) {
    let mut guard = RUNTIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !enabled {
        if let Some(runtime) = guard.take()
            && let Some(registration) = runtime.registration
        {
            registration.stop();
        }
        *guard = Some(Runtime {
            registration: None,
            status: Status::Disabled,
        });
        return;
    }
    if guard
        .as_ref()
        .is_some_and(|runtime| runtime.registration.is_some())
    {
        return;
    }
    drop(guard.take());
    let callback_app = app.clone();
    let callback: fpm_win::HotkeyCallback = Arc::new(move || {
        let app = callback_app.clone();
        thread::spawn(move || on_pressed(&app));
    });
    let registration = fpm_win::HotkeyRegistration::start(
        HEALTH_CHECK_HOTKEY.modifiers,
        HEALTH_CHECK_HOTKEY.virtual_key,
        callback,
    );
    let status = if registration.is_some() {
        Status::Registered
    } else {
        Status::Unavailable
    };
    *guard = Some(Runtime {
        registration,
        status,
    });
}

/// Re-reads the saved setting and applies it live.
pub fn refresh(app: &AppHandle) {
    let enabled = crate::shell::settings_store()
        .load()
        .settings
        .global_hotkey_enabled;
    sync(app, enabled);
}

/// Adds the live status line to a Settings state JSON payload.
#[must_use]
pub fn with_status(state: String) -> String {
    let Ok(mut value) = serde_json::from_str::<Value>(&state) else {
        return state;
    };
    if let Some(values) = value.get_mut("values").and_then(Value::as_object_mut) {
        values.insert("hotkeyStatusText".to_owned(), json!(status_text()));
    }
    serde_json::to_string(&value).unwrap_or(state)
}
