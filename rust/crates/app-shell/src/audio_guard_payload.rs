// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard page payload (cards V10-R4-01, V10-R4-02): measured readings, battery, rules and
//! options. No value is guessed; unavailable readings say why.

use fpm_audio::AudioGuardState as GuardState;
use serde_json::{Value, json};

use crate::audio_guard::{Session, current_settings};
use crate::audio_guard_actions::{auto_start_status_text, hotkey_status_text};
use crate::audio_guard_r403::pause_status_text;
use crate::audio_guard_rules::rule_json;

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

fn journal_text(controller: &fpm_audio::AudioGuardController) -> String {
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

fn battery_json(reading: &fpm_audio::AudioBatteryReading) -> Value {
    if !reading.available {
        let reason = reading
            .unavailable_reason
            .as_deref()
            .unwrap_or("Windows did not report a battery.");
        return json!({
            "hasBattery": false,
            "summary": "Unavailable",
            "partsText": "",
            "unavailableText": format!("Unavailable — {reason}"),
        });
    }
    let mut parts: Vec<String> = Vec::new();
    let mut add = |value: Option<i32>, label: &str| {
        if let Some(value) = value {
            if label.is_empty() {
                parts.push(format!("{value}%"));
            } else {
                parts.push(format!("{label} {value}%"));
            }
        }
    };
    add(reading.overall_percent, "");
    add(reading.left_percent, "Left");
    add(reading.right_percent, "Right");
    add(reading.case_percent, "Case");
    if reading.charging == Some(true) {
        parts.push("Charging".to_owned());
    }
    let summary = if reading.device_name.trim().is_empty() {
        "Earphone battery".to_owned()
    } else {
        reading.device_name.clone()
    };
    let parts_text = if parts.is_empty() {
        "Windows reports a battery but not the percentage.".to_owned()
    } else {
        parts.join(" · ")
    };
    json!({
        "hasBattery": true,
        "summary": summary,
        "partsText": parts_text,
        "unavailableText": "",
    })
}

fn per_app_json(
    settings: &fpm_settings::AppSettings,
    sessions: &[fpm_win::AudioSessionInfo],
) -> Vec<Value> {
    let mut names: Vec<String> = Vec::new();
    for name in sessions
        .iter()
        .map(|session| session.process_name.trim())
        .filter(|name| !name.is_empty())
        .chain(
            settings
                .audio_guard_per_app_processes
                .iter()
                .map(String::as_str),
        )
    {
        if !names
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(name))
        {
            names.push(name.to_owned());
        }
    }
    names.sort_by_key(|left| left.to_ascii_lowercase());
    names
        .into_iter()
        .map(|name| {
            let selected = settings
                .audio_guard_per_app_processes
                .iter()
                .any(|selected| selected.eq_ignore_ascii_case(&name));
            let live = sessions
                .iter()
                .any(|session| session.process_name.eq_ignore_ascii_case(&name));
            json!({ "processName": name, "selected": selected, "live": live })
        })
        .collect()
}

#[allow(clippy::too_many_lines)]
pub(crate) fn build_payload(session: &Session, enabled: bool, status: &str) -> String {
    let settings = current_settings();
    let controller = &session.controller;
    let state = controller.state();
    let active = controller.active_entries();
    let warning = session.observer.warning();
    let last_event = session
        .observer
        .last_event()
        .unwrap_or_else(|| "No event yet this session.".to_owned());
    let endpoints = if state == GuardState::Off {
        Vec::new()
    } else {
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
    let reading = session.battery.read();
    let battery = battery_json(&reading);
    let per_app = per_app_json(&settings, &sessions);
    let rules: Vec<Value> = session
        .rules
        .iter()
        .map(|rule| rule_json(rule, session.test_results.get(&rule.id)))
        .collect();
    let per_app_mode = settings.audio_guard_mode == 1;
    let can_act = enabled && matches!(state, GuardState::Watching | GuardState::MutedByFpm);
    let pause_status = pause_status_text(session, enabled, warning.is_some());
    let auto_start_status = auto_start_status_text(session, &settings);
    let hotkey_status = hotkey_status_text(session);
    session.observer.note_tray_entries(active.len());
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
        "pauseStatusText": pause_status,
        "autoStartStatusText": auto_start_status,
        "hotkeyText": settings.audio_guard_hotkey,
        "hotkeyError": session.hotkey_error.clone().unwrap_or_default(),
        "hotkeyStatusText": hotkey_status,
        "history": session.observer.history_json(),
        "historyFilters": ["All", "Mute", "Restore", "Event"],
        "restoreDelayOptions": ["0", "3", "5", "10"],
        "safeVolumeCapOptions": ["30", "40", "50", "60"],
        "statusMessage": status,
        "mode": if per_app_mode { "PerApp" } else { "WholeSystem" },
        "modeText": if per_app_mode {
            "Mode: per app. Only the ticked apps are muted by rules."
        } else {
            "Mode: whole system. The default playback device is used by rules."
        },
        "options": {
            "safeVolumeCapPercent": settings.audio_guard_safe_volume_cap_percent,
            "pauseMediaOnDisconnect": settings.audio_guard_pause_media_on_disconnect,
            "rememberVolumePerDevice": settings.audio_guard_remember_volume_per_device,
            "quietHoursEnabled": settings.audio_guard_quiet_hours_enabled,
            "quietStartMinutes": settings.audio_guard_quiet_start_minutes,
            "quietEndMinutes": settings.audio_guard_quiet_end_minutes,
            "quietDays": settings.audio_guard_quiet_days,
            "restoreOnReconnect": settings.audio_guard_restore_on_reconnect,
            "restoreDelaySeconds": settings.audio_guard_restore_delay_seconds,
            "autoStart": settings.audio_guard_auto_start,
            "notificationsEnabled": settings.audio_guard_notifications_enabled,
            "hotkeyEnabled": settings.audio_guard_hotkey_enabled,
            "hotkey": settings.audio_guard_hotkey,
        },
        "battery": battery,
        "rules": rules,
        "rulesWarning": session.rules_warning.clone().unwrap_or_default(),
        "perAppApps": per_app,
    })
    .to_string()
}
