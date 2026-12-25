// SPDX-License-Identifier: GPL-3.0-or-later
//! Timestamp helpers for quarantine entries, cleanup history and restore points (card
//! V10-R2-04). No calendar dependency: UTC values use the proleptic Gregorian calendar and
//! local display text goes through `fpm-win` on Windows.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Formats `time` as `yyyy-MM-ddTHH:mm:ssZ`, compatible with C# `DateTime` JSON text.
#[must_use]
pub(crate) fn format_utc_iso(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |value| {
        i64::try_from(value.as_secs()).unwrap_or(i64::MAX)
    });
    let days = seconds.div_euclid(86_400);
    let secs = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3_600,
        (secs % 3_600) / 60,
        secs % 60
    )
}

/// Parses a UTC ISO-8601 timestamp such as `2026-01-01T00:00:00Z` or `2026-01-01T00:00:00.123Z`.
#[must_use]
pub(crate) fn parse_utc_iso(text: &str) -> Option<SystemTime> {
    let trimmed = text.trim();
    let (date, rest) = trimmed.split_once(['T', ' '])?;
    let mut date_parts = date.split('-');
    let year = date_parts.next()?.parse::<i64>().ok()?;
    let month = date_parts.next()?.parse::<i64>().ok()?;
    let day = date_parts.next()?.parse::<i64>().ok()?;
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let time_text = rest
        .trim_end_matches('Z')
        .trim_end_matches("+00:00")
        .split('.')
        .next()?;
    let mut time_parts = time_text.split(':');
    let hour = time_parts.next()?.parse::<i64>().ok()?;
    let minute = time_parts.next()?.parse::<i64>().ok()?;
    let second = time_parts.next().unwrap_or("0").parse::<i64>().ok()?;
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let days = days_from_civil(year, month, day);
    let total = days
        .checked_mul(86_400)?
        .checked_add(hour * 3_600 + minute * 60 + second)?;
    let seconds = u64::try_from(total).ok()?;
    Some(UNIX_EPOCH + Duration::from_secs(seconds))
}

/// Formats `time` as ISO UTC (`yyyy-MM-ddTHH:mm:ssZ`) for the settings and manifest files.
#[must_use]
pub fn format_utc_time(time: SystemTime) -> String {
    format_utc_iso(time)
}

/// Parses an ISO UTC timestamp written by the C# or Rust build; `None` when the text is not a
/// valid UTC timestamp.
#[must_use]
pub fn parse_utc_time(text: &str) -> Option<SystemTime> {
    parse_utc_iso(text)
}

/// Formats `time` as local `yyyy-MM-dd HH:mm`, matching C# `ToLocalTime().ToString("yyyy-MM-dd HH:mm")`.
#[must_use]
pub fn format_local_minute(time: SystemTime) -> String {
    #[cfg(windows)]
    if let Ok(text) = fpm_win::local_timestamp(time)
        && text.len() >= 16
    {
        return text[..16].to_owned();
    }
    let iso = format_utc_iso(time);
    format!("{} {}", &iso[..10], &iso[11..16])
}

/// Normalises an ISO local timestamp (`2026-12-24T08:30:00`) to `2026-12-24 08:30`.
#[must_use]
pub(crate) fn local_minute_from_text(text: &str) -> String {
    let trimmed = text.trim();
    if let Some((date, rest)) = trimmed.split_once(['T', ' '])
        && date.len() == 10
        && rest.len() >= 5
    {
        return format!("{date} {}", &rest[..5]);
    }
    trimmed.to_owned()
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = u32::try_from(day_of_year - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * mp + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// Serde helpers that write a `SystemTime` as ISO UTC text.
pub(crate) mod iso_utc {
    use std::time::SystemTime;

    use serde::{Deserialize, Deserializer, Serializer};

    /// Writes `time` as `yyyy-MM-ddTHH:mm:ssZ`.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub fn serialize<S: Serializer>(time: &SystemTime, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&super::format_utc_iso(*time))
    }

    /// Reads an ISO UTC timestamp.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<SystemTime, D::Error> {
        let text = String::deserialize(deserializer)?;
        super::parse_utc_iso(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid UTC timestamp {text}")))
    }
}

#[cfg(test)]
mod tests {
    use super::{format_utc_iso, local_minute_from_text, parse_utc_iso};
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn iso_round_trips() {
        let time = UNIX_EPOCH + Duration::from_hours(490_712);
        let text = format_utc_iso(time);
        assert_eq!(text, "2025-12-24T08:00:00Z");
        assert_eq!(parse_utc_iso(&text), Some(time));
        assert_eq!(parse_utc_iso("not a time"), None);
    }

    #[test]
    fn local_text_is_normalised() {
        assert_eq!(
            local_minute_from_text("2026-12-24T08:30:00"),
            "2026-12-24 08:30"
        );
        assert_eq!(local_minute_from_text("plain"), "plain");
    }
}
