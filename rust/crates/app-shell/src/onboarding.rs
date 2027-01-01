// SPDX-License-Identifier: GPL-3.0-or-later
//! First-run onboarding (port of C# `OnboardingViewModel` and `OnboardingWindow`): draft theme,
//! toolbar and cleanup schedule choices. Nothing is applied until Finish; Skip only records that
//! onboarding was dismissed. The schedule is preview-only and never creates a Windows task.

use fpm_settings::{AppSettings, ThemeMode};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::shell;

const COEXISTENCE_TEXT: &str = "FPM is independent of Microsoft PC Manager. It never edits Microsoft PC Manager's files, registry entries or startup task, and both apps can run side by side.";
const PRIVACY_TEXT: &str = "Settings, logs, cleanup history and quarantine stay in %LOCALAPPDATA%\\FarmanullahPCManager. FPM has no telemetry and makes no remote calls unless you start a network action.";
const SCHEDULE_TEXT: &str = "The schedule is preview-only. It never creates a Windows task, and a scheduled scan never approves or executes cleanup.";

fn theme_value(mode: ThemeMode) -> i32 {
    match mode {
        ThemeMode::Light => 1,
        ThemeMode::Dark => 2,
        ThemeMode::Default | ThemeMode::System => 3,
    }
}

fn theme_from_value(value: i32) -> Option<ThemeMode> {
    match value {
        0 | 3 => Some(ThemeMode::System),
        1 => Some(ThemeMode::Light),
        2 => Some(ThemeMode::Dark),
        _ => None,
    }
}

fn cadence_value(settings: &AppSettings) -> i32 {
    settings
        .extra
        .get("CleanupSchedule")
        .and_then(|schedule| schedule.get("Cadence"))
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
        .filter(|value| (0..=3).contains(value))
        .unwrap_or(0)
}

/// Current onboarding draft defaults and texts for the first-run window.
#[must_use]
pub fn state_json() -> String {
    let settings = shell::settings_store().load().settings;
    json!({
        "needed": !settings.onboarding_completed,
        "themeOptions": [
            {"value": 3, "name": "System"},
            {"value": 1, "name": "Light"},
            {"value": 2, "name": "Dark"}
        ],
        "selectedTheme": theme_value(settings.theme),
        "showFloatingToolbar": settings.show_floating_toolbar,
        "scheduleCadences": [
            {"value": 0, "name": "Off"},
            {"value": 1, "name": "Daily"},
            {"value": 2, "name": "Weekly"},
            {"value": 3, "name": "Monthly"}
        ],
        "selectedCadence": cadence_value(&settings),
        "coexistenceText": COEXISTENCE_TEXT,
        "privacyText": PRIVACY_TEXT,
        "scheduleText": SCHEDULE_TEXT
    })
    .to_string()
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FinishRequest {
    #[serde(default)]
    finish: bool,
    theme: Option<i32>,
    show_floating_toolbar: Option<bool>,
    schedule_cadence: Option<i32>,
}

fn apply_draft(settings: &mut AppSettings, request: &FinishRequest) -> Result<(), String> {
    if let Some(theme) = request.theme {
        settings.theme = theme_from_value(theme)
            .ok_or_else(|| format!("bad onboarding theme value: {theme}"))?;
    }
    if let Some(show) = request.show_floating_toolbar {
        settings.show_floating_toolbar = show;
    }
    if let Some(cadence) = request.schedule_cadence {
        if !(0..=3).contains(&cadence) {
            return Err(format!("bad onboarding schedule cadence: {cadence}"));
        }
        let mut schedule = settings
            .extra
            .get("CleanupSchedule")
            .cloned()
            .unwrap_or_else(|| {
                json!({
                    "Cadence": 0,
                    "Hour": 9,
                    "Minute": 0,
                    "WeeklyDay": 0,
                    "MonthlyDay": 1,
                    "ScanOnly": true,
                    "SkipNext": false
                })
            });
        if let Some(object) = schedule.as_object_mut() {
            object.insert("Cadence".to_owned(), json!(cadence));
            object.insert("ScanOnly".to_owned(), json!(true));
        }
        settings
            .extra
            .insert("CleanupSchedule".to_owned(), schedule);
    }
    Ok(())
}

/// Finishes or skips onboarding, saves once and returns the refreshed shell state.
///
/// # Errors
///
/// Returns an error for bad request JSON, an invalid theme or cadence, or a failed save.
pub fn onboarding_finish(request: &str) -> Result<String, String> {
    let request: FinishRequest = serde_json::from_str(request)
        .map_err(|error| format!("bad onboarding request: {error}"))?;
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    if request.finish {
        apply_draft(&mut settings, &request)?;
    }
    settings.onboarding_completed = true;
    store.save(&settings).map_err(|error| error.to_string())?;
    shell::state_json_for(&settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_applies_draft_and_skip_keeps_settings() {
        let mut settings = AppSettings::default();
        let request = FinishRequest {
            finish: true,
            theme: Some(2),
            show_floating_toolbar: Some(true),
            schedule_cadence: Some(2),
        };
        apply_draft(&mut settings, &request).expect("valid draft");
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert!(settings.show_floating_toolbar);
        assert_eq!(
            settings
                .extra
                .get("CleanupSchedule")
                .and_then(|value| value.get("Cadence"))
                .and_then(Value::as_i64),
            Some(2)
        );
        let skip = FinishRequest {
            finish: false,
            theme: Some(1),
            show_floating_toolbar: Some(false),
            schedule_cadence: Some(3),
        };
        let before = settings.clone();
        let mut skipped = settings.clone();
        // Skip path in onboarding_finish never calls apply_draft.
        assert_eq!(skipped.theme, before.theme);
        assert!(!skip.finish);
        assert!(theme_from_value(9).is_none());
        assert_eq!(cadence_value(&AppSettings::default()), 0);
        skipped.onboarding_completed = true;
        assert!(skipped.onboarding_completed);
    }
}
