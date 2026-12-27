// SPDX-License-Identifier: GPL-3.0-or-later
//! The six health-score factors ported from C# `HealthScoreModels.cs` (card V10-R3-05).

use fpm_core::format_bytes;

use crate::health_score::{HealthFactor, HealthScoreCalculator, HealthScoreInputs};

/// Computes all six factors in canonical order.
pub(crate) fn factors(inputs: &HealthScoreInputs) -> Vec<HealthFactor> {
    vec![
        disk(inputs),
        memory(inputs),
        quarantine(inputs),
        cleanup(inputs),
        boot(inputs),
        temperature(inputs),
    ]
}

pub(crate) fn unavailable(
    key: &'static str,
    label: &'static str,
    maximum: i32,
    reason: String,
) -> HealthFactor {
    HealthFactor {
        key,
        label,
        maximum_deduction: maximum,
        is_available: false,
        deduction: 0,
        explanation: format!("Unavailable: {reason}"),
        unavailable_reason: Some(reason),
    }
}

pub(crate) fn available(
    key: &'static str,
    label: &'static str,
    maximum: i32,
    deduction: i32,
    explanation: String,
) -> HealthFactor {
    HealthFactor {
        key,
        label,
        maximum_deduction: maximum,
        is_available: true,
        deduction,
        explanation,
        unavailable_reason: None,
    }
}

fn reason_or(reason: Option<&String>, fallback: &str) -> String {
    reason.cloned().unwrap_or_else(|| fallback.to_owned())
}

/// Rounds half away from zero at `decimals` places, then formats with that many decimals.
fn fixed(value: f64, decimals: usize) -> String {
    let scale = if decimals == 0 { 1.0 } else { 10.0 };
    let rounded = (value * scale).round() / scale;
    if decimals == 0 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

#[allow(clippy::cast_possible_truncation)]
fn deduction_below(value: f64, comfort: f64, maximum: i32) -> i32 {
    let shortfall = (comfort - value).max(0.0);
    let points = (shortfall / comfort.max(1.0) * f64::from(maximum)).ceil() as i32;
    points.clamp(0, maximum)
}

#[allow(clippy::cast_possible_truncation)]
fn deduction_above(value: f64, comfort: f64, maximum: i32) -> i32 {
    let excess = (value - comfort).max(0.0);
    let points = (excess / (100.0 - comfort).max(1.0) * f64::from(maximum)).ceil() as i32;
    points.clamp(0, maximum)
}

fn disk(inputs: &HealthScoreInputs) -> HealthFactor {
    let (Some(free), Some(total)) = (inputs.drive_free_bytes, inputs.drive_total_bytes) else {
        return unavailable(
            "disk",
            "Drive space",
            HealthScoreCalculator::DISK_DEDUCTION,
            reason_or(
                inputs.drive_unavailable_reason.as_ref(),
                "No drive reading was available.",
            ),
        );
    };
    if total <= 0 {
        return unavailable(
            "disk",
            "Drive space",
            HealthScoreCalculator::DISK_DEDUCTION,
            reason_or(
                inputs.drive_unavailable_reason.as_ref(),
                "No drive reading was available.",
            ),
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let free_percent = ((free as f64) / (total as f64) * 100.0).clamp(0.0, 100.0);
    if free_percent >= 15.0 {
        return available(
            "disk",
            "Drive space",
            HealthScoreCalculator::DISK_DEDUCTION,
            0,
            format!(
                "{}% free on {}; no deduction at 15% or more.",
                fixed(free_percent, 1),
                inputs.drive_name
            ),
        );
    }
    let points = deduction_below(free_percent, 15.0, HealthScoreCalculator::DISK_DEDUCTION);
    available(
        "disk",
        "Drive space",
        HealthScoreCalculator::DISK_DEDUCTION,
        points,
        format!(
            "{}% free on {} is below the 15% comfort line.",
            fixed(free_percent, 1),
            inputs.drive_name
        ),
    )
}

fn memory(inputs: &HealthScoreInputs) -> HealthFactor {
    let Some(used) = inputs.memory_used_percent else {
        return unavailable(
            "memory",
            "Memory pressure",
            HealthScoreCalculator::MEMORY_DEDUCTION,
            reason_or(
                inputs.memory_unavailable_reason.as_ref(),
                "No memory reading was available.",
            ),
        );
    };
    if used <= 70.0 {
        return available(
            "memory",
            "Memory pressure",
            HealthScoreCalculator::MEMORY_DEDUCTION,
            0,
            format!(
                "{}% of RAM in use; no deduction at 70% or less.",
                fixed(used, 0)
            ),
        );
    }
    let points = deduction_above(used, 70.0, HealthScoreCalculator::MEMORY_DEDUCTION);
    available(
        "memory",
        "Memory pressure",
        HealthScoreCalculator::MEMORY_DEDUCTION,
        points,
        format!("{}% of RAM in use.", fixed(used, 0)),
    )
}

fn quarantine(inputs: &HealthScoreInputs) -> HealthFactor {
    let Some(bytes) = inputs.quarantine_bytes else {
        return unavailable(
            "quarantine",
            "Quarantine backlog",
            HealthScoreCalculator::QUARANTINE_DEDUCTION,
            reason_or(
                inputs.quarantine_unavailable_reason.as_ref(),
                "The quarantine list could not be read.",
            ),
        );
    };
    if inputs.quarantine_file_count <= 0 {
        return available(
            "quarantine",
            "Quarantine backlog",
            HealthScoreCalculator::QUARANTINE_DEDUCTION,
            0,
            "Quarantine is empty.".to_owned(),
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let scaled =
        (bytes as f64) / 1_073_741_824.0 * f64::from(HealthScoreCalculator::QUARANTINE_DEDUCTION);
    #[allow(clippy::cast_possible_truncation)]
    let points = (scaled.ceil() as i32).clamp(1, HealthScoreCalculator::QUARANTINE_DEDUCTION);
    available(
        "quarantine",
        "Quarantine backlog",
        HealthScoreCalculator::QUARANTINE_DEDUCTION,
        points,
        format!(
            "{} file(s), {}, waiting to be restored or purged.",
            inputs.quarantine_file_count,
            format_bytes(bytes)
        ),
    )
}

fn cleanup(inputs: &HealthScoreInputs) -> HealthFactor {
    if let Some(reason) = &inputs.cleanup_unavailable_reason {
        return unavailable(
            "cleanup",
            "Cleanup recency",
            HealthScoreCalculator::CLEANUP_DEDUCTION,
            reason.clone(),
        );
    }
    let Some(last) = inputs
        .last_cleanup_utc
        .filter(|_| inputs.cleanup_run_count > 0)
    else {
        return unavailable(
            "cleanup",
            "Cleanup recency",
            HealthScoreCalculator::CLEANUP_DEDUCTION,
            "No cleanup run recorded yet, so there is nothing to judge.".to_owned(),
        );
    };
    #[allow(clippy::cast_precision_loss)]
    let days = ((inputs.now_utc - last) as f64 / 86_400.0).max(0.0);
    if days <= 30.0 {
        return available(
            "cleanup",
            "Cleanup recency",
            HealthScoreCalculator::CLEANUP_DEDUCTION,
            0,
            format!("Last cleanup was {} day(s) ago.", fixed(days, 0)),
        );
    }
    let points = deduction_above(days, 30.0, HealthScoreCalculator::CLEANUP_DEDUCTION);
    available(
        "cleanup",
        "Cleanup recency",
        HealthScoreCalculator::CLEANUP_DEDUCTION,
        points,
        format!(
            "Last cleanup was {} days ago, past the 30-day line.",
            fixed(days, 0)
        ),
    )
}

fn boot(inputs: &HealthScoreInputs) -> HealthFactor {
    let Some(seconds) = inputs.last_boot_seconds else {
        return unavailable(
            "boot",
            "Boot time",
            HealthScoreCalculator::BOOT_DEDUCTION,
            reason_or(
                inputs.boot_unavailable_reason.as_ref(),
                "No boot diagnostics event was readable.",
            ),
        );
    };
    if seconds <= 60.0 {
        return available(
            "boot",
            "Boot time",
            HealthScoreCalculator::BOOT_DEDUCTION,
            0,
            format!("Last boot took {} s.", fixed(seconds, 1)),
        );
    }
    let points = deduction_above(seconds, 60.0, HealthScoreCalculator::BOOT_DEDUCTION);
    available(
        "boot",
        "Boot time",
        HealthScoreCalculator::BOOT_DEDUCTION,
        points,
        format!(
            "Last boot took {} s, above the 60 s line.",
            fixed(seconds, 1)
        ),
    )
}

fn temperature(inputs: &HealthScoreInputs) -> HealthFactor {
    let Some(celsius) = inputs.temperature_celsius else {
        return unavailable(
            "temperature",
            "Thermal zone",
            HealthScoreCalculator::TEMPERATURE_DEDUCTION,
            reason_or(
                inputs.temperature_unavailable_reason.as_ref(),
                "No temperature sensor exposed a reading.",
            ),
        );
    };
    if celsius < 80.0 {
        return available(
            "temperature",
            "Thermal zone",
            HealthScoreCalculator::TEMPERATURE_DEDUCTION,
            0,
            format!("{} °C reported.", fixed(celsius, 1)),
        );
    }
    let points = deduction_above(celsius, 80.0, HealthScoreCalculator::TEMPERATURE_DEDUCTION);
    available(
        "temperature",
        "Thermal zone",
        HealthScoreCalculator::TEMPERATURE_DEDUCTION,
        points,
        format!(
            "{} °C reported, at or above the 80 °C line.",
            fixed(celsius, 1)
        ),
    )
}
