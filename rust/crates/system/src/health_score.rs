// SPDX-License-Identifier: GPL-3.0-or-later
//! Deterministic health score model and calculator (card V10-R3-05), ported from C#
//! `HealthScoreModels`. The six factor functions live in `health_factors.rs`.

use crate::health_factors;

/// Everything the score may look at (`HealthScoreInputs`).
#[derive(Debug, Clone)]
pub struct HealthScoreInputs {
    /// Current UTC Unix seconds (`NowUtc`).
    pub now_utc: i64,
    /// Free bytes on the tightest fixed drive.
    pub drive_free_bytes: Option<i64>,
    /// Total bytes of that drive.
    pub drive_total_bytes: Option<i64>,
    /// Drive display name, `"the system drive"` by default.
    pub drive_name: String,
    /// Reason drive space is unavailable.
    pub drive_unavailable_reason: Option<String>,
    /// RAM load percentage.
    pub memory_used_percent: Option<f64>,
    /// Reason memory is unavailable.
    pub memory_unavailable_reason: Option<String>,
    /// Quarantine total bytes.
    pub quarantine_bytes: Option<i64>,
    /// Quarantine entry count.
    pub quarantine_file_count: i32,
    /// Reason quarantine is unavailable.
    pub quarantine_unavailable_reason: Option<String>,
    /// Last completed cleanup run (UTC Unix seconds).
    pub last_cleanup_utc: Option<i64>,
    /// Number of recorded cleanup runs.
    pub cleanup_run_count: i32,
    /// Reason cleanup history is unavailable.
    pub cleanup_unavailable_reason: Option<String>,
    /// Duration of the last boot in seconds.
    pub last_boot_seconds: Option<f64>,
    /// Reason boot time is unavailable.
    pub boot_unavailable_reason: Option<String>,
    /// Highest measured temperature in Celsius.
    pub temperature_celsius: Option<f64>,
    /// Reason temperature is unavailable.
    pub temperature_unavailable_reason: Option<String>,
}

impl Default for HealthScoreInputs {
    fn default() -> Self {
        Self {
            now_utc: 0,
            drive_free_bytes: None,
            drive_total_bytes: None,
            drive_name: "the system drive".to_owned(),
            drive_unavailable_reason: None,
            memory_used_percent: None,
            memory_unavailable_reason: None,
            quarantine_bytes: None,
            quarantine_file_count: 0,
            quarantine_unavailable_reason: None,
            last_cleanup_utc: None,
            cleanup_run_count: 0,
            cleanup_unavailable_reason: None,
            last_boot_seconds: None,
            boot_unavailable_reason: None,
            temperature_celsius: None,
            temperature_unavailable_reason: None,
        }
    }
}

/// One line of the score (`HealthFactor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthFactor {
    /// Stable key (`disk`, `memory`, …).
    pub key: &'static str,
    /// Display label.
    pub label: &'static str,
    /// Maximum points this factor can deduct.
    pub maximum_deduction: i32,
    /// True when a reading answered.
    pub is_available: bool,
    /// Points deducted.
    pub deduction: i32,
    /// Explanation sentence or `Unavailable: reason`.
    pub explanation: String,
    /// Reason when unavailable.
    pub unavailable_reason: Option<String>,
}

impl HealthFactor {
    /// Deduction text: `Unavailable`, `No deduction` or `-N point(s)`.
    #[must_use]
    pub fn deduction_text(&self) -> String {
        if !self.is_available {
            "Unavailable".to_owned()
        } else if self.deduction == 0 {
            "No deduction".to_owned()
        } else {
            format!("-{} point(s)", self.deduction)
        }
    }
}

/// The whole score (`HealthScoreReport`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthScoreReport {
    /// True when at least one factor answered.
    pub is_scored: bool,
    /// Score clamped to 0–100 (100 when unscored, as in C#).
    pub score: i32,
    /// Band word, or `"Not enough readings to score"`.
    pub band_word: String,
    /// Six factors in C# order.
    pub factors: Vec<HealthFactor>,
    /// Message describing how many checks answered and the total deduction.
    pub message: String,
}

impl HealthScoreReport {
    /// Sum of points deducted.
    #[must_use]
    pub fn deduction_total(&self) -> i32 {
        self.factors.iter().map(|factor| factor.deduction).sum()
    }

    /// True when at least one point was deducted.
    #[must_use]
    pub fn has_deductions(&self) -> bool {
        self.deduction_total() > 0
    }

    /// Number of available factors.
    #[must_use]
    pub fn available_count(&self) -> usize {
        self.factors
            .iter()
            .filter(|factor| factor.is_available)
            .count()
    }

    /// Score text: the number, or `"--"`.
    #[must_use]
    pub fn score_text(&self) -> String {
        if self.is_scored {
            self.score.to_string()
        } else {
            "--".to_owned()
        }
    }

    /// Brief summary: `"{score}/100 · {band}"` or just the band when unscored.
    #[must_use]
    pub fn summary_text(&self) -> String {
        if self.is_scored {
            format!("{}/100 · {}", self.score, self.band_word)
        } else {
            self.band_word.clone()
        }
    }
}

/// Calculator constants and entry point (`HealthScoreCalculator`).
pub struct HealthScoreCalculator;

impl HealthScoreCalculator {
    /// Maximum drive-space deduction.
    pub const DISK_DEDUCTION: i32 = 25;
    /// Maximum memory deduction.
    pub const MEMORY_DEDUCTION: i32 = 20;
    /// Maximum quarantine deduction.
    pub const QUARANTINE_DEDUCTION: i32 = 10;
    /// Maximum cleanup recency deduction.
    pub const CLEANUP_DEDUCTION: i32 = 10;
    /// Maximum boot time deduction.
    pub const BOOT_DEDUCTION: i32 = 10;
    /// Maximum temperature deduction.
    pub const TEMPERATURE_DEDUCTION: i32 = 5;

    /// Calculates the deterministic score (`HealthScoreCalculator.Calculate`).
    #[must_use]
    pub fn calculate(inputs: &HealthScoreInputs) -> HealthScoreReport {
        let factors = health_factors::factors(inputs);
        let scored = factors.iter().any(|factor| factor.is_available);
        let deduction: i32 = factors.iter().map(|factor| factor.deduction).sum();
        let score = (100 - deduction).clamp(0, 100);
        let band = if scored {
            Self::band_word(score).to_owned()
        } else {
            "Not enough readings to score".to_owned()
        };
        let message = if scored {
            let answered = factors.iter().filter(|factor| factor.is_available).count();
            let tail = if deduction == 0 {
                "no deductions.".to_owned()
            } else {
                format!("{deduction} point(s) deducted.")
            };
            format!("{answered} of {} checks answered; {tail}", factors.len())
        } else {
            "None of the checks could read this PC, so FPM shows no score instead of a guess."
                .to_owned()
        };
        HealthScoreReport {
            is_scored: scored,
            score,
            band_word: band,
            factors,
            message,
        }
    }

    /// Band word for a score (`BandWord`).
    #[must_use]
    pub fn band_word(score: i32) -> &'static str {
        if score >= 85 {
            "Good"
        } else if score >= 70 {
            "Fair"
        } else if score >= 50 {
            "Needs attention"
        } else {
            "Poor"
        }
    }
}
