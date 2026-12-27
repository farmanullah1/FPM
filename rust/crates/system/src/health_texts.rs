// SPDX-License-Identifier: GPL-3.0-or-later
//! Health stage detail formatting and previous-check texts (card V10-R3-05), ported from the
//! pure formatting parts of C# `HealthCheckService` and `HealthCheckViewModel.Result`.

use fpm_core::format_bytes;

use crate::health_models::{HealthCheckStageResult, HealthStage};
use crate::local_time::days_from_civil;

/// One drive reading for the PC information stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcDriveReading {
    /// Drive name, e.g. `C:\`.
    pub name: String,
    /// Free bytes.
    pub free_bytes: i64,
    /// Total bytes.
    pub total_bytes: i64,
}

/// Memory reading for the PC information stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcMemoryReading {
    /// Installed physical memory in bytes.
    pub total_physical_bytes: u64,
    /// Load percentage.
    pub load_percent: u32,
}

/// Raw readings for the PC information stage. Each `Err` is the failure message; the C# service
/// catches each source separately and reports the reasons joined by `"; "`.
#[derive(Debug, Clone)]
pub struct PcInformationInput {
    /// Fixed drives result.
    pub drives: Result<Vec<PcDriveReading>, String>,
    /// Memory snapshot result.
    pub memory: Result<Option<PcMemoryReading>, String>,
    /// Last boot duration in milliseconds; `Ok(None)` means no sample was available.
    pub boot_last_ms: Result<Option<f64>, String>,
    /// Highest measured temperature in Celsius; `Ok(None)` means no sensor reading.
    pub temperature_max_c: Result<Option<f64>, String>,
}

impl Default for PcInformationInput {
    fn default() -> Self {
        Self {
            drives: Ok(Vec::new()),
            memory: Ok(None),
            boot_last_ms: Ok(None),
            temperature_max_c: Ok(None),
        }
    }
}

fn format_percent_whole(value: f64) -> String {
    format!("{value:.0}")
}

/// Builds the PC information stage (`HealthCheckService.PcInformationAsync`).
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn pc_information_stage(input: &PcInformationInput) -> HealthCheckStageResult {
    let mut parts: Vec<String> = Vec::new();
    let mut reasons: Vec<String> = Vec::new();

    match &input.drives {
        Ok(drives) => {
            parts.push(format!("{} drive(s)", drives.len()));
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
                let free_percent = drive.free_bytes as f64 / drive.total_bytes as f64 * 100.0;
                parts.push(format!(
                    "{}% free on {}",
                    format_percent_whole(free_percent),
                    drive.name
                ));
            }
        }
        Err(message) => reasons.push(format!("drive space: {message}")),
    }

    match &input.memory {
        Ok(Some(memory)) => {
            let total = i64::try_from(memory.total_physical_bytes).unwrap_or(i64::MAX);
            parts.push(format!(
                "{} RAM, {}% in use",
                format_bytes(total),
                memory.load_percent
            ));
        }
        Ok(None) => {}
        Err(message) => reasons.push(format!("memory: {message}")),
    }

    match &input.boot_last_ms {
        Ok(Some(milliseconds)) => {
            let seconds = milliseconds / 1000.0;
            parts.push(format!("last boot {seconds:.1} s"));
        }
        Ok(None) => {}
        Err(message) => reasons.push(format!("boot time: {message}")),
    }

    match &input.temperature_max_c {
        Ok(Some(celsius)) => {
            parts.push(format!("{} °C", format_percent_whole(*celsius)));
        }
        Ok(None) => {}
        Err(message) => reasons.push(format!("temperature: {message}")),
    }

    if parts.is_empty() {
        HealthCheckStageResult::unavailable(
            HealthStage::PcInformation,
            format!("No system reading was available: {}", reasons.join("; ")),
        )
    } else {
        HealthCheckStageResult::done(HealthStage::PcInformation, parts.join(" · "))
    }
}

/// Builds the Space cleanup stage from a full cleanup scan summary.
#[must_use]
pub fn space_stage(
    total_bytes: i64,
    items: usize,
    safe_bytes: i64,
    caution_bytes: i64,
) -> HealthCheckStageResult {
    let detail = format!(
        "{} across {items} candidate(s) (safe {} · caution {})",
        format_bytes(total_bytes),
        format_bytes(safe_bytes),
        format_bytes(caution_bytes)
    );
    let mut result = HealthCheckStageResult::done(HealthStage::Space, detail);
    result.bytes = Some(total_bytes);
    result.items = Some(i32::try_from(items).unwrap_or(i32::MAX));
    result
}

/// Builds the Apps stage from the installed-app count and the largest measured app.
#[must_use]
pub fn apps_stage(count: usize, largest: Option<(&str, i64)>) -> HealthCheckStageResult {
    let detail = match largest {
        None => format!("{count} app(s) installed; no size was reported by the registry."),
        Some((name, bytes)) => format!(
            "{count} app(s) installed · largest {name} ({})",
            format_bytes(bytes)
        ),
    };
    let mut result = HealthCheckStageResult::done(HealthStage::Apps, detail);
    result.bytes = largest.map(|(_, bytes)| bytes);
    result.items = Some(i32::try_from(count).unwrap_or(i32::MAX));
    result
}

/// Builds the Usage traces stage from measured shell history counts.
#[must_use]
pub fn usage_traces_stage(recent: usize, jump: usize, run: usize) -> HealthCheckStageResult {
    let total = recent + jump + run;
    let detail = format!(
        "{recent} recent item(s) · {jump} jump-list entr(ies) · {run} Run dialog entr(ies)"
    );
    let mut result = HealthCheckStageResult::done(HealthStage::UsageTraces, detail);
    result.items = Some(i32::try_from(total).unwrap_or(i32::MAX));
    result
}

/// Usage traces stage when the history could not be read.
#[must_use]
pub fn usage_traces_unavailable(reason: &str) -> HealthCheckStageResult {
    HealthCheckStageResult::unavailable(
        HealthStage::UsageTraces,
        format!("The shell history could not be counted: {reason}"),
    )
}

/// Builds the Default settings stage from a drift report summary.
#[must_use]
pub fn defaults_stage(changed: usize, available: usize) -> HealthCheckStageResult {
    let detail = if changed == 0 {
        format!("No default-setting drift across {available} measured row(s).")
    } else {
        format!(
            "{changed} default setting(s) differ from the accepted baseline; open Restore to review them."
        )
    };
    HealthCheckStageResult::done(HealthStage::Defaults, detail)
}

/// Default settings stage when the drift check could not run.
#[must_use]
pub fn defaults_unavailable(reason: &str) -> HealthCheckStageResult {
    HealthCheckStageResult::unavailable(
        HealthStage::Defaults,
        format!("The default-settings drift check could not run: {reason}"),
    )
}

/// Builds the Startup stage from enabled and total startup entries.
#[must_use]
pub fn startup_stage(enabled: usize, total: usize) -> HealthCheckStageResult {
    let detail = format!(
        "{enabled} of {total} startup entr(ies) enabled; measured impact arrives with the Startup page."
    );
    let mut result = HealthCheckStageResult::done(HealthStage::Startup, detail);
    result.items = Some(i32::try_from(enabled).unwrap_or(i32::MAX));
    result
}

/// Builds the Network stage from a diagnostics summary.
#[must_use]
pub fn network_stage(
    overall_status: &str,
    adapter: Option<&str>,
    has_internet: bool,
) -> HealthCheckStageResult {
    let adapter = adapter.unwrap_or("no adapter");
    let reach = if has_internet {
        "internet reachable"
    } else {
        "no internet"
    };
    HealthCheckStageResult::done(
        HealthStage::Network,
        format!("{overall_status} · {adapter} · {reach}"),
    )
}

/// Parses `yyyy-MM-dd` into days since 1970-01-01.
fn parse_date_days(text: &str) -> Option<i64> {
    let mut parts = text.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

/// Relative wording for a previous check (`DescribePreviousCheck` / `Relative`).
///
/// `previous_local` is the stored UTC timestamp converted to local `yyyy-MM-dd HH:mm…`;
/// `today_date` is today's local `yyyy-MM-dd`.
#[must_use]
pub fn relative_check_time(previous_local: &str, today_date: &str) -> Option<String> {
    let trimmed = previous_local.trim();
    if trimmed.len() < 16 {
        return None;
    }
    let (date_part, time_part) = trimmed.split_once(' ')?;
    let previous_days = parse_date_days(date_part)?;
    let today_days = parse_date_days(today_date)?;
    let hh_mm: String = time_part.chars().take(5).collect();
    let days = today_days - previous_days;
    Some(if days <= 0 {
        format!("today at {hh_mm}")
    } else if days == 1 {
        format!("yesterday at {hh_mm}")
    } else {
        format!("{days} days ago")
    })
}

/// Previous-check sentence (`HealthCheckViewModel.DescribePreviousCheck`), or empty when no
/// previous check exists or the timestamp cannot be parsed.
#[must_use]
pub fn previous_check_text(status: &str, previous_local: Option<&str>, today_date: &str) -> String {
    let Some(previous_local) = previous_local else {
        return String::new();
    };
    let Some(when) = relative_check_time(previous_local, today_date) else {
        return String::new();
    };
    if status.trim().is_empty() {
        format!("Previous check {when}.")
    } else {
        format!("Previous check {when} — {status}.")
    }
}

/// Formats a UTC timestamp given as local `yyyy-MM-dd HH:mm:ss` into `yyyy-MM-dd HH:mm` for the
/// checked date and export file name. Returns `None` when the text is too short.
#[must_use]
pub fn local_minute_of_timestamp(local_timestamp: &str) -> Option<String> {
    let trimmed = local_timestamp.trim();
    if trimmed.len() < 16 {
        return None;
    }
    Some(trimmed.chars().take(16).collect())
}

/// `yyyyMMdd-HHmm` file stamp from local `yyyy-MM-dd HH:mm…`.
#[must_use]
pub fn export_file_stamp(local_timestamp: &str) -> Option<String> {
    let minute = local_minute_of_timestamp(local_timestamp)?;
    let digits: String = minute.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 12 {
        return None;
    }
    Some(format!("{}-{}", &digits[0..8], &digits[8..12]))
}

impl PcInformationInput {
    /// Convenience constructor for all-unavailable input with reasons.
    #[must_use]
    pub fn unavailable(reasons: &[&str]) -> Self {
        let reason = reasons.join("; ");
        Self {
            drives: Err(reason.clone()),
            memory: Err(reason.clone()),
            boot_last_ms: Err(reason.clone()),
            temperature_max_c: Err(reason),
        }
    }
}

/// Constant statuses from `HealthScoreViewModel` and `HealthCheckViewModel`.
pub const SCORE_REFRESHED_STATUS: &str = "Health score refreshed.";
/// Prefix when evaluating the score fails.
pub const SCORE_FAILED_PREFIX: &str = "The health score could not be calculated: ";
/// Card message after the score is read (`HealthCheckViewModel.ApplyScore` fallback).
pub const SCORE_UNAVAILABLE_BAND: &str = "Score unavailable";
/// Fallback message when the score cannot be read.
pub const SCORE_UNAVAILABLE_MESSAGE: &str =
    "The health score could not be read; the cards still show the measured checks.";
