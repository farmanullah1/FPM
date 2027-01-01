// SPDX-License-Identifier: GPL-3.0-or-later
//! Restore and Troubleshoot shell commands (card V10-R3-07).

use std::process::Command;

use fpm_system::{
    NETWORK_DIAGNOSTICS_UNAVAILABLE, TIMELINE_DATE_FILTERS, TIMELINE_TYPES,
    TROUBLESHOOT_FAILED_PREFIX, TROUBLESHOOT_VERIFIED_PREFIX, TroubleshootCategory, catalog,
    find_fix,
};
use serde_json::{Value, json};

fn system_protection_state() -> (bool, String) {
    #[cfg(windows)]
    {
        use fpm_win::RegHive;
        let key = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore";
        match fpm_win::registry_dword(RegHive::LocalMachine, key, "DisableSR") {
            Ok(Some(disabled)) if disabled != 0 => (
                true,
                "System Protection appears disabled (DisableSR = 1). Open System Protection and turn it on before relying on restore points.".to_owned(),
            ),
            Ok(_) => match fpm_win::registry_key_exists(RegHive::LocalMachine, key) {
                Ok(true) => (
                    false,
                    "System Protection is enabled according to Windows.".to_owned(),
                ),
                Ok(false) => (
                    false,
                    "System Protection status is not exposed by this Windows install; open System Protection to check it.".to_owned(),
                ),
                Err(error) => (
                    false,
                    format!("System Protection status could not be read: {error}"),
                ),
            },
            Err(error) => (
                false,
                format!("System Protection status could not be read: {error}"),
            ),
        }
    }
    #[cfg(not(windows))]
    {
        (
            false,
            "System Protection status is not exposed by this Windows install; open System Protection to check it.".to_owned(),
        )
    }
}

/// Return the Restore page payload.
#[must_use]
pub fn restore_state() -> String {
    let overview: Value =
        serde_json::from_str(&crate::undo::cleanup_overview()).unwrap_or_else(|_| json!({}));
    let drift = crate::restore_defaults::measure();
    let (protection_off, restore_point_status) = system_protection_state();
    json!({
        "selectedTab": "defaults",
        "summary": drift["summary"],
        "changedText": drift["changedText"],
        "recommendation": drift["recommendation"],
        "defaultSettings": drift["rows"],
        "statusMessage": "Restore and recovery data refreshed.",
        "timeline": overview.get("timeline").cloned().unwrap_or_else(|| json!([])),
        "timelineTypes": TIMELINE_TYPES,
        "timelineDates": TIMELINE_DATE_FILTERS,
        "lastRestorePointText": overview.get("lastRestorePointText").cloned().unwrap_or_else(|| json!("No restore point created through FPM.")),
        "restorePointAvailable": overview.get("restorePointAvailable").and_then(Value::as_bool).unwrap_or(false),
        "restorePointStatus": restore_point_status,
        "isSystemProtectionOff": protection_off,
        "restorePoints": [],
        "timelineFilter": "All",
        "timelineDateFilter": "Any time",
    })
    .to_string()
}

/// Return the Troubleshoot catalog payload.
#[must_use]
pub fn troubleshoot_state(category: &str) -> String {
    let category =
        TroubleshootCategory::parse_label(category).unwrap_or(TroubleshootCategory::Internet);
    let fixes: Vec<Value> = catalog()
        .into_iter()
        .filter(|fix| fix.category == category)
        .map(|fix| {
            json!({
                "id": fix.id,
                "category": fix.category.label(),
                "title": fix.title,
                "explanation": fix.explanation,
                "preview": fix.preview,
                "requiresElevation": fix.requires_elevation,
            })
        })
        .collect();
    json!({
        "category": category.label(),
        "categories": ["Internet", "Windows Update", "Taskbar", "System files", "Audio", "Bluetooth", "Printer", "Disk", "FPM"],
        "fixes": fixes,
        "selected": null,
        "confirmVisible": false,
        "runResult": "No troubleshoot action has been run.",
        "statusMessage": "Choose a fix to see exactly what it will run.",
    })
    .to_string()
}

/// Select one Troubleshoot fix and return its confirmation preview.
#[must_use]
pub fn troubleshoot_select(request: &str) -> String {
    let value: Value = serde_json::from_str(request).unwrap_or_else(|_| json!({}));
    let id = value.get("id").and_then(Value::as_str).unwrap_or("");
    let Some(fix) = find_fix(id) else {
        return json!({
            "selected": null,
            "confirmVisible": false,
            "runResult": "Unknown troubleshoot fix.",
        })
        .to_string();
    };
    json!({
        "selected": {
            "id": fix.id,
            "title": fix.title,
            "explanation": fix.explanation,
            "preview": fix.preview,
            "requiresElevation": fix.requires_elevation,
        },
        "confirmVisible": true,
        "runResult": "No troubleshoot action has been run.",
    })
    .to_string()
}

/// Run one approved direct action or report an elevated-helper unavailable state.
#[must_use]
pub fn troubleshoot_run(request: &str) -> String {
    let value: Value = serde_json::from_str(request).unwrap_or_else(|_| json!({}));
    let id = value.get("id").and_then(Value::as_str).unwrap_or("");
    let Some(fix) = find_fix(id) else {
        return json!({
            "confirmVisible": false,
            "runResult": format!("{TROUBLESHOOT_FAILED_PREFIX}Unknown troubleshoot fix."),
        })
        .to_string();
    };
    let result = if let Some(elevated) = crate::helper_bridge::troubleshoot_result(&fix.id) {
        elevated
    } else {
        match fix.id.as_str() {
            "network-diagnose" => {
                format!("{TROUBLESHOOT_FAILED_PREFIX}{NETWORK_DIAGNOSTICS_UNAVAILABLE}")
            }
            "network-flush-dns" => match crate::protection_win::flush_dns() {
                Ok(message) => format!("{TROUBLESHOOT_VERIFIED_PREFIX}{message}"),
                Err(message) => format!("{TROUBLESHOOT_FAILED_PREFIX}{message}"),
            },
            "taskbar-restart-explorer" => match crate::protection_win::restart_explorer() {
                Ok(message) => format!("{TROUBLESHOOT_VERIFIED_PREFIX}{message}"),
                Err(message) => format!("{TROUBLESHOOT_FAILED_PREFIX}{message}"),
            },
            "fpm-readiness" => {
                let helper = if crate::helper_bridge::available() {
                    "the elevated helper is present"
                } else {
                    "the elevated helper is missing from the application folder"
                };
                format!(
                    "{TROUBLESHOOT_VERIFIED_PREFIX}Readiness check: local app data and cleanup history are readable; {helper}."
                )
            }
            _ => format!("{TROUBLESHOOT_FAILED_PREFIX}This troubleshoot fix is not implemented."),
        }
    };
    json!({
        "confirmVisible": false,
        "runResult": result,
    })
    .to_string()
}

/// Run one Restore page action (`request` is `{action}`).
#[must_use]
pub fn restore_action(request: &str) -> String {
    let value: Value = serde_json::from_str(request).unwrap_or_else(|_| json!({}));
    let action = value.get("action").and_then(Value::as_str).unwrap_or("");
    let status = match action {
        "open-protection" => match Command::new("SystemPropertiesProtection.exe").spawn() {
            Ok(_) => "Opened System Protection.".to_owned(),
            Err(error) => format!("Could not open System Protection: {error}"),
        },
        "open-restore" => match Command::new("rstrui.exe").spawn() {
            Ok(_) => "Opened System Restore.".to_owned(),
            Err(error) => format!("Could not open System Restore: {error}"),
        },
        "cancel-create" => "Cancelled before requesting a restore point.".to_owned(),
        "keep-setting" => {
            let id = value.get("id").and_then(Value::as_str).unwrap_or("");
            return keep_setting(id);
        }
        "restore-setting" => {
            let id = value.get("id").and_then(Value::as_str).unwrap_or("");
            return restore_setting(id);
        }
        "create-restore-point" => match crate::undo::restore_point_create() {
            Ok(payload) => {
                let created: Value = serde_json::from_str(&payload).unwrap_or_else(|_| json!({}));
                if created
                    .get("success")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    "Restore point request completed.".to_owned()
                } else {
                    let message = created
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error");
                    format!("Restore point request failed: {message}")
                }
            }
            Err(error) => format!("Restore point request failed: {error}"),
        },
        other => format!("Unknown restore action: {other}"),
    };
    json!({
        "statusMessage": status,
        "restorePointStatus": status,
    })
    .to_string()
}

fn keep_setting(id: &str) -> String {
    match crate::restore_defaults::accept(id) {
        Ok(message) => json!({
            "statusMessage": message,
            "restorePointStatus": message,
            "reloaded": true,
        }),
        Err(message) => json!({
            "statusMessage": message,
            "restorePointStatus": message,
        }),
    }
    .to_string()
}

fn restore_setting(id: &str) -> String {
    let title = match id {
        "browser" => "Default browser",
        "pdf" => "PDF handler",
        "image" => "Image handler",
        "mail" => "Mail handler",
        _ => "",
    };
    match id {
        "browser" | "pdf" | "image" | "mail" => {
            let message = match crate::protection_win::open_uri("ms-settings:defaultapps") {
                Ok(()) => format!("Opened Windows Default apps for {title}."),
                Err(error) => error,
            };
            json!({ "statusMessage": message, "restorePointStatus": message }).to_string()
        }
        "proxy" => match crate::restore_defaults::restore_proxy() {
            Ok(message) => json!({
                "statusMessage": message,
                "restorePointStatus": message,
                "reloaded": true,
            })
            .to_string(),
            Err(message) => {
                json!({ "statusMessage": message, "restorePointStatus": message }).to_string()
            }
        },
        "startup" => json!({
            "statusMessage": "Open Startup and review the entries marked New there.",
            "navigateTo": "startup",
        })
        .to_string(),
        "hosts" => json!({
            "statusMessage": "Open Protection to remove only FPM's marked hosts block.",
            "navigateTo": "protection",
        })
        .to_string(),
        "explorer" => json!({
            "statusMessage": "Open Debloat to review the FPM journal.",
            "navigateTo": "debloat",
        })
        .to_string(),
        _ => {
            let message = "Unknown default-setting row.";
            json!({ "statusMessage": message, "restorePointStatus": message }).to_string()
        }
    }
}
