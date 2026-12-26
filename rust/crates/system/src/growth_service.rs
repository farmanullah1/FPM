// SPDX-License-Identifier: GPL-3.0-or-later
//! Growth Watch history store and report service ported from `GrowthWatchService` (card
//! V10-R3-04). Snapshots stay under the FPM data root; a missing or corrupt file is reported and
//! never silently reset.

use std::fs;
use std::path::{Path, PathBuf};

use crate::growth_calc::{analyze, format_iso_utc, parse_iso_utc};
use crate::growth_models::{
    GrowthWatchStateDoc, SnapshotRetention, StorageGrowthReport, StorageSnapshotDoc,
    VolumeGrowthRow, VolumeLimits, VolumePoint, VolumeSnapshot,
};

/// Snapshot interval in seconds (6 hours).
pub const SNAPSHOT_INTERVAL_SECONDS: i64 = 6 * 3600;

/// Growth Watch service backed by `<dataRoot>/storage/growth.json`.
#[derive(Debug, Clone)]
pub struct GrowthWatchService {
    file_path: PathBuf,
    export_folder: PathBuf,
    state: Option<GrowthWatchStateDoc>,
    load_error: Option<String>,
}

impl GrowthWatchService {
    /// Creates the service rooted at `data_root` (FPM's data folder).
    #[must_use]
    pub fn new(data_root: &Path) -> Self {
        let folder = data_root.join("storage");
        Self {
            file_path: folder.join("growth.json"),
            export_folder: folder.join("exports"),
            state: None,
            load_error: None,
        }
    }

    /// Path of the stored history file.
    #[must_use]
    pub fn history_file_path(&self) -> &Path {
        &self.file_path
    }

    /// Folder where exports are written.
    #[must_use]
    pub fn export_folder(&self) -> &Path {
        &self.export_folder
    }

    fn ensure_loaded(&mut self) {
        if self.state.is_some() || self.load_error.is_some() {
            return;
        }
        if !self.file_path.exists() {
            self.state = Some(GrowthWatchStateDoc::default());
            return;
        }
        match fs::read_to_string(&self.file_path) {
            Ok(json) => match serde_json::from_str::<GrowthWatchStateDoc>(&json) {
                Ok(state) => self.state = Some(state),
                Err(error) => self.load_error = Some(error.to_string()),
            },
            Err(error) => self.load_error = Some(error.to_string()),
        }
    }

    fn save(&self) {
        let Some(state) = &self.state else {
            return;
        };
        if let Some(parent) = self.file_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(state) {
            let _ = fs::write(&self.file_path, json);
        }
    }

    fn guarded(&mut self) -> Option<&mut GrowthWatchStateDoc> {
        self.ensure_loaded();
        self.state.as_mut()
    }

    /// Current retention choice.
    pub fn retention(&mut self) -> SnapshotRetention {
        self.ensure_loaded();
        self.state
            .as_ref()
            .map_or(SnapshotRetention::Days30, |state| state.settings.retention)
    }

    /// True while snapshot recording is paused.
    pub fn is_paused(&mut self) -> bool {
        self.ensure_loaded();
        self.state
            .as_ref()
            .is_some_and(|state| state.settings.paused)
    }

    /// Sets the paused flag; does nothing when the history could not be read.
    pub fn set_paused(&mut self, paused: bool) {
        if let Some(state) = self.guarded() {
            state.settings.paused = paused;
            self.save();
        }
    }

    /// Sets retention and prunes old snapshots.
    pub fn set_retention(&mut self, retention: SnapshotRetention, now_utc: i64) {
        if let Some(state) = self.guarded() {
            state.settings.retention = retention;
            prune(state, now_utc);
            self.save();
        }
    }

    /// Saves per-volume limits; non-positive values become zero. Ignores a blank volume name.
    pub fn set_limits(&mut self, volume_name: &str, minimum_free_gb: f64, budget_used_gb: f64) {
        if volume_name.trim().is_empty() {
            return;
        }
        if let Some(state) = self.guarded() {
            state.settings.limits.insert(
                volume_name.to_owned(),
                VolumeLimits {
                    minimum_free_gb: minimum_free_gb.max(0.0),
                    budget_used_gb: budget_used_gb.max(0.0),
                },
            );
            self.save();
        }
    }

    /// Removes every stored snapshot but keeps settings.
    pub fn clear_history(&mut self) {
        if let Some(state) = self.guarded() {
            state.snapshots.clear();
            self.save();
        }
    }

    /// Writes the state to `<exports>/growth-export-yyyyMMdd-HHmmss.json` and returns the path.
    ///
    /// # Errors
    ///
    /// Returns the unavailability message when the history is unreadable, or the I/O error text.
    pub fn export(&mut self, now_utc: i64) -> Result<PathBuf, String> {
        self.ensure_loaded();
        let Some(state) = self.state.as_ref() else {
            return Err(format!(
                "Growth watch history could not be read: {}",
                self.load_error.as_deref().unwrap_or("unknown error")
            ));
        };
        fs::create_dir_all(&self.export_folder).map_err(|error| error.to_string())?;
        let days = now_utc.div_euclid(86_400);
        let seconds = now_utc.rem_euclid(86_400);
        let (year, month, day) = crate::local_time::civil_from_days(days);
        let stamp = format!(
            "{year:04}{month:02}{day:02}-{:02}{:02}{:02}",
            seconds / 3600,
            (seconds % 3600) / 60,
            seconds % 60
        );
        let path = self
            .export_folder
            .join(format!("growth-export-{stamp}.json"));
        let json = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
        fs::write(&path, json).map_err(|error| error.to_string())?;
        Ok(path)
    }

    /// Builds the report for the current drives and optionally records a snapshot.
    ///
    /// `record_snapshot` follows `GetReportAsync`: a snapshot is stored only when unpaused, at
    /// least one drive reported a size and no snapshot was stored in the last six hours.
    pub fn get_report(
        &mut self,
        record_snapshot: bool,
        now_utc: i64,
        drives: &[VolumeSnapshot],
    ) -> StorageGrowthReport {
        self.ensure_loaded();
        if self.state.is_none() {
            let reason = format!(
                "Growth watch history could not be read: {}",
                self.load_error.as_deref().unwrap_or("unknown error")
            );
            return unavailable(&reason);
        }
        let volumes: Vec<VolumeSnapshot> = drives
            .iter()
            .filter(|drive| drive.total_bytes > 0)
            .cloned()
            .collect();

        let due = record_snapshot
            && !self
                .state
                .as_ref()
                .is_some_and(|state| state.settings.paused)
            && !volumes.is_empty()
            && is_due(self.state.as_ref(), now_utc);
        if due {
            if let Some(state) = self.state.as_mut() {
                state.snapshots.push(StorageSnapshotDoc {
                    captured_utc: format_iso_utc(now_utc),
                    volumes: volumes.clone(),
                });
                prune(state, now_utc);
            }
            self.save();
        }

        let Some(state) = self.state.as_ref() else {
            return unavailable("Growth watch history could not be read.");
        };
        let rows: Vec<VolumeGrowthRow> = volumes
            .iter()
            .map(|volume| analyze_volume(state, volume, now_utc))
            .collect();
        let snapshot_count = state.snapshots.len();
        let message = if volumes.is_empty() {
            "No fixed drive reported a size, so there is nothing to watch.".to_owned()
        } else {
            format!(
                "{snapshot_count} snapshot(s) kept; {} volume(s) watched.",
                rows.len()
            )
        };
        StorageGrowthReport {
            is_available: true,
            message,
            volumes: rows,
            snapshot_count,
            unavailable_reason: None,
        }
    }
}

fn unavailable(reason: &str) -> StorageGrowthReport {
    StorageGrowthReport {
        is_available: false,
        message: reason.to_owned(),
        volumes: Vec::new(),
        snapshot_count: 0,
        unavailable_reason: Some(reason.to_owned()),
    }
}

fn is_due(state: Option<&GrowthWatchStateDoc>, now_utc: i64) -> bool {
    let Some(state) = state else {
        return true;
    };
    let last = state
        .snapshots
        .iter()
        .filter_map(|snapshot| parse_iso_utc(&snapshot.captured_utc))
        .max();
    last.is_none_or(|last| now_utc.saturating_sub(last) >= SNAPSHOT_INTERVAL_SECONDS)
}

fn prune(state: &mut GrowthWatchStateDoc, now_utc: i64) {
    let days = state.settings.retention as i32;
    if days <= 0 {
        return;
    }
    let cutoff = now_utc - i64::from(days) * 86_400;
    state.snapshots.retain(|snapshot| {
        parse_iso_utc(&snapshot.captured_utc).is_some_and(|captured| captured >= cutoff)
    });
}

fn analyze_volume(
    state: &GrowthWatchStateDoc,
    volume: &VolumeSnapshot,
    now_utc: i64,
) -> VolumeGrowthRow {
    let limits = state
        .settings
        .limits
        .get(&volume.name)
        .cloned()
        .unwrap_or_default();
    let mut points: Vec<VolumePoint> = state
        .snapshots
        .iter()
        .filter_map(|snapshot| {
            let captured = parse_iso_utc(&snapshot.captured_utc)?;
            let entry = snapshot
                .volumes
                .iter()
                .find(|entry| entry.name == volume.name)?;
            Some(VolumePoint {
                captured_utc: captured,
                free_bytes: entry.free_bytes,
            })
        })
        .collect();
    points.sort_by_key(|left| left.captured_utc);
    analyze(volume, &points, &limits, now_utc)
}
