// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows readers for the Storage pages (card V10-R3-04): fixed drives for Growth watch and a
//! drive-health fallback row set built from fixed drives plus `fsutil` TRIM state. Fixed arguments
//! only; nothing here changes a volume.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::drive_health::DriveHealthInfo;
use crate::growth_models::VolumeSnapshot;
use crate::storage_map::StorageFolderItem;
use crate::storage_map_measure::{measure_storage_map, percent_of_drive};

/// Timeout for the TRIM query.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// Fixed drives with a non-zero size, shaped for Growth watch (`StorageAnalyzer.GetDrives`).
///
/// # Errors
///
/// Returns an error message when Windows cannot enumerate fixed drives.
pub fn fixed_drive_snapshots() -> Result<Vec<VolumeSnapshot>, String> {
    let drives = fpm_win::fixed_drives().map_err(|error| error.to_string())?;
    Ok(drives
        .into_iter()
        .map(|drive| VolumeSnapshot {
            name: drive.name,
            total_bytes: i64::try_from(drive.total).unwrap_or(i64::MAX),
            free_bytes: i64::try_from(drive.free).unwrap_or(i64::MAX),
        })
        .collect())
}

/// Fixed-drive rows for Drive health: one row per fixed drive with the oracle fallback fields
/// (`Local Disk ({name})` when the volume has no label) and the `fsutil` TRIM state.
#[must_use]
pub fn read_drive_health() -> Vec<DriveHealthInfo> {
    let Ok(drives) = fpm_win::fixed_drives() else {
        return Vec::new();
    };
    let trim = trim_enabled();
    drives
        .into_iter()
        .map(|drive| {
            let model = if drive.label.trim().is_empty() {
                format!("Local Disk ({})", drive.name)
            } else {
                drive.label.clone()
            };
            DriveHealthInfo {
                device_id: drive.name,
                model,
                media_type: "Fixed Drive".to_owned(),
                bus_type: "Local".to_owned(),
                health_status: "Healthy".to_owned(),
                trim_enabled: trim,
                operational_status: "OK".to_owned(),
                size_bytes: i64::try_from(drive.total).unwrap_or(i64::MAX),
            }
        })
        .collect()
}

/// Reads `fsutil.exe behavior query DisableDeleteNotify`; `= 0` means TRIM is enabled and `= 1`
/// means it is disabled. Returns `None` when the command fails or prints neither.
#[must_use]
pub fn trim_enabled() -> Option<bool> {
    let output = run_fixed("fsutil.exe", &["behavior", "query", "DisableDeleteNotify"])?;
    let lower = output.to_ascii_lowercase();
    for line in lower.lines() {
        let Some((_, value)) = line.rsplit_once(" : ") else {
            continue;
        };
        let trimmed = value.trim();
        if trimmed.starts_with('0') {
            return Some(true);
        }
        if trimmed.starts_with('1') {
            return Some(false);
        }
    }
    None
}

fn run_fixed(program: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + READ_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Err(_) => return None,
        }
    }
    let mut stdout = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }
    Some(stdout)
}

/// Measures the largest folders under `drive_root` on Windows and fills the drive percent.
#[must_use]
pub fn measure_storage(drive_root: &str, top_count: usize) -> Vec<StorageFolderItem> {
    let mut items = measure_storage_map(drive_root, top_count);
    if let Ok(space) = fpm_win::disk_space(drive_root) {
        let total = i64::try_from(space.total).unwrap_or(i64::MAX);
        for item in &mut items {
            item.percent_of_drive = percent_of_drive(item.bytes, total);
        }
    }
    items
}

/// `true` when the path exists as a directory (used by the Downloads suggestion rule).
#[must_use]
pub fn directory_exists(path: &str) -> bool {
    std::path::Path::new(path).is_dir()
}
