// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings page commands (card V10-R3-11): section catalog, persisted preference values,
//! typed updates, per-section reset, Home tips and local About data.

use fpm_settings::{AppSettings, BoostTempConsent, TemperatureUnit, ThemeMode};
use fpm_system::{HOME_TIPS, SETTINGS_SECTIONS, section_reset_status};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;

use crate::shell;

fn theme_value(mode: ThemeMode) -> i32 {
    match mode {
        ThemeMode::Light => 1,
        ThemeMode::Dark => 2,
        ThemeMode::Default | ThemeMode::System => 3,
    }
}

fn consent_name(value: BoostTempConsent) -> &'static str {
    match value {
        BoostTempConsent::Ask => "Ask",
        BoostTempConsent::SafeOnly => "SafeOnly",
        BoostTempConsent::Never => "Never",
    }
}

fn build_date() -> String {
    let Ok(exe) = std::env::current_exe() else {
        return "Unavailable".to_owned();
    };
    let Ok(modified) = exe.metadata().and_then(|meta| meta.modified()) else {
        return "Unavailable".to_owned();
    };
    fpm_win::local_timestamp(modified).map_or_else(
        |_| "Unavailable".to_owned(),
        |text| text.chars().take(16).collect(),
    )
}

fn about_json() -> Value {
    json!({
        "version": format!("Version {}", env!("CARGO_PKG_VERSION")),
        "versionNumber": env!("CARGO_PKG_VERSION"),
        "commit": "Commit not available in this build",
        "commitFull": "Unavailable",
        "buildDate": build_date(),
        "channel": if cfg!(debug_assertions) { "Debug" } else { "Release" },
        "licence": "GPL-3.0-or-later",
        "repository": "github.com/farmanullah1/FPM",
        "email": "farmanullahansari999@gmail.com",
        "links": {
            "repository": "https://github.com/farmanullah1/FPM",
            "licence": "https://github.com/farmanullah1/FPM/blob/main/LICENSE",
            "notices": "https://github.com/farmanullah1/FPM/blob/main/THIRD_PARTY_NOTICES.md",
            "releases": "https://github.com/farmanullah1/FPM/releases",
            "issues": "https://github.com/farmanullah1/FPM/issues"
        }
    })
}

fn values_json(settings: &AppSettings) -> Value {
    json!({
        "rememberLastPage": settings.remember_last_page,
        "restoreToolbarAtSignIn": settings.restore_toolbar_at_sign_in,
        "showSplash": settings.show_splash,
        "closeToTray": settings.close_to_tray,
        "startWithWindows": settings.start_with_windows,
        "smartBoostEnabled": settings.smart_boost_enabled,
        "smartBoostThreshold": settings.smart_boost_threshold_percent,
        "boostTempConsent": consent_name(settings.boost_temp_consent),
        "usageTrackingEnabled": settings.usage_tracking_enabled,
        "showFloatingToolbar": settings.show_floating_toolbar,
        "toolbarFollowDesktops": settings.toolbar_follow_desktops,
        "mainWindowFollowDesktops": settings.main_window_follow_desktops,
        "globalHotkeyEnabled": settings.global_hotkey_enabled,
        "cleanupQuarantineByDefault": settings.cleanup_quarantine_by_default,
        "cleanupCreateRestorePoint": settings.cleanup_create_restore_point,
        "quarantineRetentionDays": settings.quarantine_retention_days,
        "quarantineMaxBytes": settings.quarantine_max_bytes,
        "showHomeTips": settings.show_home_tips,
        "reduceMotion": settings.reduce_motion,
        "theme": theme_value(settings.theme),
        "temperatureUnit": match settings.temperature_unit {
            TemperatureUnit::Celsius => 0,
            TemperatureUnit::Fahrenheit => 1
        }
    })
}

fn state_json(settings: &AppSettings, status: &str) -> String {
    json!({
        "sections": SETTINGS_SECTIONS,
        "values": values_json(settings),
        "about": about_json(),
        "tips": HOME_TIPS,
        "status": status
    })
    .to_string()
}

/// Current Settings state: sections, persisted values, About data and the Home tips catalog.
#[must_use]
pub fn settings_state() -> String {
    let store = shell::settings_store();
    let loaded = store.load();
    state_json(&loaded.settings, "")
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Changes {
    remember_last_page: Option<bool>,
    restore_toolbar_at_sign_in: Option<bool>,
    show_splash: Option<bool>,
    close_to_tray: Option<bool>,
    smart_boost_enabled: Option<bool>,
    smart_boost_threshold: Option<i32>,
    boost_temp_consent: Option<String>,
    usage_tracking_enabled: Option<bool>,
    show_floating_toolbar: Option<bool>,
    toolbar_follow_desktops: Option<bool>,
    main_window_follow_desktops: Option<bool>,
    global_hotkey_enabled: Option<bool>,
    cleanup_quarantine_by_default: Option<bool>,
    cleanup_create_restore_point: Option<bool>,
    quarantine_retention_days: Option<i32>,
    quarantine_max_bytes: Option<i64>,
    show_home_tips: Option<bool>,
    reduce_motion: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdateRequest {
    #[serde(default)]
    changes: Changes,
}

#[allow(clippy::too_many_lines)]
fn apply_changes(settings: &mut AppSettings, changes: Changes) -> Result<String, String> {
    let mut status = String::new();
    macro_rules! flag {
        ($field:ident, $value:expr, $on:expr, $off:expr) => {
            if let Some(value) = $value {
                settings.$field = value;
                status = if value { $on } else { $off }.to_owned();
            }
        };
    }
    flag!(
        remember_last_page,
        changes.remember_last_page,
        "FPM opens the last page you were on.",
        "FPM opens Home on launch."
    );
    flag!(
        restore_toolbar_at_sign_in,
        changes.restore_toolbar_at_sign_in,
        "The toolbar returns at sign-in when it was left running.",
        "The toolbar does not return at sign-in."
    );
    flag!(
        show_splash,
        changes.show_splash,
        "Splash screen shown on launch.",
        "Splash screen hidden."
    );
    flag!(
        close_to_tray,
        changes.close_to_tray,
        "Close sends FPM to the tray.",
        "Close exits FPM."
    );
    flag!(
        smart_boost_enabled,
        changes.smart_boost_enabled,
        "Smart Boost enabled.",
        "Smart Boost disabled."
    );
    if let Some(value) = changes.smart_boost_threshold {
        settings.smart_boost_threshold_percent = value.clamp(50, 95);
        status = format!(
            "Trim memory automatically above {}%.",
            settings.smart_boost_threshold_percent
        );
    }
    if let Some(text) = changes.boost_temp_consent {
        settings.boost_temp_consent = BoostTempConsent::parse(&text)
            .ok_or_else(|| format!("bad temp consent value: {text}"))?;
        status = format!("Temporary-file consent set to {text}.");
    }
    flag!(
        usage_tracking_enabled,
        changes.usage_tracking_enabled,
        "Local usage tracking enabled.",
        "Local usage tracking disabled."
    );
    flag!(
        show_floating_toolbar,
        changes.show_floating_toolbar,
        "Desktop toolbar shown in settings. The floating toolbar is not built in the Rust shell yet.",
        "Desktop toolbar hidden."
    );
    flag!(
        toolbar_follow_desktops,
        changes.toolbar_follow_desktops,
        "The toolbar follows virtual desktops.",
        "The toolbar stays on one desktop."
    );
    flag!(
        main_window_follow_desktops,
        changes.main_window_follow_desktops,
        "The main window follows virtual desktops.",
        "The main window stays on one desktop."
    );
    flag!(
        global_hotkey_enabled,
        changes.global_hotkey_enabled,
        "Global hotkey enabled.",
        "Global hotkey disabled."
    );
    flag!(
        cleanup_quarantine_by_default,
        changes.cleanup_quarantine_by_default,
        "Cleanup keeps a restorable copy by default.",
        "Cleanup deletes outright after confirmation."
    );
    flag!(
        cleanup_create_restore_point,
        changes.cleanup_create_restore_point,
        "Cleanup asks for a System Restore point before applying.",
        "Cleanup no longer requests a System Restore point."
    );
    if let Some(value) = changes.quarantine_retention_days {
        settings.quarantine_retention_days = value.clamp(1, 365);
        status = format!(
            "Quarantine retention set to {} day(s).",
            settings.quarantine_retention_days
        );
    }
    if let Some(value) = changes.quarantine_max_bytes {
        let min = 1024_i64 * 1024 * 1024;
        let max = 100 * min;
        settings.quarantine_max_bytes = value.clamp(min, max);
        status = format!(
            "Quarantine size limit set to {} GB.",
            settings.quarantine_max_bytes / min
        );
    }
    flag!(
        show_home_tips,
        changes.show_home_tips,
        "Tips are shown on Home.",
        "Tips are hidden on Home."
    );
    flag!(
        reduce_motion,
        changes.reduce_motion,
        "Reduce motion enabled.",
        "Reduce motion disabled."
    );
    Ok(status)
}

/// Applies typed preference changes and returns the fresh Settings state.
///
/// # Errors
///
/// Returns an error for a bad request, an unknown value or a failed settings save.
pub fn settings_update(request: &str) -> Result<String, String> {
    let request: UpdateRequest =
        serde_json::from_str(request).map_err(|error| format!("bad settings request: {error}"))?;
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    let status = apply_changes(&mut settings, request.changes)?;
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(state_json(&settings, &status))
}

#[derive(Deserialize)]
struct ResetRequest {
    section: String,
}

/// Restores one Settings section's persisted defaults (C# `ResetSection`).
///
/// # Errors
///
/// Returns an error for a bad request, an unknown section or a failed settings save.
pub fn settings_reset_section(request: &str) -> Result<String, String> {
    let request: ResetRequest =
        serde_json::from_str(request).map_err(|error| format!("bad reset request: {error}"))?;
    if fpm_system::find_section(&request.section).is_none() {
        return Err(format!("unknown settings section: {}", request.section));
    }
    if request.section == "features" {
        return Err(
            "Reset for Features is not built in the Rust shell. Change the switches in the Features card."
                .to_owned(),
        );
    }
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    match request.section.as_str() {
        "general" => {
            settings.remember_last_page = true;
            settings.restore_toolbar_at_sign_in = true;
            settings.show_splash = true;
            settings.close_to_tray = true;
        }
        "performance" => {
            settings.smart_boost_enabled = true;
            settings.smart_boost_threshold_percent = 75;
            settings.boost_temp_consent = BoostTempConsent::Ask;
            settings.usage_tracking_enabled = true;
        }
        "appearance" => {
            settings.theme = ThemeMode::System;
            settings.reduce_motion = false;
            settings.temperature_unit = TemperatureUnit::Celsius;
        }
        "desktop-toolbar" => {
            settings.show_floating_toolbar = false;
            settings.toolbar_follow_desktops = true;
            settings.main_window_follow_desktops = false;
            settings.global_hotkey_enabled = true;
        }
        "cleanup" => {
            settings.cleanup_quarantine_by_default = true;
            settings.cleanup_create_restore_point = true;
            settings.quarantine_retention_days = 7;
            settings.quarantine_max_bytes = 2 * 1024 * 1024 * 1024;
        }
        "privacy" => {
            settings.usage_tracking_enabled = true;
        }
        _ => {}
    }
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(state_json(
        &settings,
        &section_reset_status(&request.section),
    ))
}

/// Opens one of FPM's own data folders with a fixed target name.
///
/// # Errors
///
/// Returns an error for an unknown target or a failed launch.
pub fn open_data_target(target: &str) -> Result<String, String> {
    let base = shell::data_dir();
    let path: PathBuf = match target {
        "data" => base,
        "logs" => base.join("logs"),
        "feedback" => base.join("feedback"),
        "backups" => base.join("Backups"),
        _ => return Err(format!("unknown folder target: {target}")),
    };
    std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
    crate::disk::open_folder(&path.to_string_lossy());
    Ok(format!("Opened {}.", path.display()))
}

/// Opens one of the fixed About links in the default browser.
///
/// # Errors
///
/// Returns an error for an unknown link or a failed launch.
pub fn open_about_link(link: &str) -> Result<String, String> {
    let url = match link {
        "repository" => "https://github.com/farmanullah1/FPM",
        "licence" => "https://github.com/farmanullah1/FPM/blob/main/LICENSE",
        "notices" => "https://github.com/farmanullah1/FPM/blob/main/THIRD_PARTY_NOTICES.md",
        "releases" => "https://github.com/farmanullah1/FPM/releases",
        "issues" => "https://github.com/farmanullah1/FPM/issues",
        _ => return Err(format!("unknown link: {link}")),
    };
    crate::protection_win::open_uri(url)?;
    Ok(format!("Opened {url}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_clamp_and_update_settings() {
        let mut settings = AppSettings::default();
        let changes: Changes = serde_json::from_str(
            r#"{"smartBoostThreshold":10,"quarantineRetentionDays":999,"showHomeTips":false}"#,
        )
        .expect("changes");
        let status = apply_changes(&mut settings, changes).expect("apply");
        assert_eq!(settings.smart_boost_threshold_percent, 50);
        assert_eq!(settings.quarantine_retention_days, 365);
        assert!(!settings.show_home_tips);
        assert_eq!(status, "Tips are hidden on Home.");
    }

    #[test]
    fn unknown_consent_is_rejected() {
        let mut settings = AppSettings::default();
        let changes: Changes =
            serde_json::from_str(r#"{"boostTempConsent":"Sometimes"}"#).expect("changes");
        assert!(apply_changes(&mut settings, changes).is_err());
    }
}
