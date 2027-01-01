// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only data sources for the Home health check and score (card V10-R3-05): PC readings,
//! space cleanup scan, installed apps, usage traces, startup entries, default-settings drift,
//! quarantine and history. Network probes are not allowed in this build and say why.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_cleanup::{
    CleanupHistoryService, NoWhitelist, QuarantineService, RuleCatalog, Tier, scan_system,
};
use fpm_system::{
    HealthCheckStageResult, HealthScoreInputs, PcInformationInput, apps_stage,
    pc_information_stage, space_stage, startup_stage, usage_traces_stage, usage_traces_unavailable,
};

use serde_json::Value;

use crate::health_win::{pc_input, read_installed_apps, read_startup_counts, read_usage_traces};

/// Result of the Space cleanup data source.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpaceReading {
    /// Total bytes across every measured row (including opt-in rows).
    pub total_bytes: i64,
    /// Rows with bytes above zero.
    pub items: usize,
    /// Safe-tier bytes.
    pub safe_bytes: i64,
    /// Caution-tier bytes.
    pub caution_bytes: i64,
}

/// Result of the installed apps registry read.
#[derive(Debug, Clone, Default)]
pub struct AppsReading {
    /// Installed app count.
    pub count: usize,
    /// Largest app name and size in bytes.
    pub largest: Option<(String, i64)>,
}

/// Snapshot of all readings one health check needs.
#[derive(Debug, Clone)]
pub struct HealthReadings {
    /// PC information stage input.
    pub pc: PcInformationInput,
    /// Space reading.
    pub space: Result<SpaceReading, String>,
    /// Installed apps reading.
    pub apps: Result<AppsReading, String>,
    /// Usage traces counts.
    pub usage: Result<(usize, usize, usize), String>,
    /// Startup enabled and total counts.
    pub startup: Result<(usize, usize), String>,
    /// Quarantine bytes and entry count.
    pub quarantine: Result<(i64, i32), String>,
    /// Last cleanup run UTC seconds and run count.
    pub cleanup: Result<(Option<i64>, i32), String>,
}

/// Reads every source once. Each stage fails independently into its own `Err` reason.
#[must_use]
pub fn read_all(data_dir: &Path) -> HealthReadings {
    HealthReadings {
        pc: pc_input(),
        space: read_space(),
        apps: read_installed_apps(),
        usage: read_usage_traces(),
        startup: read_startup_counts(),
        quarantine: read_quarantine(data_dir),
        cleanup: read_cleanup_history(data_dir),
    }
}

/// Builds the PC information stage result.
#[must_use]
pub fn pc_result(readings: &HealthReadings) -> HealthCheckStageResult {
    pc_information_stage(&readings.pc)
}

/// Builds the Space cleanup stage result.
///
/// # Errors
///
/// Returns the cleanup catalog or scan error message.
pub fn space_result(readings: &HealthReadings) -> Result<HealthCheckStageResult, String> {
    let space = readings.space.clone()?;
    Ok(space_stage(
        space.total_bytes,
        space.items,
        space.safe_bytes,
        space.caution_bytes,
    ))
}

/// Builds the Apps stage result.
///
/// # Errors
///
/// Returns the registry error message.
pub fn apps_result(readings: &HealthReadings) -> Result<HealthCheckStageResult, String> {
    let apps = readings.apps.clone()?;
    Ok(match apps.largest {
        Some((name, bytes)) => apps_stage(apps.count, Some((&name, bytes))),
        None => apps_stage(apps.count, None),
    })
}

/// Builds the Usage traces stage result (unavailable with its reason on failure).
#[must_use]
pub fn usage_result(readings: &HealthReadings) -> HealthCheckStageResult {
    match &readings.usage {
        Ok((recent, jump, run)) => usage_traces_stage(*recent, *jump, *run),
        Err(reason) => usage_traces_unavailable(reason),
    }
}

/// Builds the Startup stage result (unavailable with its reason on failure).
#[must_use]
pub fn startup_result(readings: &HealthReadings) -> HealthCheckStageResult {
    match &readings.startup {
        Ok((enabled, total)) => startup_stage(*enabled, *total),
        Err(reason) => HealthCheckStageResult::unavailable(
            fpm_system::HealthStage::Startup,
            format!("The startup entries could not be read: {reason}"),
        ),
    }
}

/// Builds score inputs from readings, using the tightest fixed drive for the disk factor.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn score_inputs(readings: &HealthReadings) -> HealthScoreInputs {
    let mut inputs = HealthScoreInputs {
        now_utc: unix_now(),
        ..HealthScoreInputs::default()
    };
    match &readings.pc.drives {
        Ok(drives) => {
            let tightest =
                drives
                    .iter()
                    .filter(|drive| drive.total_bytes > 0)
                    .min_by(|left, right| {
                        let l = left.free_bytes as f64 / left.total_bytes as f64;
                        let r = right.free_bytes as f64 / right.total_bytes as f64;
                        l.partial_cmp(&r).unwrap_or(std::cmp::Ordering::Equal)
                    });
            if let Some(drive) = tightest {
                inputs.drive_free_bytes = Some(drive.free_bytes);
                inputs.drive_total_bytes = Some(drive.total_bytes);
                drive.name.clone_into(&mut inputs.drive_name);
            }
        }
        Err(message) => inputs.drive_unavailable_reason = Some(message.clone()),
    }
    match &readings.pc.memory {
        Ok(Some(memory)) => {
            inputs.memory_used_percent = Some(f64::from(memory.load_percent));
        }
        Ok(None) => {
            inputs.memory_unavailable_reason = Some("Memory status was unavailable.".into());
        }
        Err(message) => inputs.memory_unavailable_reason = Some(message.clone()),
    }
    match &readings.pc.boot_last_ms {
        Ok(Some(milliseconds)) => inputs.last_boot_seconds = Some(milliseconds / 1000.0),
        Ok(None) => {
            inputs.boot_unavailable_reason = Some("No boot diagnostics event was readable.".into());
        }
        Err(message) => inputs.boot_unavailable_reason = Some(message.clone()),
    }
    match &readings.quarantine {
        Ok((bytes, count)) => {
            inputs.quarantine_bytes = Some(*bytes);
            inputs.quarantine_file_count = *count;
        }
        Err(message) => inputs.quarantine_unavailable_reason = Some(message.clone()),
    }
    match &readings.cleanup {
        Ok((last, count)) => {
            inputs.last_cleanup_utc = *last;
            inputs.cleanup_run_count = *count;
        }
        Err(message) => inputs.cleanup_unavailable_reason = Some(message.clone()),
    }
    inputs
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

fn read_space() -> Result<SpaceReading, String> {
    let catalog = RuleCatalog::from_environment().map_err(|error| error.to_string())?;
    let scan = scan_system(&catalog, &NoWhitelist);
    let mut reading = SpaceReading::default();
    for row in &scan.items {
        if row.bytes == 0 {
            continue;
        }
        reading.items += 1;
        let bytes = i64::try_from(row.bytes).unwrap_or(i64::MAX);
        reading.total_bytes = reading.total_bytes.saturating_add(bytes);
        match row.rule.tier {
            Tier::Safe => reading.safe_bytes = reading.safe_bytes.saturating_add(bytes),
            Tier::Caution => reading.caution_bytes = reading.caution_bytes.saturating_add(bytes),
            Tier::OptIn => {}
        }
    }
    Ok(reading)
}

#[allow(clippy::unnecessary_wraps)]
fn read_quarantine(data_dir: &Path) -> Result<(i64, i32), String> {
    let entries = QuarantineService::new(data_dir).get_entries();
    let bytes = entries
        .iter()
        .map(|entry| i64::try_from(entry.bytes).unwrap_or(i64::MAX))
        .fold(0_i64, i64::saturating_add);
    let count = i32::try_from(entries.len()).unwrap_or(i32::MAX);
    Ok((bytes, count))
}

#[allow(clippy::unnecessary_wraps)]
fn read_cleanup_history(data_dir: &Path) -> Result<(Option<i64>, i32), String> {
    let recent = CleanupHistoryService::with_data_dir(data_dir).get_recent(1);
    let last = recent.first().map(|entry| {
        entry
            .completed_utc
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| {
                i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
            })
    });
    let count = i32::from(!recent.is_empty());
    Ok((last, count))
}

/// Network stage result: no network probe exists in this build under the L26 allow-list.
#[must_use]
pub fn network_result() -> HealthCheckStageResult {
    HealthCheckStageResult::unavailable(
        fpm_system::HealthStage::Network,
        "Unavailable: Network diagnostics are not available in this build because the network allow-list allows no network probe.",
    )
}

/// Default settings stage result from the live Restore drift measurement.
#[must_use]
pub fn defaults_result() -> HealthCheckStageResult {
    let drift = crate::restore_defaults::measure();
    let Some(rows) = drift.get("rows").and_then(Value::as_array) else {
        return fpm_system::defaults_unavailable("the drift report had no rows.");
    };
    let available = rows
        .iter()
        .filter(|row| row.get("isAvailable").and_then(Value::as_bool) == Some(true))
        .count();
    if available == 0 {
        return fpm_system::defaults_unavailable("no default-setting row could be measured.");
    }
    let changed = drift
        .get("changedCount")
        .and_then(Value::as_u64)
        .and_then(|count| usize::try_from(count).ok())
        .unwrap_or(0);
    fpm_system::defaults_stage(changed, available)
}

/// Reads only the sources the score needs (PC readings, quarantine and cleanup history).
#[must_use]
pub fn read_score_inputs(data_dir: &Path) -> HealthScoreInputs {
    let readings = HealthReadings {
        pc: pc_input(),
        space: Err("Not read for the score.".to_owned()),
        apps: Err("Not read for the score.".to_owned()),
        usage: Err("Not read for the score.".to_owned()),
        startup: Err("Not read for the score.".to_owned()),
        quarantine: read_quarantine(data_dir),
        cleanup: read_cleanup_history(data_dir),
    };
    score_inputs(&readings)
}

pub fn iso_utc_now() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0));
    iso_from_unix(seconds)
}

fn iso_from_unix(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rem = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}
