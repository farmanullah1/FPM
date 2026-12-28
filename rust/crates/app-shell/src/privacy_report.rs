// SPDX-License-Identifier: GPL-3.0-or-later
//! Privacy & data report command (card V10-R3-11): the real FPM data paths, their measured
//! size and file count, and the oracle statements about network use and stored data.

use std::path::Path;

use fpm_system::{
    DataLocation, DataLocationStatus, INSTALLED_MODE_REASON, INSTALLED_MODE_TEXT, NETWORK_TEXT,
    NOT_STORED_TEXT, PrivacyReport, describe_locations,
};
use serde_json::json;

use crate::shell;

fn measure_folder(path: &Path) -> Result<(i64, i64), String> {
    let mut bytes = 0_i64;
    let mut files = 0_i64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if dir == path => return Err(error.to_string()),
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                bytes += i64::try_from(meta.len()).unwrap_or(0);
                files += 1;
            }
        }
    }
    Ok((bytes, files))
}

fn inspect(location: &DataLocation) -> DataLocationStatus {
    let path = Path::new(&location.path);
    if !path.exists() {
        return DataLocationStatus {
            location: location.clone(),
            exists: false,
            bytes: 0,
            files: 0,
            unavailable_reason: None,
        };
    }
    let measured = if location.is_folder {
        measure_folder(path)
    } else {
        std::fs::metadata(path)
            .map(|meta| (i64::try_from(meta.len()).unwrap_or(0), 1))
            .map_err(|error| error.to_string())
    };
    match measured {
        Ok((bytes, files)) => DataLocationStatus {
            location: location.clone(),
            exists: true,
            bytes,
            files,
            unavailable_reason: None,
        },
        Err(reason) => DataLocationStatus {
            location: location.clone(),
            exists: false,
            bytes: 0,
            files: 0,
            unavailable_reason: Some(reason),
        },
    }
}

/// Builds the full Privacy & data report for the current data folder.
#[must_use]
pub fn privacy_report() -> String {
    let store = shell::settings_store();
    let settings = store.load().settings;
    let root_path = shell::data_dir();
    let root = root_path.to_string_lossy().into_owned();
    let locations = describe_locations(
        &root,
        settings.quarantine_retention_days,
        settings.quarantine_max_bytes,
    );
    let statuses: Vec<DataLocationStatus> = locations.iter().map(inspect).collect();
    let custom = std::env::var_os("FPM_DATA_DIR").is_some_and(|value| !value.is_empty());
    let report = PrivacyReport {
        data_root: root,
        mode_text: if custom {
            "Custom data folder".to_owned()
        } else {
            INSTALLED_MODE_TEXT.to_owned()
        },
        mode_reason: if custom {
            "FPM_DATA_DIR sets a custom data folder for this run.".to_owned()
        } else {
            INSTALLED_MODE_REASON.to_owned()
        },
        locations: statuses.clone(),
        network_text: NETWORK_TEXT.to_owned(),
        not_stored_text: NOT_STORED_TEXT.to_owned(),
    };
    let rows: Vec<_> = statuses
        .iter()
        .map(|status| {
            json!({
                "key": status.location.key,
                "label": status.location.label,
                "path": status.location.path,
                "isFolder": status.location.is_folder,
                "retention": status.location.retention,
                "detail": status.location.detail,
                "exists": status.exists,
                "sizeText": status.size_text(),
                "existsText": status.exists_text(),
                "unavailableReason": status.unavailable_reason
            })
        })
        .collect();
    json!({
        "dataRoot": report.data_root,
        "modeText": report.mode_text,
        "modeReason": report.mode_reason,
        "locations": rows,
        "networkText": report.network_text,
        "notStoredText": report.not_stored_text,
        "locationCountText": report.location_count_text()
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspect_reports_missing_and_measured_paths() {
        let missing = DataLocation {
            key: "logs".to_owned(),
            label: "Logs".to_owned(),
            path: "Z:\\fpm-missing-folder".to_owned(),
            is_folder: true,
            retention: String::new(),
            detail: String::new(),
        };
        let status = inspect(&missing);
        assert!(!status.exists);
        assert_eq!(status.size_text(), "Not created yet");
    }
}
