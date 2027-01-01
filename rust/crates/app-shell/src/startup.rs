// SPDX-License-Identifier: GPL-3.0-or-later
//! Startup and boot-time shell commands (card V10-R3-02): read the real startup entries and boot
//! diagnostics, filter them, keep the baseline in settings and show honest empty/unavailable
//! states. This page never writes startup entries; toggling is deferred to the review plan
//! executor (card V10-R4-05).

use std::sync::{Mutex, MutexGuard};

use fpm_system::{
    BootTimeReport, FILTERS, HISTORY_DEPTH, SOURCE_TEXT, StartupApp, StartupSource, baseline_ids,
    baseline_status, build_report, can_toggle, filter_apps, header_text, impact_text,
    publisher_text, signature_text, source_text, toggle_message,
};
use serde_json::{Value, json};

struct Session {
    apps: Vec<StartupApp>,
    boot: BootTimeReport,
    boot_loaded: bool,
    filter: String,
}

/// Shell state shared by the Startup page commands.
pub struct StartupState {
    inner: Mutex<Session>,
}

impl Default for StartupState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                apps: Vec::new(),
                boot: BootTimeReport::empty(),
                boot_loaded: false,
                filter: "All".to_owned(),
            }),
        }
    }
}

impl StartupState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The startup state is unavailable. Restart the app.".to_owned())
    }
}

fn read_apps() -> Vec<StartupApp> {
    #[cfg(windows)]
    {
        fpm_system::read_startup_apps()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn read_boot() -> BootTimeReport {
    #[cfg(windows)]
    let result = fpm_system::read_boot_time();
    #[cfg(not(windows))]
    let result = fpm_system::BootTimeRead {
        samples: Vec::new(),
        error: Some("Unavailable: boot time is only available on Windows.".to_owned()),
    };
    build_report(
        Some(&result.samples),
        HISTORY_DEPTH,
        result.error.as_deref(),
    )
}

fn row_json(app: &StartupApp) -> Value {
    json!({
        "id": app.id,
        "name": app.name,
        "command": app.command,
        "sourceText": source_text(app.source),
        "publisherText": publisher_text(app),
        "signatureText": signature_text(app),
        "impactText": impact_text(app),
        "canToggle": can_toggle(app),
        "isEnabled": app.is_enabled,
        "isSystem": app.is_system
    })
}

fn boot_json(report: &BootTimeReport) -> Value {
    let samples: Vec<Value> = report
        .samples
        .iter()
        .map(|sample| {
            json!({
                "timestampText": sample.timestamp_text(),
                "secondsText": sample.seconds_text()
            })
        })
        .collect();
    json!({
        "statusText": report.message,
        "availabilityText": report.availability.text(),
        "lastBootText": report.last_boot_text(),
        "averageText": report.average_text(),
        "trendText": report.trend_text(),
        "hasSamples": report.has_samples(),
        "sourceText": SOURCE_TEXT,
        "samples": samples
    })
}

fn baseline_for(settings: &fpm_settings::AppSettings) -> Option<Vec<String>> {
    settings
        .startup_baseline_initialized
        .then(|| settings.startup_baseline_ids.clone())
}

fn payload(session: &Session, settings: &fpm_settings::AppSettings, status: &str) -> String {
    let baseline = baseline_for(settings);
    let visible = filter_apps(&session.apps, Some(&session.filter), baseline.as_deref());
    let rows: Vec<Value> = visible.iter().map(row_json).collect();
    let enabled_count = session.apps.iter().filter(|app| app.is_enabled).count();
    json!({
        "headerText": header_text(enabled_count, &session.boot.last_boot_text()),
        "filters": FILTERS,
        "filter": session.filter,
        "enabledCount": enabled_count,
        "totalCount": session.apps.len(),
        "statusMessage": status,
        "rows": rows,
        "boot": boot_json(&session.boot)
    })
    .to_string()
}

/// Reads startup entries and, on the first read, records the baseline ids in settings. Also reads
/// boot time once; the boot card has its own refresh command.
///
/// # Errors
///
/// Returns a message when the state lock or settings cannot be read or saved.
pub fn startup_refresh(state: &StartupState) -> Result<String, String> {
    let apps = read_apps();
    let boot = read_boot();
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    let mut notice = String::new();
    if !settings.startup_baseline_initialized {
        settings.startup_baseline_ids = baseline_ids(&apps);
        settings.startup_baseline_initialized = true;
        if let Err(error) = store.save(&settings) {
            notice = format!("Could not save the startup baseline: {error}");
        }
    }
    let mut session = state.lock()?;
    session.apps = apps;
    session.boot = boot;
    session.boot_loaded = true;
    "All".clone_into(&mut session.filter);
    Ok(payload(&session, &settings, &notice))
}

/// Applies one filter to the held startup list without reading Windows again.
///
/// `request` is JSON `{filter}` with one of `All`, `Enabled`, `Disabled` or `New`.
///
/// # Errors
///
/// Returns a message for invalid request JSON, an unknown filter or no startup read yet.
pub fn startup_filter(state: &StartupState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid filter request: {err}"))?;
    let filter = request
        .get("filter")
        .and_then(Value::as_str)
        .ok_or_else(|| "No startup filter was given.".to_owned())?;
    if !FILTERS.contains(&filter) {
        return Err(format!("Unknown startup filter {filter}."));
    }
    let mut session = state.lock()?;
    if !session.boot_loaded {
        return Err("Refresh the startup list first.".to_owned());
    }
    filter.clone_into(&mut session.filter);
    let settings = crate::shell::settings_store().load().settings;
    Ok(payload(&session, &settings, ""))
}

/// Records the current startup entries as the baseline, so later entries show as New.
///
/// # Errors
///
/// Returns a message when the state lock or settings cannot be read or saved.
pub fn startup_set_baseline(state: &StartupState) -> Result<String, String> {
    let session = state.lock()?;
    if !session.boot_loaded {
        return Err("Refresh the startup list first.".to_owned());
    }
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    settings.startup_baseline_ids = baseline_ids(&session.apps);
    settings.startup_baseline_initialized = true;
    store
        .save(&settings)
        .map_err(|error| format!("Could not save the startup baseline: {error}"))?;
    Ok(payload(&session, &settings, baseline_status()))
}

#[cfg(windows)]
fn apply_toggle(app: &StartupApp, enabled: bool) -> Result<(), String> {
    match app.source {
        StartupSource::RegistryCurrentUser | StartupSource::RegistryLocalMachine => {
            let approved = if app.location.to_ascii_lowercase().contains("wow6432node") {
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32"
            } else {
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
            };
            let hive = if app.scope == "HKCU" {
                fpm_win::RegHive::CurrentUser
            } else {
                fpm_win::RegHive::LocalMachine
            };
            let mut blob = [0_u8; 12];
            blob[0] = if enabled { 0x02 } else { 0x03 };
            fpm_win::registry_set_binary(hive, approved, &app.entry_name, &blob).map_err(|error| {
                match error {
                    fpm_win::WinError::Os(5) => {
                        "Access denied. Restart FPM as administrator to change this entry."
                            .to_owned()
                    }
                    other => format!("Could not change {}: {other}", app.name),
                }
            })
        }
        StartupSource::StartupFolder => {
            let path = app.command.as_str();
            let lower = path.to_ascii_lowercase();
            let is_disabled = lower.ends_with(".disabled");
            if enabled && is_disabled {
                let restored = &path[..path.len() - ".disabled".len()];
                std::fs::rename(path, restored)
                    .map_err(|error| format!("Could not enable {}: {error}", app.name))
            } else if !enabled && !is_disabled {
                let target = format!("{path}.disabled");
                std::fs::rename(path, &target)
                    .map_err(|error| format!("Could not disable {}: {error}", app.name))
            } else {
                Ok(())
            }
        }
        StartupSource::TaskScheduler => {
            Err("Task Scheduler entries are not changed from this page yet.".to_owned())
        }
    }
}

#[cfg(not(windows))]
fn apply_toggle(_app: &StartupApp, _enabled: bool) -> Result<(), String> {
    Err("Startup entries can only be changed on Windows.".to_owned())
}

/// Enables or disables one startup entry (`request` is JSON `{id, enabled}`).
///
/// # Errors
///
/// Returns a message for invalid request JSON, an unknown entry or no startup read yet.
pub fn startup_toggle(state: &StartupState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid toggle request: {err}"))?;
    let id = request
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "No startup entry was given.".to_owned())?;
    let enabled = request
        .get("enabled")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No enabled state was given.".to_owned())?;
    let mut session = state.lock()?;
    if !session.boot_loaded {
        return Err("Refresh the startup list first.".to_owned());
    }
    let Some(app) = session.apps.iter().find(|app| app.id == id).cloned() else {
        return Err(
            "That startup entry is no longer in the list. Refresh and try again.".to_owned(),
        );
    };
    if !can_toggle(&app) {
        return Err("Built-in Windows tasks cannot be changed here.".to_owned());
    }
    let settings = crate::shell::settings_store().load().settings;
    match apply_toggle(&app, enabled) {
        Ok(()) => {
            session.apps = read_apps();
            Ok(payload(
                &session,
                &settings,
                &toggle_message(&app.name, enabled),
            ))
        }
        Err(message) => Ok(payload(&session, &settings, &message)),
    }
}

/// Re-reads the Windows boot diagnostics events and returns the updated boot card and header.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn startup_refresh_boot(state: &StartupState) -> Result<String, String> {
    let report = read_boot();
    let mut session = state.lock()?;
    session.boot = report;
    session.boot_loaded = true;
    let enabled_count = session.apps.iter().filter(|app| app.is_enabled).count();
    Ok(json!({
        "headerText": header_text(enabled_count, &session.boot.last_boot_text()),
        "boot": boot_json(&session.boot)
    })
    .to_string())
}

#[cfg(test)]
mod tests {
    use super::{boot_json, row_json};
    use fpm_system::{
        BootPerformanceSample, BootTimeReport, StartupApp, StartupSource, build_report,
    };

    #[test]
    fn row_payload_carries_oracle_labels() {
        let mut app = StartupApp::new(
            "run:HKCU:One".to_owned(),
            "One".to_owned(),
            "C:\\Tools\\One.exe".to_owned(),
            true,
            StartupSource::RegistryCurrentUser,
            "HKCU".to_owned(),
            "Run".to_owned(),
            "One".to_owned(),
        );
        app.is_system = false;
        let value = row_json(&app);
        assert_eq!(value["sourceText"], "User registry (Run)");
        assert_eq!(value["publisherText"], "Publisher: Unavailable");
        assert_eq!(value["signatureText"], "Signature: Unverified");
        assert_eq!(value["impactText"], "Startup impact: Impact not measured");
        assert_eq!(value["canToggle"], true);
        assert_eq!(value["isEnabled"], true);
    }

    #[test]
    fn boot_payload_reports_measured_and_unavailable_states() {
        let measured = build_report(
            Some(&[BootPerformanceSample {
                timestamp: "2026-11-29 08:00".to_owned(),
                boot_milliseconds: 25_000,
            }]),
            5,
            None,
        );
        let value = boot_json(&measured);
        assert_eq!(value["availabilityText"], "Measured");
        assert_eq!(value["lastBootText"], "Last boot 25.0 s · 2026-11-29 08:00");
        assert_eq!(value["samples"][0]["secondsText"], "25.0 s");
        let unavailable = BootTimeReport {
            availability: fpm_system::BootTimeAvailability::Unavailable,
            samples: Vec::new(),
            message: "Windows did not expose boot diagnostics events: Access is denied.".to_owned(),
        };
        let value = boot_json(&unavailable);
        assert_eq!(value["availabilityText"], "Unavailable");
        assert_eq!(value["hasSamples"], false);
        assert!(
            value["statusText"]
                .as_str()
                .expect("text")
                .contains("Access is denied")
        );
    }
}
