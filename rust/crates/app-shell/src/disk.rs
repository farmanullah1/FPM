// SPDX-License-Identifier: GPL-3.0-or-later
//! Disk analysis shell state and commands (card V10-R3-04): Storage map, Treemap, Drive health and
//! the shared session used by the Growth watch commands in `disk_growth`. Read-only measurements;
//! nothing here deletes, moves or writes user files.

use std::sync::{Mutex, MutexGuard};

use fpm_system::{
    DISK_TABS, DriveHealthInfo, GrowthWatchService, HEALTH_NONE, HEALTH_READING, StorageFolderItem,
    StorageGrowthReport, StorageMapState, TOP_FOLDER_COUNT, TREEMAP_EMPTY, TREEMAP_MEASURING,
    VolumeSnapshot, health_reported, treemap_measured, unix_secs,
};
use serde_json::{Value, json};

pub(crate) struct Session {
    pub(crate) map: StorageMapState,
    pub(crate) treemap: Vec<StorageFolderItem>,
    pub(crate) treemap_status: String,
    pub(crate) growth: GrowthWatchService,
    pub(crate) report: Option<StorageGrowthReport>,
    pub(crate) growth_status: String,
    pub(crate) selected_volume: Option<String>,
    pub(crate) export_folder: Option<String>,
    pub(crate) health: Vec<DriveHealthInfo>,
    pub(crate) health_status: String,
}

/// Shell state shared by the Disk analysis commands.
pub struct DiskState {
    inner: Mutex<Session>,
}

impl Default for DiskState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                map: StorageMapState::new(None),
                treemap: Vec::new(),
                treemap_status: fpm_system::TREEMAP_INITIAL.to_owned(),
                growth: GrowthWatchService::new(&crate::shell::data_dir()),
                report: None,
                growth_status: String::new(),
                selected_volume: None,
                export_folder: None,
                health: Vec::new(),
                health_status: String::new(),
            }),
        }
    }
}

impl DiskState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The disk analysis state is unavailable. Restart the app.".to_owned())
    }
}

pub(crate) fn now_secs() -> i64 {
    unix_secs(std::time::SystemTime::now())
}

#[allow(clippy::unnecessary_wraps)]
fn measure(root: &str) -> Result<Vec<StorageFolderItem>, String> {
    #[cfg(windows)]
    {
        Ok(fpm_system::measure_storage(root, TOP_FOLDER_COUNT))
    }
    #[cfg(not(windows))]
    {
        let _ = root;
        Ok(Vec::new())
    }
}

fn folder_json(item: &StorageFolderItem) -> Value {
    json!({
        "name": item.name,
        "fullPath": item.full_path,
        "bytes": item.bytes,
        "formattedSize": item.formatted_size,
        "category": item.category,
        "percentOfDrive": item.percent_of_drive
    })
}

fn map_json(map: &StorageMapState) -> Value {
    let folders: Vec<Value> = map.folders().iter().map(folder_json).collect();
    let visible: Vec<Value> = map.visible_folders().iter().map(folder_json).collect();
    json!({
        "currentPath": map.current_path(),
        "parentPath": map.parent_path(),
        "canGoUp": map.can_go_up(),
        "query": map.query(),
        "folders": folders,
        "visibleFolders": visible,
        "summaryText": map.summary_text(),
        "statusMessage": map.status_message(),
        "emptyText": map.empty_text(),
        "hasFolders": map.has_folders()
    })
}

fn treemap_json(session: &Session) -> Value {
    let items: Vec<Value> = session.treemap.iter().map(folder_json).collect();
    json!({ "status": session.treemap_status, "items": items })
}

fn health_json(session: &Session) -> Value {
    let drives: Vec<Value> = session
        .health
        .iter()
        .map(|drive| {
            json!({
                "deviceId": drive.device_id,
                "model": drive.model,
                "mediaType": drive.media_type,
                "busType": drive.bus_type,
                "healthStatus": drive.health_status,
                "trimEnabled": drive.trim_enabled,
                "trimText": drive.trim_text(),
                "healthLine": drive.health_line(),
                "hardwareLine": drive.hardware_line(),
                "operationalStatus": drive.operational_status,
                "sizeBytes": drive.size_bytes,
                "sizeText": drive.size_text()
            })
        })
        .collect();
    json!({ "status": session.health_status, "drives": drives })
}

/// Reads fixed drives for Growth watch (`StorageAnalyzer.GetDrives`).
pub(crate) fn drive_snapshots() -> Result<Vec<VolumeSnapshot>, String> {
    #[cfg(windows)]
    {
        fpm_system::fixed_drive_snapshots()
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

/// Opens a folder in Explorer; nothing happens for a missing path.
pub(crate) fn open_folder(path: &str) {
    if !std::path::Path::new(path).is_dir() {
        return;
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
    }
}

/// Home overview of the system drive (`Local Disk (C:)` usage line and percent).
///
/// # Errors
///
/// Returns a message when the drive snapshot cannot be read.
#[allow(clippy::cast_precision_loss)]
pub fn storage_overview() -> Result<String, String> {
    let drives = drive_snapshots()?;
    let system_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    let root = format!("{system_drive}\\");
    let drive = drives
        .iter()
        .find(|item| item.name.eq_ignore_ascii_case(&root))
        .or_else(|| drives.first());
    let Some(drive) = drive else {
        return Ok(json!({
            "available": false,
            "label": "Local Disk",
            "usageText": "Unavailable",
            "usedPercent": 0
        })
        .to_string());
    };
    let gigabyte = 1024.0 * 1024.0 * 1024.0;
    let used = drive.used_bytes() as f64 / gigabyte;
    let total = drive.total_bytes as f64 / gigabyte;
    let percent = if total > 0.0 {
        used / total * 100.0
    } else {
        0.0
    };
    let letter = drive.name.trim_end_matches('\\');
    Ok(json!({
        "available": true,
        "label": format!("Local Disk ({letter})"),
        "usageText": format!("{used:.1}/{total:.1} GB"),
        "usedPercent": percent.round()
    })
    .to_string())
}

/// Full disk analysis payload (no measurement is run).
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_state(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    let growth = crate::disk_growth::growth_json(&mut session);
    Ok(json!({
        "tabs": DISK_TABS,
        "map": map_json(&session.map),
        "treemap": treemap_json(&session),
        "growth": growth,
        "health": health_json(&session)
    })
    .to_string())
}

/// Measures the largest folders under the current map path (`Scan folders`).
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_map_scan(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.map.scan_with(&measure);
    Ok(map_json(&session.map).to_string())
}

/// Moves the map to one measured folder and measures it.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_map_drill(state: &DiskState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid map request: {err}"))?;
    let path = request
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| "No folder path was given.".to_owned())?;
    let mut session = state.lock()?;
    let item = StorageFolderItem::new("", path, 0, "Other", 0.0);
    session.map.drill_down_with(&item, &measure);
    Ok(map_json(&session.map).to_string())
}

/// Moves the map one folder up and measures it.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_map_up(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.map.go_up_with(&measure);
    Ok(map_json(&session.map).to_string())
}

/// Applies the name filter to the measured folders.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn disk_map_query(state: &DiskState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid map request: {err}"))?;
    let query = request
        .get("query")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut session = state.lock()?;
    session.map.set_query(query);
    Ok(map_json(&session.map).to_string())
}

/// Opens one measured folder in Explorer.
///
/// # Errors
///
/// Returns a message for invalid request JSON, a missing folder or a failed state lock.
pub fn disk_map_open(state: &DiskState, request: &str) -> Result<String, String> {
    let _guard = state.lock()?;
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid map request: {err}"))?;
    let path = request
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| "No folder path was given.".to_owned())?;
    if !std::path::Path::new(path).is_dir() {
        return Err("Explorer could not be opened for that folder.".to_owned());
    }
    open_folder(path);
    Ok(json!({ "statusMessage": "" }).to_string())
}

/// Measures the treemap under the current map path.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_treemap_measure(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    TREEMAP_MEASURING.clone_into(&mut session.treemap_status);
    let root = session.map.current_path().to_owned();
    let mut items = measure(&root).unwrap_or_default();
    items.sort_by_key(|left| std::cmp::Reverse(left.bytes));
    session.treemap_status = if items.is_empty() {
        TREEMAP_EMPTY.to_owned()
    } else {
        treemap_measured(items.len())
    };
    session.treemap = items;
    Ok(treemap_json(&session).to_string())
}

/// Reads drive health rows (fixed-drive fallback with `fsutil` TRIM state).
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn disk_health_refresh(state: &DiskState) -> Result<String, String> {
    let mut session = state.lock()?;
    HEALTH_READING.clone_into(&mut session.health_status);
    #[cfg(windows)]
    let drives = fpm_system::read_drive_health();
    #[cfg(not(windows))]
    let drives: Vec<DriveHealthInfo> = Vec::new();
    session.health_status = if drives.is_empty() {
        HEALTH_NONE.to_owned()
    } else {
        health_reported(drives.len())
    };
    session.health = drives;
    Ok(health_json(&session).to_string())
}
