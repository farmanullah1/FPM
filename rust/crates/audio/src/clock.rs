// SPDX-License-Identifier: GPL-3.0-or-later
//! Clock abstraction for journal timestamps (card V10-R4-01).
//!
//! The C# oracle records a `DateTimeOffset` serialized as RFC 3339 with an explicit offset
//! (`2026-12-18T14:02:00+00:00`). The Rust port stores the timestamp as that text; the default
//! clock formats the current UTC time in the same shape.

use std::time::{SystemTime, UNIX_EPOCH};

/// Source of journal timestamps.
pub trait Clock: Send + Sync {
    /// Current time as RFC 3339 text with a `+00:00` offset.
    fn now(&self) -> String;
}

/// Production clock backed by [`SystemTime`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> String {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| {
                i64::try_from(duration.as_secs()).unwrap_or(i64::MAX)
            });
        format_unix_seconds(seconds)
    }
}

/// Formats whole seconds since the Unix epoch as `YYYY-MM-DDTHH:MM:SS+00:00` (UTC).
#[must_use]
pub fn format_unix_seconds(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let time_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = time_of_day / 3_600;
    let minute = (time_of_day % 3_600) / 60;
    let second = time_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}+00:00")
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_known_dates_format_as_rfc3339_utc() {
        assert_eq!(format_unix_seconds(0), "1970-01-01T00:00:00+00:00");
        assert_eq!(
            format_unix_seconds(1_700_000_000),
            "2023-11-14T22:13:20+00:00"
        );
        assert_eq!(
            format_unix_seconds(1_797_602_520),
            "2026-12-18T14:02:00+00:00"
        );
        assert_eq!(
            format_unix_seconds(951_782_400),
            "2000-02-29T00:00:00+00:00"
        );
    }

    #[test]
    fn system_clock_uses_the_same_shape() {
        let now = SystemClock.now();
        assert_eq!(now.len(), 25);
        assert!(now.ends_with("+00:00"));
    }
}
