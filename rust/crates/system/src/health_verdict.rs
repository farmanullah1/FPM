// SPDX-License-Identifier: GPL-3.0-or-later
//! Health verdict ported from C# `HealthVerdict` in `HealthCheckResult.cs` (card V10-R3-05).
//! An incomplete run always wins; a scored run follows the score bands; without a score the
//! measured cards carry the verdict.

use crate::health_models::HealthCheckReport;
use crate::health_score::HealthScoreReport;

/// How strongly the finished check asks for attention (`HealthVerdictLevel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthVerdictLevel {
    /// Good shape.
    Good,
    /// A few things need attention.
    Attention,
    /// Several things need attention.
    NeedsAttention,
    /// The run did not finish.
    Incomplete,
}

impl HealthVerdictLevel {
    /// C# enum name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Good => "Good",
            Self::Attention => "Attention",
            Self::NeedsAttention => "NeedsAttention",
            Self::Incomplete => "Incomplete",
        }
    }
}

/// The FPM-worded verdict above the result cards (`HealthVerdict`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthVerdict {
    /// Verdict level.
    pub level: HealthVerdictLevel,
    /// Headline.
    pub title: &'static str,
    /// Supporting sentence.
    pub subtitle: String,
    /// Badge word, never colour alone.
    pub badge_word: &'static str,
}

impl HealthVerdict {
    /// True for `Attention` and `NeedsAttention`.
    #[must_use]
    pub const fn shows_attention_badge(&self) -> bool {
        matches!(
            self.level,
            HealthVerdictLevel::Attention | HealthVerdictLevel::NeedsAttention
        )
    }

    /// Chooses the verdict from the report, optional score and problem-card count.
    #[must_use]
    pub fn for_report(
        report: &HealthCheckReport,
        score: Option<&HealthScoreReport>,
        problem_cards: usize,
    ) -> Self {
        if report.is_incomplete() {
            return Self {
                level: HealthVerdictLevel::Incomplete,
                title: "Check incomplete",
                subtitle: report.summary_text(),
                badge_word: "Incomplete",
            };
        }

        if let Some(scored) = score.filter(|report| report.is_scored) {
            return match scored.score {
                85.. => Self {
                    level: HealthVerdictLevel::Good,
                    title: "Your PC is in good shape",
                    subtitle: "The score found no major issue; the cards show what can be tidied."
                        .to_owned(),
                    badge_word: "Good shape",
                },
                70..=84 => Self {
                    level: HealthVerdictLevel::Attention,
                    title: "A few things need attention",
                    subtitle: "The checks found a few items worth reviewing.".to_owned(),
                    badge_word: "Fair",
                },
                50..=69 => Self {
                    level: HealthVerdictLevel::NeedsAttention,
                    title: "Needs attention",
                    subtitle: "Several checks found something worth fixing.".to_owned(),
                    badge_word: "Needs attention",
                },
                _ => Self {
                    level: HealthVerdictLevel::NeedsAttention,
                    title: "Needs attention",
                    subtitle: "The score shows several deductions worth reviewing.".to_owned(),
                    badge_word: "Poor",
                },
            };
        }

        if problem_cards > 0 {
            Self {
                level: HealthVerdictLevel::Attention,
                title: "A few things need attention",
                subtitle: "The checks found items worth reviewing.".to_owned(),
                badge_word: "Fair",
            }
        } else {
            Self {
                level: HealthVerdictLevel::Good,
                title: "Your PC is in good shape",
                subtitle: "Every check answered; no score reading was available.".to_owned(),
                badge_word: "Good shape",
            }
        }
    }
}
