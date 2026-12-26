// SPDX-License-Identifier: GPL-3.0-or-later
//! Drive health model and Disk analysis texts ported from `StorageIntelligenceModels`
//! (`DriveHealthInfo`), `DiskAnalysisViewModel` and `StorageView` for card V10-R3-04.

use fpm_core::format_bytes;
use serde::{Deserialize, Serialize};

/// Physical drive health row (`DriveHealthInfo`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveHealthInfo {
    /// Device id (for example the drive root fallback).
    pub device_id: String,
    /// Model or volume label.
    pub model: String,
    /// Media type (for example `Fixed Drive`).
    pub media_type: String,
    /// Bus type (for example `Local`).
    pub bus_type: String,
    /// Health status text.
    pub health_status: String,
    /// TRIM state, or `None` when Windows did not report one.
    pub trim_enabled: Option<bool>,
    /// Operational status text.
    pub operational_status: String,
    /// Size in bytes.
    pub size_bytes: i64,
}

impl DriveHealthInfo {
    /// `TRIM: Enabled`, `TRIM: Disabled` or `TRIM: N/A`.
    #[must_use]
    pub fn trim_text(&self) -> &'static str {
        match self.trim_enabled {
            Some(true) => TRIM_ENABLED,
            Some(false) => TRIM_DISABLED,
            None => TRIM_NOT_AVAILABLE,
        }
    }

    /// `Health: {health} · Status: {status}`.
    #[must_use]
    pub fn health_line(&self) -> String {
        format!(
            "Health: {} · Status: {}",
            self.health_status, self.operational_status
        )
    }

    /// `{media} · {bus}` detail text.
    #[must_use]
    pub fn hardware_line(&self) -> String {
        format!("{} · {}", self.media_type, self.bus_type)
    }

    /// Formatted size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(self.size_bytes)
    }
}

/// TRIM enabled label.
pub const TRIM_ENABLED: &str = "TRIM: Enabled";
/// TRIM disabled label.
pub const TRIM_DISABLED: &str = "TRIM: Disabled";
/// TRIM unavailable label.
pub const TRIM_NOT_AVAILABLE: &str = "TRIM: N/A";

/// Disk analysis tab keys in order.
pub const DISK_TABS: [&str; 4] = ["map", "treemap", "growth", "health"];

/// Disk analysis drive health: reading status.
pub const HEALTH_READING: &str = "Reading physical drive health…";
/// Disk analysis drive health: no rows.
pub const HEALTH_NONE: &str = "No physical drive health data was reported.";
/// Disk analysis drive health: read failed.
pub const HEALTH_FAILED: &str = "Physical drive health could not be read.";
/// Disk analysis drive health: service missing.
pub const HEALTH_UNAVAILABLE: &str = "Drive health service is unavailable.";
/// Disk analysis drive health: rows reported.
#[must_use]
pub fn health_reported(count: usize) -> String {
    format!("{count} physical drive(s) reported.")
}

/// Treemap initial status.
pub const TREEMAP_INITIAL: &str = "Choose Treemap to measure the current folders.";
/// Treemap measuring status.
pub const TREEMAP_MEASURING: &str = "Measuring folder sizes…";
/// Treemap empty status.
pub const TREEMAP_EMPTY: &str = "No measurable folders under the selected path.";
/// Treemap failed status.
pub const TREEMAP_FAILED: &str = "The treemap could not be measured.";
/// Treemap service missing status.
pub const TREEMAP_UNAVAILABLE: &str = "Storage intelligence is unavailable.";
/// Treemap measured status.
#[must_use]
pub fn treemap_measured(count: usize) -> String {
    format!("{count} measured folder(s).")
}

/// Growth tab: paused status.
pub const GROWTH_PAUSED: &str = "Snapshot recording paused. Stored history stays available.";
/// Growth tab: resumed status.
pub const GROWTH_RESUMED: &str = "Snapshot recording resumed.";
/// Growth tab: refreshed status.
pub const GROWTH_REFRESHED: &str = "Growth watch refreshed.";
/// Growth tab: no alerts line.
pub const GROWTH_NO_ALERTS: &str = "No alerts.";
/// Growth tab: initial snapshot text.
pub const GROWTH_INITIAL_SNAPSHOT: &str = "No snapshot has been stored yet.";
/// Growth tab: retention unlimited status.
pub const GROWTH_RETENTION_UNLIMITED: &str = "Retention set to unlimited.";
/// Growth tab: retention days status.
#[must_use]
pub fn growth_retention_days(days: i64) -> String {
    format!("Retention set to {days} days.")
}
/// Growth tab: limits saved status.
#[must_use]
pub fn growth_limits_saved(volume: &str) -> String {
    format!("Limits saved for {volume}.")
}
/// Growth tab: invalid limits status.
pub const GROWTH_LIMITS_INVALID: &str = "Enter the minimum free GB and budget as positive numbers.";
/// Growth tab: history cleared status.
pub const GROWTH_HISTORY_CLEARED: &str = "Growth history cleared.";
/// Growth tab: history cleared confirmation title.
pub const GROWTH_CLEAR_TITLE: &str = "Clear growth history?";
/// Growth tab: history cleared confirmation body.
pub const GROWTH_CLEAR_BODY: &str =
    "This removes only FPM's stored free-space snapshots. Files are never touched.";
/// Growth tab: unsupported / unavailable snapshot line.
#[must_use]
pub fn growth_unavailable(reason: &str) -> String {
    format!("Unavailable: {reason}")
}
/// Growth tab: export status.
#[must_use]
pub fn growth_exported(path: &str) -> String {
    format!("Exported to {path}")
}
/// Growth tab: export failed status.
#[must_use]
pub fn growth_export_failed(message: &str) -> String {
    format!("Export failed: {message}")
}
/// Growth tab: export folder unresolved status.
#[must_use]
pub fn growth_export_folder_unavailable(message: &str) -> String {
    format!("The export folder is unavailable: {message}")
}
/// Growth tab: refresh failed status.
#[must_use]
pub fn growth_refresh_failed(message: &str) -> String {
    format!("Growth watch could not refresh: {message}")
}
