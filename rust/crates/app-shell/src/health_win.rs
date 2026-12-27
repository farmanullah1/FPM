// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows-specific read-only readers for the Home health check (card V10-R3-05): PC readings,
//! installed apps registry enumeration, usage traces and startup counts.

use std::collections::BTreeSet;
use std::path::Path;

use fpm_system::{PcDriveReading, PcInformationInput, PcMemoryReading};

use crate::health_data::AppsReading;

pub(crate) fn pc_input() -> PcInformationInput {
    #[cfg(windows)]
    {
        let drives = fpm_system::fixed_drive_snapshots().map(|drives| {
            drives
                .into_iter()
                .map(|drive| PcDriveReading {
                    name: drive.name,
                    free_bytes: drive.free_bytes,
                    total_bytes: drive.total_bytes,
                })
                .collect::<Vec<_>>()
        });
        let memory = fpm_system::read_memory_snapshot().map(|snapshot| {
            Some(PcMemoryReading {
                total_physical_bytes: snapshot.total_physical_bytes,
                load_percent: snapshot.load_percent,
            })
        });
        let boot = fpm_system::read_boot_time();
        let report = fpm_system::build_report(
            Some(&boot.samples),
            fpm_system::HISTORY_DEPTH,
            boot.error.as_deref(),
        );
        let boot_last_ms = match (report.last_seconds(), boot.error) {
            (Some(seconds), _) => Ok(Some(seconds * 1000.0)),
            (None, Some(error)) => Err(error),
            (None, None) => Ok(None),
        };
        PcInformationInput {
            drives,
            memory,
            boot_last_ms,
            temperature_max_c: Ok(None),
        }
    }
    #[cfg(not(windows))]
    {
        PcInformationInput::unavailable(&["Health check readings are only available on Windows."])
    }
}

#[cfg(windows)]
pub(crate) fn read_installed_apps() -> Result<AppsReading, String> {
    use fpm_win::RegHive;
    let scopes = [
        (
            RegHive::LocalMachine,
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            RegHive::LocalMachine,
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
        (
            RegHive::CurrentUser,
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        ),
    ];
    let mut seen = BTreeSet::new();
    let mut reading = AppsReading::default();
    for (hive, root) in scopes {
        let subkeys = fpm_win::registry_subkeys(hive, root).map_err(|error| error.to_string())?;
        for subkey in subkeys {
            let path = format!("{root}\\{subkey}");
            let name = fpm_win::registry_string(hive, &path, "DisplayName")
                .ok()
                .flatten()
                .unwrap_or_default();
            if name.trim().is_empty() {
                continue;
            }
            if fpm_win::registry_dword(hive, &path, "SystemComponent")
                .ok()
                .flatten()
                == Some(1)
            {
                continue;
            }
            let parent = fpm_win::registry_string(hive, &path, "ParentKeyName")
                .ok()
                .flatten()
                .unwrap_or_default();
            if !parent.trim().is_empty() {
                continue;
            }
            let release = fpm_win::registry_string(hive, &path, "ReleaseType")
                .ok()
                .flatten()
                .unwrap_or_default();
            if release.to_lowercase().contains("update")
                || release.to_lowercase().contains("hotfix")
            {
                continue;
            }
            let version = fpm_win::registry_string(hive, &path, "DisplayVersion")
                .ok()
                .flatten()
                .unwrap_or_default();
            if !seen.insert(format!(
                "{}|{}",
                name.to_lowercase(),
                version.to_lowercase()
            )) {
                continue;
            }
            let kb = fpm_win::registry_dword(hive, &path, "EstimatedSize")
                .ok()
                .flatten()
                .unwrap_or(0);
            let bytes = i64::from(kb) * 1024;
            reading.count += 1;
            if bytes > 0 {
                let better = reading
                    .largest
                    .as_ref()
                    .is_none_or(|(_, largest)| bytes > *largest);
                if better {
                    reading.largest = Some((name, bytes));
                }
            }
        }
    }
    Ok(reading)
}

#[cfg(not(windows))]
pub(crate) fn read_installed_apps() -> Result<AppsReading, String> {
    Err("Installed apps are only available on Windows.".to_owned())
}

#[cfg(windows)]
pub(crate) fn read_usage_traces() -> Result<(usize, usize, usize), String> {
    let recent_dir = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .map(|base| base.join("Microsoft").join("Windows").join("Recent"));
    let Some(recent_dir) = recent_dir else {
        return Err("APPDATA is not set.".to_owned());
    };
    let recent = count_files(&recent_dir)?;
    let jump = count_files(&recent_dir.join("AutomaticDestinations"))?;
    let values = fpm_win::registry_string_values(
        fpm_win::RegHive::CurrentUser,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\RunMRU",
    )
    .map_err(|error| error.to_string())?;
    let run = values
        .iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case("MRUList"))
        .count();
    Ok((recent, jump, run))
}

#[cfg(not(windows))]
pub(crate) fn read_usage_traces() -> Result<(usize, usize, usize), String> {
    Err("Usage traces are only available on Windows.".to_owned())
}

#[cfg(windows)]
fn count_files(dir: &Path) -> Result<usize, String> {
    match std::fs::read_dir(dir) {
        Ok(entries) => {
            let mut count = 0_usize;
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|kind| kind.is_file()) {
                    count += 1;
                }
            }
            Ok(count)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error.to_string()),
    }
}

#[allow(clippy::unnecessary_wraps)]
pub(crate) fn read_startup_counts() -> Result<(usize, usize), String> {
    #[cfg(windows)]
    {
        let apps = fpm_system::read_startup_apps();
        let enabled = apps.iter().filter(|app| app.is_enabled).count();
        Ok((enabled, apps.len()))
    }
    #[cfg(not(windows))]
    {
        Err("Startup entries are only available on Windows.".to_owned())
    }
}
