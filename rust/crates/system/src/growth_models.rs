// SPDX-License-Identifier: GPL-3.0-or-later
//! Growth Watch data models and persisted shapes ported from `StorageGrowthModels`
//! (card V10-R3-04).

use std::collections::BTreeMap;

use fpm_core::format_bytes;
use serde::{Deserialize, Serialize};

use crate::growth_calc::change_text;

/// Snapshot retention choice (`SnapshotRetention`, persisted as its numeric value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(into = "i32", try_from = "i32")]
#[repr(i32)]
pub enum SnapshotRetention {
    /// Keep everything.
    Unlimited = 0,
    /// Keep seven days.
    Days7 = 7,
    /// Keep thirty days (default).
    #[default]
    Days30 = 30,
    /// Keep ninety days.
    Days90 = 90,
}

impl From<SnapshotRetention> for i32 {
    fn from(value: SnapshotRetention) -> Self {
        value as Self
    }
}

impl TryFrom<i32> for SnapshotRetention {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Unlimited),
            7 => Ok(Self::Days7),
            30 => Ok(Self::Days30),
            90 => Ok(Self::Days90),
            other => Err(format!("unknown retention value {other}")),
        }
    }
}

/// Forecast availability of one volume (`GrowthAvailability`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GrowthAvailability {
    /// Fewer than two samples.
    NoSnapshot,
    /// Samples do not span enough time.
    NotEnoughData,
    /// Free space is not falling faster than the steady tolerance.
    Stable,
    /// A low-space date can be forecast.
    Forecast,
    /// Free space is already at or below the minimum.
    BelowThreshold,
}

/// Forecast confidence (`ForecastConfidence`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ForecastConfidence {
    /// No forecast.
    None,
    /// Fewer than four samples or weak fit.
    Low,
    /// At least four samples over two days with r² of 0.5.
    Medium,
    /// At least seven samples over three days with r² of 0.8.
    High,
}

/// One volume's size snapshot, also the persisted JSON shape (`PascalCase`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct VolumeSnapshot {
    /// Drive root, for example `C:\`.
    pub name: String,
    /// Total size in bytes.
    pub total_bytes: i64,
    /// Free bytes.
    pub free_bytes: i64,
}

impl VolumeSnapshot {
    /// Used bytes, never below zero.
    #[must_use]
    pub fn used_bytes(&self) -> i64 {
        self.total_bytes.saturating_sub(self.free_bytes).max(0)
    }

    /// Free percent, zero for a zero-size volume.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn free_percent(&self) -> f64 {
        if self.total_bytes <= 0 {
            0.0
        } else {
            (self.free_bytes as f64) / (self.total_bytes as f64) * 100.0
        }
    }
}

/// One stored sample of a volume's free bytes (Unix seconds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumePoint {
    /// Capture time in Unix seconds (UTC).
    pub captured_utc: i64,
    /// Free bytes at that time.
    pub free_bytes: i64,
}

/// Per-volume limits set by the user (0 turns a limit off).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct VolumeLimits {
    /// Low-space minimum in GB.
    #[serde(default = "default_minimum_gb")]
    pub minimum_free_gb: f64,
    /// Used-space budget in GB.
    pub budget_used_gb: f64,
}

const fn default_minimum_gb() -> f64 {
    10.0
}

impl Default for VolumeLimits {
    fn default() -> Self {
        Self {
            minimum_free_gb: 10.0,
            budget_used_gb: 0.0,
        }
    }
}

impl VolumeLimits {
    /// Minimum free bytes (`(long)Math.Max(0, MinimumFreeGb) * 1 GiB`).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn minimum_free_bytes(&self) -> i64 {
        let gb = self.minimum_free_gb.max(0.0) as i64;
        gb.saturating_mul(1_073_741_824)
    }

    /// Budget used bytes.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn budget_used_bytes(&self) -> i64 {
        let gb = self.budget_used_gb.max(0.0) as i64;
        gb.saturating_mul(1_073_741_824)
    }
}

/// Persisted Growth Watch settings (`GrowthWatchSettings`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct GrowthWatchSettings {
    /// Retention choice.
    pub retention: SnapshotRetention,
    /// True while snapshot recording is paused.
    pub paused: bool,
    /// Limits keyed by volume name.
    pub limits: BTreeMap<String, VolumeLimits>,
}

impl Default for GrowthWatchSettings {
    fn default() -> Self {
        Self {
            retention: SnapshotRetention::Days30,
            paused: false,
            limits: BTreeMap::new(),
        }
    }
}

/// One stored snapshot of every watched volume (`StorageSnapshot`, persisted with an ISO time).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct StorageSnapshotDoc {
    /// Capture time as ISO 8601 UTC text.
    pub captured_utc: String,
    /// Watched volumes at capture time.
    pub volumes: Vec<VolumeSnapshot>,
}

/// Persisted state file shape (`GrowthWatchState`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct GrowthWatchStateDoc {
    /// Settings.
    pub settings: GrowthWatchSettings,
    /// Stored snapshots, oldest first.
    pub snapshots: Vec<StorageSnapshotDoc>,
}

/// Minimum samples before a forecast (`GrowthForecastCalculator.MinimumSamples`).
pub const MINIMUM_SAMPLES: usize = 3;
/// Minimum span in days before a forecast.
pub const MINIMUM_SPAN_DAYS: f64 = 1.0;
/// Unusual growth floor in bytes per day (512 MB).
pub const UNUSUAL_GROWTH_FLOOR_BYTES: f64 = 536_870_912.0;
/// Baseline floor in bytes per day (64 MB).
pub const BASELINE_FLOOR_BYTES: f64 = 67_108_864.0;
/// Steady tolerance in bytes per day (1 MB).
pub const STABLE_TOLERANCE_BYTES: f64 = 1_048_576.0;
/// Seconds per day.
pub const SECONDS_PER_DAY: f64 = 86_400.0;

/// Result of analyzing one volume.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeGrowthRow {
    /// Volume name.
    pub name: String,
    /// Total bytes.
    pub total_bytes: i64,
    /// Free bytes.
    pub free_bytes: i64,
    /// Number of points used.
    pub sample_count: usize,
    /// Span of the points in days.
    pub span_days: f64,
    /// Least-squares slope in bytes per day.
    pub daily_change_bytes: f64,
    /// Availability.
    pub availability: GrowthAvailability,
    /// Confidence.
    pub confidence: ForecastConfidence,
    /// Low-space date in local date text (`yyyy-MM-dd`), when forecast.
    pub low_space_date: Option<String>,
    /// Forecast message.
    pub message: String,
    /// Limits used.
    pub limits: VolumeLimits,
    /// Text-only alerts for this volume.
    pub alerts: Vec<String>,
}

impl VolumeGrowthRow {
    /// Used bytes.
    #[must_use]
    pub fn used_bytes(&self) -> i64 {
        self.total_bytes.saturating_sub(self.free_bytes).max(0)
    }

    /// Formatted free space.
    #[must_use]
    pub fn free_text(&self) -> String {
        format_bytes(self.free_bytes)
    }

    /// Formatted used space.
    #[must_use]
    pub fn used_text(&self) -> String {
        format_bytes(self.used_bytes())
    }

    /// Change text shown on the row.
    #[must_use]
    pub fn change_text(&self) -> String {
        match self.availability {
            GrowthAvailability::Stable | GrowthAvailability::Forecast => {
                change_text(self.daily_change_bytes)
            }
            _ => "Waiting for more snapshots".to_owned(),
        }
    }

    /// Confidence label.
    #[must_use]
    pub const fn confidence_text(&self) -> &'static str {
        match self.confidence {
            ForecastConfidence::High => "High confidence",
            ForecastConfidence::Medium => "Medium confidence",
            ForecastConfidence::Low => "Low confidence",
            ForecastConfidence::None => "No forecast",
        }
    }

    /// True when the row has alerts.
    #[must_use]
    pub fn has_alerts(&self) -> bool {
        !self.alerts.is_empty()
    }
}

/// Report returned to the growth card.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageGrowthReport {
    /// True when the history could be read and drive space was available.
    pub is_available: bool,
    /// Summary message.
    pub message: String,
    /// Rows in drive order.
    pub volumes: Vec<VolumeGrowthRow>,
    /// Number of stored snapshots.
    pub snapshot_count: usize,
    /// Reason when unavailable.
    pub unavailable_reason: Option<String>,
}

impl StorageGrowthReport {
    /// Every alert across volumes, in volume order.
    #[must_use]
    pub fn alerts(&self) -> Vec<String> {
        self.volumes
            .iter()
            .flat_map(|volume| volume.alerts.iter().cloned())
            .collect()
    }

    /// True when any volume has an alert.
    #[must_use]
    pub fn has_alerts(&self) -> bool {
        self.volumes.iter().any(VolumeGrowthRow::has_alerts)
    }
}
