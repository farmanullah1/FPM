// SPDX-License-Identifier: GPL-3.0-or-later
//! Boot time pure logic ported from C# `BootTimeModels` and `BootTimeViewModel` (card V10-R3-02).
//! Only measured Windows diagnostics events (ID 100) produce a number; empty and unavailable
//! states carry an explanation instead.

/// Number of recent boots kept by `BootTimeViewModel`.
pub const HISTORY_DEPTH: usize = 5;

/// Row label for Windows event IDs, shown by the page intro.
pub const BOOT_EVENT_LABEL: &str = "Windows diagnostics events (ID 100)";

/// Source note at the bottom of the card, matching `BootTimeViewModel.SourceText`.
pub const SOURCE_TEXT: &str = "Measured from Windows diagnostics events (ID 100). Per-app startup impact is not measured, so none is shown.";

/// One boot duration recorded by Windows diagnostics, matching `BootPerformanceSample`.
///
/// `timestamp` is the local `yyyy-MM-dd HH:mm` text; ISO-like text sorts chronologically.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootPerformanceSample {
    /// Local timestamp text `yyyy-MM-dd HH:mm`.
    pub timestamp: String,
    /// Boot duration in milliseconds; values of zero or less are dropped.
    pub boot_milliseconds: i64,
}

impl BootPerformanceSample {
    /// Seconds as a floating-point value, matching `Seconds`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn seconds(&self) -> f64 {
        self.boot_milliseconds as f64 / 1000.0
    }

    /// Seconds text with one decimal, e.g. `25.0 s`.
    #[must_use]
    pub fn seconds_text(&self) -> String {
        format!("{:.1} s", self.seconds())
    }

    /// Timestamp text for the sample row.
    #[must_use]
    pub fn timestamp_text(&self) -> &str {
        &self.timestamp
    }
}

/// Why a boot-time report does or does not contain samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootTimeAvailability {
    /// At least one measured sample exists.
    Measured,
    /// Windows exposed no event 100 with a valid duration.
    NoEvents,
    /// The event log could not be read.
    Unavailable,
}

impl BootTimeAvailability {
    /// Page label matching `BootTimeViewModel.AvailabilityText`.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Measured => "Measured",
            Self::NoEvents => "Nothing recorded yet",
            Self::Unavailable => "Unavailable",
        }
    }
}

/// Newest-first boot measurements plus the texts the page shows, matching `BootTimeReport`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootTimeReport {
    /// Measured, no events or unavailable.
    pub availability: BootTimeAvailability,
    /// Newest-first samples; empty for no events and unavailable.
    pub samples: Vec<BootPerformanceSample>,
    /// Explanation shown above the values.
    pub message: String,
}

impl BootTimeReport {
    /// Initial state before any read, matching `BootTimeReport.Empty`.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            availability: BootTimeAvailability::NoEvents,
            samples: Vec::new(),
            message: "Boot time has not been read yet.".to_owned(),
        }
    }

    /// True when at least one sample exists.
    #[must_use]
    pub fn has_samples(&self) -> bool {
        !self.samples.is_empty()
    }

    /// Newest sample, when present.
    #[must_use]
    pub fn last(&self) -> Option<&BootPerformanceSample> {
        self.samples.first()
    }

    /// Seconds of the newest sample.
    #[must_use]
    pub fn last_seconds(&self) -> Option<f64> {
        self.last().map(BootPerformanceSample::seconds)
    }

    /// Average seconds across all samples.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn average_seconds(&self) -> Option<f64> {
        if self.samples.is_empty() {
            return None;
        }
        let total: f64 = self
            .samples
            .iter()
            .map(BootPerformanceSample::seconds)
            .sum();
        Some(total / self.samples.len() as f64)
    }

    /// `Last boot 25.0 s · 2026-11-29 08:00` or `No boot measurement available.`
    #[must_use]
    pub fn last_boot_text(&self) -> String {
        match self.last() {
            Some(sample) => format!(
                "Last boot {} · {}",
                sample.seconds_text(),
                sample.timestamp_text()
            ),
            None => "No boot measurement available.".to_owned(),
        }
    }

    /// Average sentence or `No average yet.`
    #[must_use]
    pub fn average_text(&self) -> String {
        match self.average_seconds() {
            Some(average) => format!(
                "Average {average:.1} s over the last {} boot(s).",
                self.samples.len()
            ),
            None => "No average yet.".to_owned(),
        }
    }

    /// Trend sentence comparing the last boot with the earlier average.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn trend_text(&self) -> String {
        if self.samples.len() < 2 {
            return "First measured boot; no comparison yet.".to_owned();
        }
        let earlier_total: f64 = self.samples[1..]
            .iter()
            .map(BootPerformanceSample::seconds)
            .sum();
        let earlier_average = earlier_total / (self.samples.len() - 1) as f64;
        let delta = self.samples[0].seconds() - earlier_average;
        let magnitude = (delta.abs() * 10.0).round() / 10.0;
        if magnitude < 0.1 {
            return "The last boot matched the earlier boots.".to_owned();
        }
        let direction = if delta > 0.0 { "slower" } else { "faster" };
        format!("{magnitude:.1} s {direction} than the earlier boot average.")
    }
}

/// Pure analysis of measured boot samples, matching `BootTimeAnalyzer.Build`.
///
/// Drops samples with a duration of zero or less, sorts newest first and caps the list at
/// `maximum.max(1)` rows.
#[must_use]
pub fn build_report(
    samples: Option<&[BootPerformanceSample]>,
    maximum: usize,
    error: Option<&str>,
) -> BootTimeReport {
    if let Some(error) = error.filter(|text| !text.trim().is_empty()) {
        return BootTimeReport {
            availability: BootTimeAvailability::Unavailable,
            samples: Vec::new(),
            message: error.to_owned(),
        };
    }
    let mut ordered: Vec<BootPerformanceSample> = samples
        .unwrap_or(&[])
        .iter()
        .filter(|sample| sample.boot_milliseconds > 0)
        .cloned()
        .collect();
    ordered.sort_by(|left, right| right.timestamp.cmp(&left.timestamp));
    ordered.truncate(maximum.max(1));
    if ordered.is_empty() {
        BootTimeReport {
            availability: BootTimeAvailability::NoEvents,
            samples: ordered,
            message: "Windows has not recorded a boot diagnostics event (ID 100) on this PC yet."
                .to_owned(),
        }
    } else {
        let message = format!(
            "{} boot measurement(s) from Windows diagnostics events.",
            ordered.len()
        );
        BootTimeReport {
            availability: BootTimeAvailability::Measured,
            samples: ordered,
            message,
        }
    }
}

/// One raw event parsed from the Windows event XML: UTC ISO timestamp text and boot duration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawBootEvent {
    /// `SystemTime` attribute value, e.g. `2026-11-29T08:00:00.000Z`.
    pub system_time: String,
    /// `BootTime` data value in milliseconds.
    pub boot_milliseconds: i64,
}

/// Extracts boot events from `wevtutil` XML output. Malformed or zero-duration events are skipped,
/// matching `WindowsBootTimeReader.ReadBootMilliseconds`.
#[must_use]
pub fn parse_boot_events(xml: &str) -> Vec<RawBootEvent> {
    let mut events = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<Event") {
        let block = &rest[start..];
        let end = block
            .find("</Event>")
            .map_or(block.len(), |index| index + 8);
        let event_text = &block[..end];
        if let (Some(system_time), Some(milliseconds)) = (
            attribute_value(event_text, "SystemTime=\""),
            boot_time_value(event_text),
        ) {
            events.push(RawBootEvent {
                system_time: system_time.to_owned(),
                boot_milliseconds: milliseconds,
            });
        }
        rest = &block[end..];
    }
    events
}

fn attribute_value<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn boot_time_value(text: &str) -> Option<i64> {
    let marker = "Name=\"BootTime\"";
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let open = rest.find('>')? + 1;
    let close = rest.find('<')?;
    rest[open..close]
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|value| *value > 0)
}

/// Converts an ISO UTC timestamp (`yyyy-MM-ddTHH:mm:ss[.fff]Z`) to Unix seconds. Returns `None`
/// for malformed text.
#[must_use]
pub fn parse_iso_utc_seconds(text: &str) -> Option<i64> {
    let trimmed = text.trim().trim_end_matches('Z');
    let (date, time) = trimmed.split_once('T')?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let time_main = time.split('.').next()?;
    let mut time_parts = time_main.split(':');
    let hour: i64 = time_parts.next()?.parse().ok()?;
    let minute: i64 = time_parts.next()?.parse().ok()?;
    let second: i64 = time_parts.next()?.parse().ok()?;
    if time_parts.next().is_some() || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let days = days_from_civil(year, i64::from(month), i64::from(day));
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
