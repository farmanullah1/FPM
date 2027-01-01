// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only maintenance readiness report (port of C# `MaintenanceReadinessService`):
//! data folder writability, system drive headroom, helper presence, cleanup rule catalog and
//! configuration registry access. Nothing here deletes user files or changes settings.

use fpm_cleanup::RuleCatalog;
use fpm_core::format_bytes;
use serde_json::{Value, json};

const MIN_FREE_BYTES: u64 = 100 * 1024 * 1024;
const READINESS_SUBKEY: &str = r"Software\FPM";

struct ReadinessItem {
    name: &'static str,
    category: &'static str,
    passed: bool,
    details: String,
}

fn item(
    name: &'static str,
    category: &'static str,
    passed: bool,
    details: String,
) -> ReadinessItem {
    ReadinessItem {
        name,
        category,
        passed,
        details,
    }
}

fn check_data_folder() -> ReadinessItem {
    let folder = crate::shell::data_dir();
    let probe = folder.join(".readiness_probe");
    let result = std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::write(&probe, "OK"))
        .and_then(|()| std::fs::remove_file(&probe));
    match result {
        Ok(()) => item(
            "Data Folder Writability",
            "Storage",
            true,
            format!("Writable: {}", folder.display()),
        ),
        Err(error) => item(
            "Data Folder Writability",
            "Storage",
            false,
            format!("Failed to write to data folder: {error}"),
        ),
    }
}

fn system_root() -> String {
    std::env::var("SystemRoot")
        .ok()
        .and_then(|path| {
            let mut chars = path.chars();
            let drive = chars.next()?;
            let colon = chars.next()?;
            if colon == ':' {
                Some(format!("{drive}:\\"))
            } else {
                None
            }
        })
        .unwrap_or_else(|| "C:\\".to_owned())
}

#[cfg(windows)]
fn check_drive_headroom() -> ReadinessItem {
    let root = system_root();
    match fpm_win::available_free_space(&root) {
        Ok(free) => item(
            "System Drive Headroom",
            "Storage",
            free >= MIN_FREE_BYTES,
            format!(
                "{} free on {root}",
                format_bytes(i64::try_from(free).unwrap_or(i64::MAX))
            ),
        ),
        Err(error) => item("System Drive Headroom", "Storage", false, error.to_string()),
    }
}

#[cfg(not(windows))]
fn check_drive_headroom() -> ReadinessItem {
    item(
        "System Drive Headroom",
        "Storage",
        false,
        "Unavailable: drive headroom is measured only on Windows.".to_owned(),
    )
}

fn check_helper() -> ReadinessItem {
    let exists = crate::helper_bridge::available();
    let details = if exists {
        "fpm-helper.exe detected and ready".to_owned()
    } else {
        "fpm-helper.exe not found in the application folder".to_owned()
    };
    item("Helper Subsystem", "Elevation", exists, details)
}

fn check_rules() -> ReadinessItem {
    match RuleCatalog::from_environment() {
        Ok(catalog) => {
            let count = catalog.rules().len();
            let passed = count > 0;
            let details = if passed {
                format!("{count} active cleanup rules loaded")
            } else {
                "No cleanup rules loaded in catalog".to_owned()
            };
            item("Rule Pack Integrity", "Cleanup Engine", passed, details)
        }
        Err(error) => item(
            "Rule Pack Integrity",
            "Cleanup Engine",
            false,
            error.to_string(),
        ),
    }
}

#[cfg(windows)]
fn check_registry() -> ReadinessItem {
    use fpm_win::{RegHive, RegistryData, registry_delete_value, registry_write_value};
    let probe = "OK".to_owned();
    match registry_write_value(
        RegHive::CurrentUser,
        READINESS_SUBKEY,
        ".readiness_probe",
        &RegistryData::String(probe),
    ) {
        Ok(()) => {
            let _ =
                registry_delete_value(RegHive::CurrentUser, READINESS_SUBKEY, ".readiness_probe");
            item(
                "Configuration Registry",
                "System",
                true,
                r"HKCU\Software\FPM accessible".to_owned(),
            )
        }
        Err(error) => item("Configuration Registry", "System", false, error.to_string()),
    }
}

#[cfg(not(windows))]
fn check_registry() -> ReadinessItem {
    item(
        "Configuration Registry",
        "System",
        false,
        "Unavailable: the configuration registry is checked only on Windows.".to_owned(),
    )
}

fn summary_text(total: usize, failed: usize) -> String {
    if failed == 0 {
        format!("All {total} readiness checks passed. FPM subsystems are operating normally.")
    } else {
        format!("{failed} readiness check(s) flagged issues.")
    }
}

/// Runs the five checks and returns the C#-shaped JSON report.
#[must_use]
pub fn readiness_json() -> String {
    let checks = [
        check_data_folder(),
        check_drive_headroom(),
        check_helper(),
        check_rules(),
        check_registry(),
    ];
    let failed = checks.iter().filter(|check| !check.passed).count();
    let total = checks.len();
    let rows: Vec<Value> = checks
        .iter()
        .map(|check| {
            json!({
                "name": check.name,
                "category": check.category,
                "passed": check.passed,
                "details": check.details
            })
        })
        .collect();
    json!({
        "isReady": failed == 0,
        "checks": rows,
        "summary": summary_text(total, failed)
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::summary_text;

    #[test]
    fn summary_matches_oracle_wording() {
        assert_eq!(
            summary_text(5, 0),
            "All 5 readiness checks passed. FPM subsystems are operating normally."
        );
        assert_eq!(summary_text(5, 2), "2 readiness check(s) flagged issues.");
    }
}
