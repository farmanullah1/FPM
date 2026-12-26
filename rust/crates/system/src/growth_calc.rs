// SPDX-License-Identifier: GPL-3.0-or-later
//! Growth Watch forecast calculator and timestamp helpers ported from `StorageGrowthModels`
//! (`GrowthForecastCalculator`) for card V10-R3-04.

use fpm_core::format_bytes;

use crate::growth_models::{
    BASELINE_FLOOR_BYTES, ForecastConfidence, GrowthAvailability, MINIMUM_SAMPLES,
    MINIMUM_SPAN_DAYS, SECONDS_PER_DAY, STABLE_TOLERANCE_BYTES, UNUSUAL_GROWTH_FLOOR_BYTES,
    VolumeGrowthRow, VolumeLimits, VolumePoint, VolumeSnapshot,
};

/// Formats a slope as `+1.5 GB/day` or `-2 MB/day`.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn change_text(slope: f64) -> String {
    let sign = if slope >= 0.0 { "+" } else { "-" };
    format!("{sign}{}/day", format_bytes(slope.abs() as i64))
}

/// Formats a number with `0.#` (one decimal only when needed).
#[must_use]
pub fn format_one_decimal(value: f64) -> String {
    let rounded = (value * 10.0).round_ties_even() / 10.0;
    if (rounded.fract()).abs() < 1e-9 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

/// Confidence rule (`ConfidenceFor`).
#[must_use]
pub fn confidence_for(samples: usize, span_days: f64, r2: f64) -> ForecastConfidence {
    if samples >= 7 && span_days >= 3.0 && r2 >= 0.8 {
        ForecastConfidence::High
    } else if samples >= 4 && span_days >= 2.0 && r2 >= 0.5 {
        ForecastConfidence::Medium
    } else {
        ForecastConfidence::Low
    }
}

#[allow(clippy::cast_precision_loss)]
fn days_since(first: i64, point: i64) -> f64 {
    (point - first) as f64 / SECONDS_PER_DAY
}

#[allow(clippy::cast_precision_loss)]
fn slope(points: &[VolumePoint]) -> f64 {
    let first = points[0].captured_utc;
    let count = points.len() as f64;
    let mean_x = points
        .iter()
        .map(|point| days_since(first, point.captured_utc))
        .sum::<f64>()
        / count;
    let mean_y = points
        .iter()
        .map(|point| point.free_bytes as f64)
        .sum::<f64>()
        / count;
    let mut covariance = 0.0;
    let mut variance = 0.0;
    for point in points {
        let x = days_since(first, point.captured_utc) - mean_x;
        let y = point.free_bytes as f64 - mean_y;
        covariance += x * y;
        variance += x * x;
    }
    if variance <= 0.0 {
        0.0
    } else {
        covariance / variance
    }
}

#[allow(clippy::cast_precision_loss)]
fn r_squared(points: &[VolumePoint], slope: f64) -> f64 {
    let first = points[0].captured_utc;
    let count = points.len() as f64;
    let mean = points
        .iter()
        .map(|point| point.free_bytes as f64)
        .sum::<f64>()
        / count;
    let mean_days = points
        .iter()
        .map(|point| days_since(first, point.captured_utc))
        .sum::<f64>()
        / count;
    let intercept = mean - slope * mean_days;
    let mut total = 0.0;
    let mut residual = 0.0;
    for point in points {
        let days = days_since(first, point.captured_utc);
        let predicted = intercept + slope * days;
        total += (point.free_bytes as f64 - mean).powi(2);
        residual += (point.free_bytes as f64 - predicted).powi(2);
    }
    if total <= 0.0 {
        0.0
    } else {
        (1.0 - residual / total).clamp(0.0, 1.0)
    }
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        f64::midpoint(values[middle - 1], values[middle])
    }
}

#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn add_unusual_growth_alert(alerts: &mut Vec<String>, volume: &str, points: &[VolumePoint]) {
    if points.len() < 3 {
        return;
    }
    let mut daily_drops = Vec::new();
    for index in 1..points.len() - 1 {
        let days = days_since(points[index - 1].captured_utc, points[index].captured_utc);
        if days > 0.0 {
            daily_drops
                .push((points[index - 1].free_bytes - points[index].free_bytes) as f64 / days);
        }
    }
    let last = points.len() - 1;
    let last_days = days_since(points[last - 1].captured_utc, points[last].captured_utc);
    if last_days <= 0.0 || daily_drops.is_empty() {
        return;
    }
    let last_drop = (points[last - 1].free_bytes - points[last].free_bytes) as f64 / last_days;
    let baseline = BASELINE_FLOOR_BYTES.max(median(&mut daily_drops));
    if last_drop >= UNUSUAL_GROWTH_FLOOR_BYTES && last_drop >= baseline * 2.0 {
        alerts.push(format!(
            "{volume}: free space fell {} in the last day, well above the {}/day baseline. \
Review recent downloads or app caches; FPM makes no change.",
            format_bytes(last_drop as i64),
            format_bytes(baseline as i64),
        ));
    }
}

fn local_date_text(secs: i64) -> String {
    let full = crate::local_time::local_minute_text(secs);
    full.chars().take(10).collect()
}

/// Analyzes one volume with the oracle rules (`GrowthForecastCalculator.Analyze`).
#[must_use]
#[allow(
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation
)]
pub fn analyze(
    current: &VolumeSnapshot,
    points: &[VolumePoint],
    limits: &VolumeLimits,
    now_utc: i64,
) -> VolumeGrowthRow {
    let mut alerts = Vec::new();
    let used = current.used_bytes();
    if limits.budget_used_bytes() > 0 && used > limits.budget_used_bytes() {
        alerts.push(format!(
            "{}: used space {} is above the {} GB budget.",
            current.name,
            format_bytes(used),
            format_one_decimal(limits.budget_used_gb),
        ));
    }

    if points.len() < 2 {
        return row(
            current,
            points.len(),
            0.0,
            0.0,
            GrowthAvailability::NoSnapshot,
            ForecastConfidence::None,
            None,
            "No snapshot has been stored for this volume yet. FPM records one when the page opens, \
at most every six hours."
                .to_owned(),
            limits,
            alerts,
        );
    }

    let span = days_since(
        points[0].captured_utc,
        points[points.len() - 1].captured_utc,
    );
    if points.len() < MINIMUM_SAMPLES || span < MINIMUM_SPAN_DAYS {
        return row(
            current,
            points.len(),
            span,
            0.0,
            GrowthAvailability::NotEnoughData,
            ForecastConfidence::None,
            None,
            format!(
                "{} snapshot(s) so far; a forecast needs {MINIMUM_SAMPLES} over at least one day.",
                points.len()
            ),
            limits,
            alerts,
        );
    }

    let slope_value = slope(points);
    let r2 = r_squared(points, slope_value);
    let confidence = confidence_for(points.len(), span, r2);
    add_unusual_growth_alert(&mut alerts, &current.name, points);

    if limits.minimum_free_bytes() > 0 && current.free_bytes <= limits.minimum_free_bytes() {
        alerts.push(format!(
            "{}: free space {} is already at or below the {} GB minimum.",
            current.name,
            format_bytes(current.free_bytes),
            format_one_decimal(limits.minimum_free_gb),
        ));
        return row(
            current,
            points.len(),
            span,
            slope_value,
            GrowthAvailability::BelowThreshold,
            confidence,
            Some(local_date_text(now_utc)),
            "Free space is below the configured minimum now.".to_owned(),
            limits,
            alerts,
        );
    }

    if slope_value > -STABLE_TOLERANCE_BYTES {
        return row(
            current,
            points.len(),
            span,
            slope_value,
            GrowthAvailability::Stable,
            confidence,
            None,
            format!(
                "Free space is holding steady ({}).",
                change_text(slope_value)
            ),
            limits,
            alerts,
        );
    }

    if limits.minimum_free_bytes() <= 0 {
        return row(
            current,
            points.len(),
            span,
            slope_value,
            GrowthAvailability::Stable,
            confidence,
            None,
            format!(
                "Free space is changing at {}, but no minimum is set, so FPM does not forecast a \
low-space date.",
                change_text(slope_value)
            ),
            limits,
            alerts,
        );
    }

    let days_until = (current.free_bytes - limits.minimum_free_bytes()) as f64 / -slope_value;
    let date = now_utc.saturating_add((days_until * SECONDS_PER_DAY).round() as i64);
    let date_text = local_date_text(date);
    row(
        current,
        points.len(),
        span,
        slope_value,
        GrowthAvailability::Forecast,
        confidence,
        Some(date_text.clone()),
        format!(
            "At {} the {} GB minimum arrives around {date_text} ({} days).",
            change_text(slope_value),
            format_one_decimal(limits.minimum_free_gb),
            format_one_decimal(days_until),
        ),
        limits,
        alerts,
    )
}

#[allow(clippy::too_many_arguments)]
fn row(
    current: &VolumeSnapshot,
    sample_count: usize,
    span_days: f64,
    daily_change_bytes: f64,
    availability: GrowthAvailability,
    confidence: ForecastConfidence,
    low_space_date: Option<String>,
    message: String,
    limits: &VolumeLimits,
    alerts: Vec<String>,
) -> VolumeGrowthRow {
    VolumeGrowthRow {
        name: current.name.clone(),
        total_bytes: current.total_bytes,
        free_bytes: current.free_bytes,
        sample_count,
        span_days,
        daily_change_bytes,
        availability,
        confidence,
        low_space_date,
        message,
        limits: limits.clone(),
        alerts,
    }
}

/// Formats Unix seconds as ISO 8601 UTC `yyyy-MM-ddTHH:mm:ssZ`.
#[must_use]
pub fn format_iso_utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let seconds = secs.rem_euclid(86_400);
    let (year, month, day) = crate::local_time::civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

/// Parses an ISO 8601 timestamp (UTC `Z`, fraction ignored, offset `+hh:mm` applied) to Unix
/// seconds. Returns `None` for an unreadable value.
#[must_use]
pub fn parse_iso_utc(text: &str) -> Option<i64> {
    let value = text.trim();
    if value.len() < 19 {
        return None;
    }
    let year: i64 = value.get(0..4)?.parse().ok()?;
    let month: i64 = value.get(5..7)?.parse().ok()?;
    let day: i64 = value.get(8..10)?.parse().ok()?;
    let hour: i64 = value.get(11..13)?.parse().ok()?;
    let minute: i64 = value.get(14..16)?.parse().ok()?;
    let second: i64 = value.get(17..19)?.parse().ok()?;
    let mut secs = crate::local_time::days_from_civil(year, month, day) * 86_400
        + hour * 3600
        + minute * 60
        + second;
    let rest = &value[19..];
    if let Some(offset_pos) = rest.find(['+', '-']) {
        let sign = if rest.as_bytes()[offset_pos] == b'-' {
            -1
        } else {
            1
        };
        let offset = &rest[offset_pos + 1..];
        let bytes = offset.as_bytes();
        if bytes.len() >= 5 {
            let off_hours: i64 = offset
                .get(0..2)
                .and_then(|part| part.parse().ok())
                .unwrap_or(0);
            let off_minutes: i64 = offset
                .get(3..5)
                .and_then(|part| part.parse().ok())
                .unwrap_or(0);
            secs -= sign * (off_hours * 3600 + off_minutes * 60);
        }
    }
    Some(secs)
}
