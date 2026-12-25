// SPDX-License-Identifier: GPL-3.0-or-later
//! Startup and boot-time shell commands (card V10-R3-02): read the real startup entries and boot
//! diagnostics, filter them, keep the baseline in settings and show honest empty/unavailable
//! states. This page never writes startup entries; toggling is deferred to the review plan
//! executor (card V10-R4-05).

use std::sync::{Mutex, MutexGuard};

use fpm_system::{
    BootTimeReport, FILTERS, HISTORY_DEPTH, SOURCE_TEXT, StartupApp, baseline_ids, baseline_status,
    build_report, can_toggle, filter_apps, header_text, impact_text, publisher_text,
    signature_text, source_text,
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
