// SPDX-License-Identifier: GPL-3.0-or-later
//! UTC timestamp for report file names and headers, without a calendar dependency.

use std::time::{SystemTime, UNIX_EPOCH};

/// Current UTC time as `2026-12-22T16:05:09.123Z`.
#[must_use]
pub fn now_utc() -> String {
    format_utc(SystemTime::now())
}

/// Formats an instant as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
///
/// A time before the Unix epoch is reported as the epoch, which is what a clock that has not been
/// set correctly produces.
#[must_use]
pub fn format_utc(time: SystemTime) -> String {
    let since_epoch = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let total_millis = since_epoch.as_millis();
    let millis = total_millis % 1000;
    let total_seconds = total_millis / 1000;
    let seconds_of_day = total_seconds % 86_400;
    let days = i64::try_from(total_seconds / 86_400).unwrap_or(0);

    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Compact UTC stamp used in crash file names: `YYYYMMDD-HHMMSS-mmm`.
#[must_use]
pub fn file_stamp(time: SystemTime) -> String {
    let iso = format_utc(time);
    let date: String = iso[..10]
        .chars()
        .filter(|character| *character != '-')
        .collect();
    let clock: String = iso[11..19]
        .chars()
        .filter(|character| *character != ':')
        .collect();
    let millis = &iso[20..23];
    format!("{date}-{clock}-{millis}")
}

/// Civil date for a day count since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = u32::try_from(day_of_year - (153 * month_prime + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    })
    .unwrap_or(1);
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn formats_a_known_instant() {
        let instant = UNIX_EPOCH + Duration::from_millis(1_796_979_600_123);
        assert_eq!(format_utc(instant), "2026-12-11T09:00:00.123Z");
        assert_eq!(file_stamp(instant), "20261211-090000-123");
    }

    #[test]
    fn epoch_is_valid() {
        assert_eq!(format_utc(UNIX_EPOCH), "1970-01-01T00:00:00.000Z");
    }
}
