// SPDX-License-Identifier: GPL-3.0-or-later
//! Cleanup review groups and the sticky-bar selection summary, ported from C#
//! `CleanupGroups.cs` (card V10-R2-02).

use crate::catalog::Tier;
use crate::format::format_bytes;
use crate::scanner::ScanCandidate;

const SECTIONS: [(&str, &str, &str); 6] = [
    ("AI & IDE cleanup", "AI & IDE", "AiIde"),
    ("Developer cache", "Developer", "DevCache"),
    ("Browser & app cache", "Browser & apps", "BrowserCache"),
    ("Windows cleanup", "Windows", "Temp"),
    ("Logs & crash reports", "Logs & crash", "Logs"),
    ("Downloads", "Downloads", "Downloads"),
];

/// What the sticky bar reports: the ticked rows and the bytes they would recover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanupSelection {
    /// Number of selected rows with bytes on disk.
    pub count: usize,
    /// Sum of their bytes.
    pub bytes: u64,
}

impl CleanupSelection {
    /// True when nothing is selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Formatted size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(i64::try_from(self.bytes).unwrap_or(i64::MAX))
    }

    /// Sticky-bar text: `"{n} selected · {size} potential recovery"`.
    #[must_use]
    pub fn summary_text(&self) -> String {
        if self.count == 0 {
            "Nothing selected".to_owned()
        } else {
            format!(
                "{} selected · {} potential recovery",
                self.count,
                self.size_text()
            )
        }
    }
}

/// One collapsible category; mirrors C# `CleanupGroup`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupGroup {
    /// Group key (category name).
    pub key: String,
    /// Display title.
    pub title: String,
    /// Icon key.
    pub icon_key: String,
    /// Rows in display order.
    pub rows: Vec<ScanCandidate>,
}

impl CleanupGroup {
    /// Sum of the row bytes.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.rows.iter().map(|row| row.bytes).sum()
    }

    /// Formatted size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(i64::try_from(self.bytes()).unwrap_or(i64::MAX))
    }

    /// `"1 row"` or `"{n} rows"`.
    #[must_use]
    pub fn count_text(&self) -> String {
        if self.rows.len() == 1 {
            "1 row".to_owned()
        } else {
            format!("{} rows", self.rows.len())
        }
    }

    /// The highest tier in the group, so a mixed group never reads safer than it is.
    #[must_use]
    pub fn tier(&self) -> Tier {
        if self.rows.iter().any(|row| row.rule.tier == Tier::OptIn) {
            Tier::OptIn
        } else if self.rows.iter().any(|row| row.rule.tier == Tier::Caution) {
            Tier::Caution
        } else {
            Tier::Safe
        }
    }

    /// Tier label (`"Safe"`, `"Caution"`, `"Opt-in"`).
    #[must_use]
    pub fn tier_text(&self) -> &'static str {
        tier_text(self.tier())
    }
}

/// Tier label used by the C# model.
#[must_use]
pub fn tier_text(tier: Tier) -> &'static str {
    match tier {
        Tier::Safe => "Safe",
        Tier::Caution => "Caution",
        Tier::OptIn => "Opt-in",
    }
}

/// Groups a scan into the window's categories in the C# section order.
#[must_use]
pub fn build_groups(rows: &[ScanCandidate]) -> Vec<CleanupGroup> {
    struct Bucket {
        key: String,
        rows: Vec<ScanCandidate>,
    }
    let mut buckets: Vec<Bucket> = Vec::new();
    for row in rows {
        let lower = row.rule.category.to_lowercase();
        if let Some(bucket) = buckets
            .iter_mut()
            .find(|bucket| bucket.key.to_lowercase() == lower)
        {
            bucket.rows.push(row.clone());
        } else {
            buckets.push(Bucket {
                key: row.rule.category.clone(),
                rows: vec![row.clone()],
            });
        }
    }

    let mut ordered: Vec<(usize, CleanupGroup)> = buckets
        .into_iter()
        .map(|bucket| {
            let index = SECTIONS
                .iter()
                .position(|(category, _, _)| category.eq_ignore_ascii_case(&bucket.key));
            let (key, title, icon) = match index {
                Some(found) => (
                    SECTIONS[found].0.to_owned(),
                    SECTIONS[found].1.to_owned(),
                    SECTIONS[found].2.to_owned(),
                ),
                None => (bucket.key.clone(), bucket.key.clone(), "Cache".to_owned()),
            };
            let mut rows = bucket.rows;
            rows.sort_by(|left, right| {
                left.rule
                    .tier
                    .cmp(&right.rule.tier)
                    .then_with(|| right.bytes.cmp(&left.bytes))
                    .then_with(|| left.number.cmp(&right.number))
            });
            (
                index.unwrap_or(usize::MAX),
                CleanupGroup {
                    key,
                    title,
                    icon_key: icon,
                    rows,
                },
            )
        })
        .collect();
    ordered.sort_by(|(left_index, left), (right_index, right)| {
        left_index
            .cmp(right_index)
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
    });
    ordered.into_iter().map(|(_, group)| group).collect()
}

/// Sums the ticked rows that have bytes on disk.
#[must_use]
pub fn summarize(
    rows: &[ScanCandidate],
    filter: impl Fn(&ScanCandidate) -> bool,
) -> CleanupSelection {
    let selected: Vec<&ScanCandidate> = rows
        .iter()
        .filter(|row| row.is_selected && row.bytes > 0 && filter(row))
        .collect();
    CleanupSelection {
        count: selected.len(),
        bytes: selected.iter().map(|row| row.bytes).sum(),
    }
}

/// Sums every ticked row that has bytes on disk.
#[must_use]
pub fn summarize_all(rows: &[ScanCandidate]) -> CleanupSelection {
    summarize(rows, |_| true)
}
