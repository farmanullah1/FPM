// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard runtime wiring for card V10-R4-03: sign-in entry, global hotkey, timed pause,
//! history, notifications, tray actions and `--background` support.

use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_audio::{AudioGuardState as GuardState, HotkeyChord};
use tauri::{AppHandle, Emitter};

use crate::audio_guard::{Session, ShellObserver, current_settings};
use crate::audio_guard_tray::TrayHandle;

/// One row in the session-only Audio Guard history.
#[derive(Debug, Clone)]
pub(crate) struct HistoryRow {
    pub(crate) kind: String,
    pub(crate) text: String,
    pub(crate) time: String,
}

/// JSON value for one history row.
pub(crate) fn history_row_json(row: &HistoryRow) -> serde_json::Value {
    serde_json::json!({
        "kind": row.kind,
        "text": row.text,
        "time": row.time,
    })
}

/// App and tray handles used by observer callbacks.
pub(crate) struct ObserverHooks {
    pub(crate) app: AppHandle,
    pub(crate) tray: TrayHandle,
}

/// Timed-pause bookkeeping; the generation cancels stale timer threads.
#[derive(Default)]
pub(crate) struct PauseState {
    pub(crate) generation: u64,
    pub(crate) until: Option<SystemTime>,
}

/// Last sign-in entry sync result.
#[derive(Default)]
pub(crate) struct AutoStartState {
    pub(crate) error: Option<String>,
    pub(crate) applied: bool,
    pub(crate) last_want: Option<bool>,
}

/// Global hotkey registration status shown on the page.
#[derive(Default)]
pub(crate) enum HotkeyState {
    #[default]
    Off,
    Registered(HotkeyChord),
    Unavailable(HotkeyChord),
    Invalid(String),
}

/// Registration and last-requested chord; identical requests are not retried on refresh.
#[derive(Default)]
pub(crate) struct HotkeyRuntime {
    pub(crate) registration: Option<fpm_win::HotkeyRegistration>,
    pub(crate) requested: Option<HotkeyChord>,
    pub(crate) state: HotkeyState,
}

/// State label used by history and notifications.
pub(crate) const fn state_label(state: GuardState) -> &'static str {
    match state {
        GuardState::Watching => "Watching",
        GuardState::MutedByFpm => "Muted by FPM",
        GuardState::Paused => "Paused",
        GuardState::Off => "Off",
    }
}

/// Classifies an event text into a history filter kind, matching the C# `ViewModel`.
pub(crate) fn classify_event(text: &str) -> &'static str {
    let lower = text.to_ascii_lowercase();
    if lower.contains("restore") || lower.contains("reconnect") {
        return "Restore";
    }
    if lower.contains("mute") && !lower.contains("skipped") {
        return "Mute";
    }
    "Event"
}

impl ShellObserver {
    pub(crate) fn set_hooks(&self, app: AppHandle, tray: TrayHandle) {
        *crate::audio_guard::lock(&self.hooks) = Some(ObserverHooks { app, tray });
    }

    pub(crate) fn history_rows(&self) -> Vec<HistoryRow> {
        crate::audio_guard::lock(&self.history).clone()
    }

    pub(crate) fn note_tray_entries(&self, count: usize) {
        self.tray_entries.store(count, Ordering::SeqCst);
    }

    pub(crate) fn record(&self, kind: &str, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        let mut rows = crate::audio_guard::lock(&self.history);
        rows.insert(
            0,
            HistoryRow {
                kind: kind.to_owned(),
                text: text.to_owned(),
                time: local_time_hms(),
            },
        );
        rows.truncate(200);
    }

    pub(crate) fn notify_once(&self, message: &str) {
        let settings = current_settings();
        if !settings.audio_guard_notifications_enabled {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs());
        let last = self.last_notified.load(Ordering::SeqCst);
        if last != 0 && now.saturating_sub(last) < 60 {
            return;
        }
        self.last_notified.store(now, Ordering::SeqCst);
        let _ = crate::notifications_page::push_notification(
            fpm_system::NotificationKind::AudioGuard,
            "Audio Guard",
            message,
        );
    }

    pub(crate) fn emit_changed(&self) {
        if let Some(hooks) = crate::audio_guard::lock(&self.hooks).as_ref() {
            let _ = hooks.app.emit("audio-guard-changed", ());
        }
    }

    pub(crate) fn sync_tray(&self, enabled: bool, state: GuardState, active_entries: usize) {
        self.tray_entries.store(active_entries, Ordering::SeqCst);
        if let Some(hooks) = crate::audio_guard::lock(&self.hooks).as_ref() {
            hooks.tray.sync(enabled, state, active_entries);
        }
    }

    pub(crate) fn refresh_tray(&self, state: GuardState) {
        let active = self.tray_entries.load(Ordering::SeqCst);
        let enabled = self.enabled.load(Ordering::SeqCst);
        self.sync_tray(enabled, state, active);
    }

    pub(crate) fn on_state_changed(&self, state: GuardState) {
        if self.enabled.load(Ordering::SeqCst) {
            let label = state_label(state);
            self.notify_once(&format!("Audio Guard state: {label}."));
            self.record("Event", &format!("State: {label}"));
        }
        self.refresh_tray(state);
        self.emit_changed();
    }

    pub(crate) fn on_event_raised(&self, message: &str) {
        if message.trim().is_empty() {
            return;
        }
        *crate::audio_guard::lock(&self.last_event) = Some(message.to_owned());
        self.notify_once(message);
        self.record(classify_event(message), message);
        self.emit_changed();
    }

    pub(crate) fn on_warning_raised(&self, message: &str) {
        if message.trim().is_empty() {
            return;
        }
        *crate::audio_guard::lock(&self.last_event) = Some(message.to_owned());
        self.record("Event", message);
        self.emit_changed();
    }
}

fn local_time_hms() -> String {
    fpm_win::local_timestamp(SystemTime::now())
        .ok()
        .and_then(|text| text.get(11..19).map(str::to_owned))
        .unwrap_or_default()
}

fn local_hhmm(time: SystemTime) -> Option<String> {
    fpm_win::local_timestamp(time)
        .ok()
        .and_then(|text| text.get(11..16).map(str::to_owned))
}

/// Returns the pause status line, or an empty string when not paused.
pub(crate) fn pause_status_text(
    session: &Session,
    enabled: bool,
    guardian_running: bool,
) -> String {
    if !enabled || session.controller.state() != GuardState::Paused {
        return String::new();
    }
    if guardian_running {
        return "Paused because another audio guard is running.".to_owned();
    }
    if session.pause.until.is_some()
        && SystemTime::now() < session.pause.until.unwrap_or(SystemTime::UNIX_EPOCH)
        && let Some(until) = session.pause.until.and_then(local_hhmm)
    {
        return format!("Paused until {until}.");
    }
    "Paused until FPM restarts.".to_owned()
}
