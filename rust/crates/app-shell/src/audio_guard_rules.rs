// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard rule catalog, settings commands and battery/power payload wiring (V10-R4-02).

use std::collections::HashMap;
use std::fs;

use fpm_audio::AudioGuardMode;
use fpm_rules::{
    Rule, RuleEngine, RuleOverrideEntry, RuleScope, apply_overrides, load_overrides_file,
    overrides_path_for, save_overrides_file, starter_document,
};
use fpm_settings::AppSettings;
use serde_json::{Value, json};

use crate::audio_guard::{AudioGuardState, build_payload, current_settings, persist_and_sync};

/// Loads shipped audio rules plus saved overrides.
pub(crate) fn load_audio_rules() -> (Vec<Rule>, Option<String>) {
    let Ok(shipped) = starter_document() else {
        return (
            Vec::new(),
            Some("The starter rules could not be loaded.".to_owned()),
        );
    };
    let path = overrides_path_for(&crate::shell::data_dir().to_string_lossy());
    let text = fs::read_to_string(path).ok();
    let (document, warnings) = apply_overrides(&shipped, text.as_deref());
    let rules: Vec<Rule> = document
        .rules
        .into_iter()
        .filter(|rule| rule.scope == RuleScope::Audio)
        .collect();
    let warning = (!warnings.is_empty()).then(|| warnings.join(" "));
    (rules, warning)
}

pub(crate) fn options_from_settings(settings: &AppSettings) -> fpm_audio::AudioRuleOptions {
    fpm_audio::AudioRuleOptions {
        mode: if settings.audio_guard_mode == 1 {
            AudioGuardMode::PerApp
        } else {
            AudioGuardMode::WholeSystem
        },
        safe_volume_cap_percent: settings
            .audio_guard_safe_volume_cap_percent
            .clamp(5.0, 100.0),
        pause_media_on_disconnect: settings.audio_guard_pause_media_on_disconnect,
        remember_volume_per_device: settings.audio_guard_remember_volume_per_device,
        per_app_process_names: settings.audio_guard_per_app_processes.clone(),
    }
}

pub(crate) fn quiet_hours_from_settings(settings: &AppSettings) -> fpm_audio::AudioQuietHours {
    fpm_audio::AudioQuietHours::new(
        settings.audio_guard_quiet_hours_enabled,
        u16::try_from(settings.audio_guard_quiet_start_minutes.clamp(0, 1439)).unwrap_or(0),
        u16::try_from(settings.audio_guard_quiet_end_minutes.clamp(0, 1439)).unwrap_or(0),
        &settings.audio_guard_quiet_days,
    )
}

pub(crate) fn engine_for(rules: &[Rule]) -> RuleEngine {
    RuleEngine::new(rules.to_vec())
}

fn parse_request(request: &str) -> Result<Value, String> {
    serde_json::from_str(request).map_err(|_| "The request was not valid JSON.".to_owned())
}

fn with_settings(
    state: &AudioGuardState,
    change: impl FnOnce(&mut AppSettings) -> Result<String, String>,
) -> Result<String, String> {
    let mut session = state.lock()?;
    let mut settings = current_settings();
    let status = change(&mut settings)?;
    persist_and_sync(&mut session, &settings)?;
    Ok(build_payload(
        &session,
        settings.audio_guard_enabled,
        &status,
    ))
}

/// Toggles one audio rule, writing the shared overrides file.
pub(crate) fn toggle_rule(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let id = root
        .get("ruleId")
        .and_then(Value::as_str)
        .ok_or_else(|| "The request needs a ruleId.".to_owned())?
        .to_owned();
    let enabled = root
        .get("enabled")
        .and_then(Value::as_bool)
        .ok_or_else(|| "The request needs an enabled flag.".to_owned())?;

    let path = overrides_path_for(&crate::shell::data_dir().to_string_lossy());
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut warnings = Vec::new();
    let mut entries = load_overrides_file(&existing, &mut warnings);
    entries.retain(|entry| entry.id != id);
    let shipped_enabled = starter_document()
        .ok()
        .and_then(|document| document.rules.into_iter().find(|rule| rule.id == id))
        .map(|rule| rule.enabled);
    let Some(shipped_enabled) = shipped_enabled else {
        return Err("The rule is not in the shipped catalog.".to_owned());
    };
    if shipped_enabled != enabled {
        entries.push(RuleOverrideEntry {
            id: id.clone(),
            enabled: Some(enabled),
            for_seconds: None,
            cooldown_seconds: None,
            thresholds: None,
        });
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|_| "The rules folder could not be created.".to_owned())?;
    }
    fs::write(&path, save_overrides_file(&entries))
        .map_err(|_| "The rule override could not be saved.".to_owned())?;

    let mut session = state.lock()?;
    let settings = current_settings();
    let (rules, warning) = load_audio_rules();
    session.rules = rules;
    session.rules_warning = warning;
    session.coordinator.reload_rules(session.rules.clone());
    let status = format!("Rule '{id}' is now {}.", if enabled { "on" } else { "off" });
    Ok(build_payload(
        &session,
        settings.audio_guard_enabled,
        &status,
    ))
}

/// Evaluates one rule now without acting or consuming cooldown.
pub(crate) fn test_rule(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let id = root
        .get("ruleId")
        .and_then(Value::as_str)
        .ok_or_else(|| "The request needs a ruleId.".to_owned())?
        .to_owned();
    let mut session = state.lock()?;
    let settings = current_settings();
    let text = match session.coordinator.test_now(&id) {
        None => "This rule is not in the catalog.".to_owned(),
        Some(outcome) if outcome.fired() => format!("Would act now: {}", outcome.reason),
        Some(outcome) => format!("Would not act now: {}", outcome.reason),
    };
    let mut results: HashMap<String, String> = session.test_results.clone();
    results.insert(id, text.clone());
    session.test_results = results;
    Ok(build_payload(&session, settings.audio_guard_enabled, &text))
}

/// Sets the Audio Guard mode (`WholeSystem` or `PerApp`).
pub(crate) fn set_mode(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let mode = root
        .get("mode")
        .and_then(Value::as_str)
        .ok_or_else(|| "The request needs a mode.".to_owned())?;
    let per_app = match mode {
        "PerApp" | "per-app" | "perApp" => true,
        "WholeSystem" | "whole-system" | "wholeSystem" => false,
        _ => return Err("Mode must be WholeSystem or PerApp.".to_owned()),
    };
    with_settings(state, |settings| {
        settings.audio_guard_mode = i32::from(per_app);
        Ok(if per_app {
            "Mode: per app. Only the ticked apps are muted by rules.".to_owned()
        } else {
            "Mode: whole system. The default playback device is used by rules.".to_owned()
        })
    })
}

/// Toggles one boolean option key from the page.
pub(crate) fn set_option(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let key = root
        .get("key")
        .and_then(Value::as_str)
        .ok_or_else(|| "The request needs a key.".to_owned())?;
    let enabled = root
        .get("enabled")
        .and_then(Value::as_bool)
        .ok_or_else(|| "The request needs an enabled flag.".to_owned())?;
    if key == "autoStart" {
        return crate::audio_guard_commands::set_auto_start(state, enabled);
    }
    with_settings(state, |settings| {
        let message = match key {
            "restoreOnReconnect" => {
                settings.audio_guard_restore_on_reconnect = enabled;
                if enabled {
                    "Sound is restored when earphones reconnect."
                } else {
                    "Reconnect restore is off."
                }
            }
            "rememberVolumePerDevice" => {
                settings.audio_guard_remember_volume_per_device = enabled;
                if enabled {
                    "Per-device volume memory is on."
                } else {
                    "Per-device volume memory is off."
                }
            }
            "pauseMediaOnDisconnect" => {
                settings.audio_guard_pause_media_on_disconnect = enabled;
                if enabled {
                    "Media pauses when earphones disconnect."
                } else {
                    "Media pause on disconnect is off."
                }
            }
            "quietHoursEnabled" => {
                settings.audio_guard_quiet_hours_enabled = enabled;
                if enabled {
                    "Quiet hours are on. Audio rules stay quiet during the schedule."
                } else {
                    "Quiet hours are off."
                }
            }
            "notificationsEnabled" => {
                settings.audio_guard_notifications_enabled = enabled;
                if enabled {
                    "Audio Guard notifications use FPM tray notifications. No sound is played."
                } else {
                    "Audio Guard notifications are off."
                }
            }
            "hotkeyEnabled" => {
                settings.audio_guard_hotkey_enabled = enabled;
                if enabled {
                    "The Audio Guard hotkey is on."
                } else {
                    "The Audio Guard hotkey is off."
                }
            }
            _ => return Err("Unknown Audio Guard option.".to_owned()),
        };
        Ok(message.to_owned())
    })
}

/// Saves the safe volume cap (`5..=100`).
pub(crate) fn set_safe_cap(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let percent = root
        .get("percent")
        .and_then(Value::as_f64)
        .ok_or_else(|| "The request needs a percent number.".to_owned())?;
    with_settings(state, |settings| {
        let clamped = format!("{percent}")
            .parse::<f32>()
            .unwrap_or(40.0)
            .clamp(5.0, 100.0);
        settings.audio_guard_safe_volume_cap_percent = clamped;
        Ok(format!("Safe volume cap is {clamped:.0}%."))
    })
}

/// Saves the reconnect restore delay (`0..=60` seconds).
pub(crate) fn set_restore_delay(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let seconds = root
        .get("seconds")
        .and_then(Value::as_i64)
        .ok_or_else(|| "The request needs seconds.".to_owned())?;
    with_settings(state, |settings| {
        let clamped = i32::try_from(seconds).unwrap_or(0).clamp(0, 60);
        settings.audio_guard_restore_delay_seconds = clamped;
        Ok(if clamped == 0 {
            "Restore runs at once when earphones reconnect.".to_owned()
        } else {
            format!("Restore runs {clamped} seconds after earphones reconnect.")
        })
    })
}

/// Saves the quiet-hours window and weekdays.
pub(crate) fn set_quiet_hours(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let object = root
        .as_object()
        .ok_or_else(|| "The request needs a JSON object.".to_owned())?;
    with_settings(state, |settings| {
        if let Some(value) = object.get("enabled").and_then(Value::as_bool) {
            settings.audio_guard_quiet_hours_enabled = value;
        }
        if let Some(minutes) = object.get("startMinutes").and_then(Value::as_i64) {
            settings.audio_guard_quiet_start_minutes =
                i32::try_from(minutes).unwrap_or(0).clamp(0, 1439);
        }
        if let Some(minutes) = object.get("endMinutes").and_then(Value::as_i64) {
            settings.audio_guard_quiet_end_minutes =
                i32::try_from(minutes).unwrap_or(0).clamp(0, 1439);
        }
        if let Some(days) = object.get("days").and_then(Value::as_array) {
            let mut cleaned: Vec<i32> = days
                .iter()
                .filter_map(Value::as_i64)
                .filter(|day| (0..=6).contains(day))
                .filter_map(|day| i32::try_from(day).ok())
                .collect();
            cleaned.sort_unstable();
            cleaned.dedup();
            settings.audio_guard_quiet_days = cleaned;
        }
        Ok("Quiet hours saved.".to_owned())
    })
}

/// Includes or excludes one app process from per-app mode.
pub(crate) fn toggle_app(state: &AudioGuardState, request: &str) -> Result<String, String> {
    let root = parse_request(request)?;
    let name = root
        .get("processName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "The request needs a processName.".to_owned())?
        .to_owned();
    let selected = root
        .get("selected")
        .and_then(Value::as_bool)
        .ok_or_else(|| "The request needs selected.".to_owned())?;
    with_settings(state, |settings| {
        let apps = &mut settings.audio_guard_per_app_processes;
        apps.retain(|existing| !existing.eq_ignore_ascii_case(&name));
        if selected {
            apps.push(name.clone());
        }
        Ok(if selected {
            format!("{name} is included in per-app mode.")
        } else {
            format!("{name} is no longer included in per-app mode.")
        })
    })
}

/// JSON value for one rule row.
pub(crate) fn rule_json(rule: &Rule, result: Option<&String>) -> Value {
    json!({
        "id": rule.id,
        "title": rule.explain,
        "description": format!(
            "Scope: Audio · {}",
            if rule.acts_automatically { "acts automatically when on" } else { "advice only" }
        ),
        "enabled": rule.enabled,
        "actsAutomatically": rule.acts_automatically,
        "action": rule.audio_action.as_str(),
        "resultText": result.map_or("", String::as_str),
    })
}
