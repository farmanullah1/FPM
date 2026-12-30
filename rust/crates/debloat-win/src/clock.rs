// SPDX-License-Identifier: GPL-3.0-or-later
//! UTC clock formatting and run-id generation for the debloat engine.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

pub(crate) fn utc_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

pub(crate) fn new_run_id(now: u64) -> String {
    let (year, month, day, hour, minute, second) = parts(now);
    let counter = RUN_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}-{counter:06x}")
}

pub(crate) fn format_stamp(now: u64) -> String {
    let (year, month, day, hour, minute, second) = parts(now);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub(crate) fn format_created(now: u64) -> String {
    let (year, month, day, hour, minute, second) = parts(now);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

fn parts(epoch: u64) -> (i64, u32, u32, u32, u32, u32) {
    let seconds = epoch % 86_400;
    let days = i64::try_from(epoch / 86_400).unwrap_or(0);
    let (year, month, day) = civil_from_days(days);
    (
        year,
        month,
        day,
        u32::try_from(seconds / 3600).unwrap_or(0),
        u32::try_from((seconds % 3600) / 60).unwrap_or(0),
        u32::try_from(seconds % 60).unwrap_or(0),
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = u32::try_from(day_of_year - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(mp + if mp < 10 { 3 } else { -9 }).unwrap_or(1);
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}
