// SPDX-License-Identifier: GPL-3.0-or-later
//! Snapshot and action-log file service rooted in `<data>/android`
//! (C# `Services/Android/AndroidBackupService.cs`).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::catalog::FpmPackageCatalog;
use crate::engine::{AdbCommandExecutor, PackageEngine, PackageListProvider};
use crate::model::{AdbDevice, AdbUser};
use crate::package::{
    PackageActionRequest, PackageActionResult, PackageApplyOptions, PackageBatchResult,
};

pub use crate::selection::{
    AndroidSelectionImportResult, normalize_selection, parse_selection, selection_export_text,
};
pub use crate::snapshot::{
    AndroidPackageSnapshot, AndroidPackageSnapshotEntry, build_snapshot, hash_serial, log_lines,
    restore_requests, sanitize,
};

/// Snapshot and action-log file service rooted in `<data>/android`.
pub struct AndroidBackupService {
    backup_directory: PathBuf,
    log_file_path: PathBuf,
}

impl AndroidBackupService {
    /// Creates a service rooted at `backup_directory` and `log_file_path`.
    #[must_use]
    pub fn new(backup_directory: PathBuf, log_file_path: PathBuf) -> Self {
        Self {
            backup_directory,
            log_file_path,
        }
    }

    /// Root data folder layout used by the C# oracle.
    #[must_use]
    pub fn under_data_folder(data_folder: &Path) -> Self {
        let android = data_folder.join("android");
        Self {
            backup_directory: android.join("backups"),
            log_file_path: android.join("android_actions.log"),
        }
    }

    /// Log file path.
    #[must_use]
    pub fn log_file_path(&self) -> &Path {
        &self.log_file_path
    }

    /// Writes a snapshot and returns it.
    ///
    /// # Errors
    /// Returns an error when the backup folder or snapshot file cannot be written.
    pub fn create_snapshot(
        &self,
        device: &AdbDevice,
        user: &AdbUser,
        scan: &crate::package::PackageScan,
    ) -> Result<AndroidPackageSnapshot, String> {
        fs::create_dir_all(&self.backup_directory).map_err(|error| error.to_string())?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let millis = now.as_millis();
        let stamp = format_utc_stamp(millis);
        let created_at = format_utc_iso(millis);
        let snapshot = build_snapshot(device, user, scan, &created_at, &stamp);
        let path = self.backup_directory.join(format!("{}.json", snapshot.id));
        let text = serde_json::to_string_pretty(&snapshot).map_err(|error| error.to_string())?;
        fs::write(path, text).map_err(|error| error.to_string())?;
        Ok(snapshot)
    }

    /// Lists snapshots newest filename first, skipping unreadable files.
    #[must_use]
    pub fn list_snapshots(&self) -> Vec<AndroidPackageSnapshot> {
        let Ok(entries) = fs::read_dir(&self.backup_directory) else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
            })
            .collect();
        paths.sort_by(|left, right| right.to_string_lossy().cmp(&left.to_string_lossy()));
        paths
            .iter()
            .filter_map(|path| self.read_snapshot(path).ok())
            .collect()
    }

    /// Reads one snapshot file.
    ///
    /// # Errors
    /// Returns an error when the file cannot be read or parsed.
    pub fn read_snapshot(&self, path: &Path) -> Result<AndroidPackageSnapshot, String> {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }

    /// Restores a snapshot through the package engine and appends the action log.
    ///
    /// # Errors
    /// Returns an error when the action log cannot be written.
    pub fn restore_snapshot(
        &self,
        engine: &mut PackageEngine<'_>,
        device: &AdbDevice,
        user: &AdbUser,
        snapshot: &AndroidPackageSnapshot,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<PackageBatchResult, String> {
        let requests = restore_requests(snapshot);
        let result = engine.apply(
            device,
            user.id,
            &requests,
            &PackageApplyOptions::default(),
            is_cancelled,
        );
        self.append_log(device, user, &result.results)?;
        Ok(result)
    }

    /// Appends result lines, rotating at 5 MiB.
    ///
    /// # Errors
    /// Returns an error when the log folder or file cannot be written.
    pub fn append_log(
        &self,
        device: &AdbDevice,
        user: &AdbUser,
        results: &[PackageActionResult],
    ) -> Result<(), String> {
        if let Some(parent) = self.log_file_path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        if let Ok(metadata) = fs::metadata(&self.log_file_path)
            && metadata.len() >= 5 * 1024 * 1024
        {
            let rotated = PathBuf::from(format!("{}.1", self.log_file_path.to_string_lossy()));
            let _ = fs::rename(&self.log_file_path, rotated);
        }
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let timestamp = format_utc_iso(millis);
        let lines = log_lines(device, user, results, &timestamp);
        if lines.is_empty() {
            return Ok(());
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file_path)
            .map_err(|error| error.to_string())?;
        for line in lines {
            writeln!(file, "{line}").map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// Reads a selection file and classifies ids.
    ///
    /// # Errors
    /// Returns an error when the selection file cannot be read.
    pub fn import_selection(
        &self,
        path: &Path,
        catalog: &FpmPackageCatalog,
    ) -> Result<AndroidSelectionImportResult, String> {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        let is_json = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        Ok(parse_selection(&text, is_json, catalog))
    }

    /// Writes a selection file.
    ///
    /// # Errors
    /// Returns an error when the selection file cannot be written.
    pub fn export_selection(
        &self,
        path: &Path,
        package_ids: &[String],
        upstream_text_format: bool,
    ) -> Result<(), String> {
        let text = selection_export_text(package_ids, upstream_text_format);
        fs::write(path, text).map_err(|error| error.to_string())
    }
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        year + i64::from(month <= 2),
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

fn format_utc_stamp(millis: u128) -> String {
    let total_seconds = i64::try_from(millis / 1000).unwrap_or(0);
    let days = total_seconds.div_euclid(86_400);
    let seconds = total_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let millis_part = millis % 1000;
    format!(
        "{year:04}{month:02}{day:02}{:02}{:02}{:02}{millis_part:03}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

fn format_utc_iso(millis: u128) -> String {
    let total_seconds = i64::try_from(millis / 1000).unwrap_or(0);
    let days = total_seconds.div_euclid(86_400);
    let seconds = total_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let millis_part = millis % 1000;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis_part:03}+00:00",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

/// Adapter that lets a `PackageListProvider` be used with a temporary executor in tests.
pub fn run_engine_with(
    lists: &mut dyn PackageListProvider,
    adb: &mut dyn AdbCommandExecutor,
    device: &AdbDevice,
    user_id: i32,
    requests: &[PackageActionRequest],
    options: &PackageApplyOptions,
) -> PackageBatchResult {
    PackageEngine::new(lists, adb).apply(device, user_id, requests, options, &|| false)
}
