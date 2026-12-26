// SPDX-License-Identifier: GPL-3.0-or-later
//! Small date/time formatting helpers for the Storage pages (card V10-R3-04). Unix seconds are
//! used in the pure logic so golden vectors stay deterministic.

/// Formats a Unix timestamp as local `yyyy-MM-dd HH:mm` (used by file rows).
#[must_use]
pub fn local_minute_text(secs: i64) -> String {
    #[cfg(windows)]
    {
        let time = unix_system_time(secs);
        fpm_win::local_timestamp(time).map_or_else(
            |_| "Date unavailable".to_owned(),
            |text| text.chars().take(16).collect(),
        )
    }
    #[cfg(not(windows))]
    {
        let minutes = secs.div_euclid(60);
        let hour = minutes.rem_euclid(60);
        let days = minutes.div_euclid(60);
        let (year, month, day) = civil_from_days(days);
        format!(
            "{year:04}-{month:02}-{day:02} {:02}:{:02}",
            hour.div_euclid(60),
            hour.rem_euclid(60)
        )
    }
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
#[must_use]
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * month_index + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Civil date for days since 1970-01-01 (Howard Hinnant's algorithm).
#[must_use]
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(windows)]
fn unix_system_time(secs: i64) -> std::time::SystemTime {
    use std::time::{Duration, UNIX_EPOCH};
    if secs >= 0 {
        UNIX_EPOCH + Duration::from_secs(u64::try_from(secs).unwrap_or(0))
    } else {
        UNIX_EPOCH - Duration::from_secs(secs.unsigned_abs())
    }
}
