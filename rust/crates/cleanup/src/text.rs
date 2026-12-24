// SPDX-License-Identifier: GPL-3.0-or-later
//! Text formatting for cleanup rows, scan results, outcomes and drive measurements, ported
//! from C# `CleanupCandidate`/`CleanupScanResult`/`CleanupItemResult`/`CleanupDriveMeasurement`
//! (card V10-R2-02).

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::catalog::{Action, Confidence, Tier};
use crate::format::{format_bytes, format_delta};
use crate::scanner::{ScanCandidate, ScanResult};

impl ScanCandidate {
    /// Tier label (`"Safe"`, `"Caution"`, `"Opt-in"`).
    #[must_use]
    pub fn tier_text(&self) -> &'static str {
        match self.rule.tier {
            Tier::Safe => "Safe",
            Tier::Caution => "Caution",
            Tier::OptIn => "Opt-in",
        }
    }

    /// True when the row is Opt-in.
    #[must_use]
    pub fn is_opt_in(&self) -> bool {
        self.rule.tier == Tier::OptIn
    }

    /// True when the row is Caution.
    #[must_use]
    pub fn is_caution(&self) -> bool {
        self.rule.tier == Tier::Caution
    }

    /// Formatted byte size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(i64::try_from(self.bytes).unwrap_or(i64::MAX))
    }

    /// Roots joined by CRLF, or `"Recycle Bin"` when the rule has no roots.
    #[must_use]
    pub fn path_text(&self) -> String {
        if self.roots.is_empty() {
            "Recycle Bin".to_owned()
        } else {
            self.roots.join("\r\n")
        }
    }

    /// Detail line: file and folder counts, modified dates, identity, running and elevation.
    #[must_use]
    pub fn detail_text(&self) -> String {
        let mut parts = vec![format!(
            "{} files",
            group_digits(u64::from(self.file_count))
        )];
        if self.folder_count > 0 {
            parts.push(format!(
                "{} subfolders",
                group_digits(u64::from(self.folder_count))
            ));
        }
        if let Some(oldest) = self.oldest_write {
            let oldest_date = display_date(oldest);
            let text = match self.newest_write {
                Some(newest) if display_date(newest) != oldest_date => {
                    format!("modified {oldest_date} to {}", display_date(newest))
                }
                _ => format!("modified {oldest_date}"),
            };
            parts.push(text);
        }
        parts.push(format!("{} identity", self.confidence_text()));
        if self.is_running {
            parts.push("application is running".to_owned());
        }
        if self.rule.requires_elevation {
            parts.push("needs administrator rights".to_owned());
        }
        parts.join(" · ")
    }

    /// Safety note.
    #[must_use]
    pub fn safety_text(&self) -> &str {
        &self.rule.safety_note
    }

    /// Rebuild impact.
    #[must_use]
    pub fn rebuild_text(&self) -> &str {
        &self.rule.rebuild_impact
    }
}

impl ScanResult {
    /// Bytes of selected rows.
    #[must_use]
    pub fn selected_bytes(&self) -> u64 {
        self.items
            .iter()
            .filter(|item| item.is_selected)
            .map(|item| item.bytes)
            .sum()
    }

    /// Rows with bytes on disk.
    #[must_use]
    pub fn selectable_count(&self) -> usize {
        self.items.iter().filter(|item| item.bytes > 0).count()
    }

    /// Total text: `"{all} found · {selected} selected"`.
    #[must_use]
    pub fn total_text(&self) -> String {
        let all: u64 = self.items.iter().map(|item| item.bytes).sum();
        format!(
            "{} found · {} selected",
            format_bytes(i64::try_from(all).unwrap_or(i64::MAX)),
            format_bytes(i64::try_from(self.selected_bytes()).unwrap_or(i64::MAX))
        )
    }
}

/// Result of one approved item; mirrors C# `CleanupItemOutcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum CleanupItemOutcome {
    /// Fully deleted.
    Deleted,
    /// Partially deleted.
    PartiallyDeleted,
    /// Fully quarantined.
    Quarantined,
    /// Partially quarantined.
    PartiallyQuarantined,
    /// Dry run only.
    DryRun,
    /// Refused by the safety guard.
    SkippedProtected,
    /// Locked or in use.
    SkippedLocked,
    /// Needed administrator rights.
    SkippedElevation,
    /// Application was running.
    SkippedRunning,
    /// Changed since the scan.
    ChangedSinceScan,
    /// Failed.
    Failed,
}

impl CleanupItemOutcome {
    /// Short outcome label used by reports.
    #[must_use]
    pub fn outcome_text(self) -> &'static str {
        match self {
            Self::Deleted => "DELETED",
            Self::PartiallyDeleted => "PARTIAL",
            Self::Quarantined => "QUARANTINED",
            Self::PartiallyQuarantined => "PARTIAL_QUARANTINE",
            Self::DryRun => "DRYRUN",
            Self::SkippedProtected => "SKIPPED_PROTECTED",
            Self::SkippedLocked => "SKIPPED_LOCKED",
            Self::SkippedElevation => "SKIPPED_ELEVATION",
            Self::SkippedRunning => "SKIPPED_RUNNING",
            Self::ChangedSinceScan => "CHANGED_SINCE_SCAN",
            Self::Failed => "FAILED",
        }
    }
}

/// Free space before and after a run on one drive; mirrors C# `CleanupDriveMeasurement`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveMeasurement {
    /// Drive name, e.g. `C:`.
    pub drive: String,
    /// Free bytes before.
    pub free_before: u64,
    /// Free bytes after.
    pub free_after: u64,
}

impl DriveMeasurement {
    /// Free-after minus free-before.
    #[must_use]
    pub fn delta(&self) -> i64 {
        let before = i128::from(self.free_before);
        let after = i128::from(self.free_after);
        i64::try_from(after - before).unwrap_or(0)
    }

    /// `"C: 1 MB → 2 MB free (+1 MB)"`.
    #[must_use]
    pub fn text(&self) -> String {
        let before = i64::try_from(self.free_before).unwrap_or(i64::MAX);
        let after = i64::try_from(self.free_after).unwrap_or(i64::MAX);
        format!(
            "{} {} → {} free ({})",
            self.drive,
            format_bytes(before),
            format_bytes(after),
            format_delta(self.delta())
        )
    }
}

/// True when the row's rule empties the Recycle Bin (helper for report code).
#[must_use]
pub fn is_recycle_action(candidate: &ScanCandidate) -> bool {
    candidate.rule.action == Action::EmptyRecycleBin
}

/// Confidence label used by reports.
#[must_use]
pub fn confidence_text(confidence: Confidence) -> &'static str {
    match confidence {
        Confidence::Verified => "Verified",
        Confidence::Probable => "Probable",
        Confidence::Unverified => "Unverified",
    }
}

/// Groups digits with commas like C# `N0` formatting (`1234` → `1,234`).
#[must_use]
pub fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Formats `time` as a local calendar date, matching C# `DateTime.ToLocalTime()`.
///
/// On Windows this uses `fpm-win`'s `FileTimeToLocalFileTime` wrapper; if the conversion
/// fails or on another platform it falls back to [`utc_date`].
#[must_use]
pub fn display_date(time: SystemTime) -> String {
    #[cfg(windows)]
    if let Ok(date) = fpm_win::local_date(time) {
        return date.iso_string();
    }
    utc_date(time)
}

/// Formats a `SystemTime` as `YYYY-MM-DD` in UTC.
#[must_use]
pub fn utc_date(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |value| {
        i64::try_from(value.as_secs()).unwrap_or(i64::MAX)
    });
    let days = seconds.div_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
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

#[cfg(test)]
mod tests {
    use super::{civil_from_days, group_digits};

    #[test]
    fn formats_digits_and_dates() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(1234), "1,234");
        assert_eq!(group_digits(1_234_567), "1,234,567");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_000), (2024, 10, 4));
    }
}
