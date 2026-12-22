// SPDX-License-Identifier: GPL-3.0-or-later
//! Evaluation outcome types (port of C# `RuleEvidence` and `RuleOutcome`).

use crate::fact::FactValue;
use crate::model::Rule;

/// One fact as it was seen by the evaluation, for the "Why did this fire?" view.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleEvidence {
    /// Fact name.
    pub fact: String,
    /// Operator symbol.
    pub operator: String,
    /// Threshold value.
    pub threshold: FactValue,
    /// Measured value, if available.
    pub actual: Option<FactValue>,
    /// Configured hysteresis.
    pub hysteresis: f64,
}

impl RuleEvidence {
    /// E.g. `ram.used.pct >= 85 (measured 87.5)`.
    #[must_use]
    pub fn describe(&self) -> String {
        match &self.actual {
            Some(actual) => format!(
                "{} {} {} (measured {actual})",
                self.fact, self.operator, self.threshold
            ),
            None => format!(
                "{} {} {} (Unavailable)",
                self.fact, self.operator, self.threshold
            ),
        }
    }
}

/// What one evaluation of one rule decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEvaluationStatus {
    /// The rule fired and is now in cooldown.
    Fired,
    /// Disabled by the file or an override.
    Disabled,
    /// The condition does not hold.
    NotMatched,
    /// The condition holds but has not held long enough yet.
    Holding,
    /// The condition holds but the rule fired recently.
    Cooldown,
    /// A fact the rule needs was not supplied.
    Unavailable,
}

impl RuleEvaluationStatus {
    /// C# enum spelling used by the golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fired => "Fired",
            Self::Disabled => "Disabled",
            Self::NotMatched => "NotMatched",
            Self::Holding => "Holding",
            Self::Cooldown => "Cooldown",
            Self::Unavailable => "Unavailable",
        }
    }
}

/// What one evaluation of one rule decided, with the facts behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleOutcome {
    /// The evaluated rule.
    pub rule: Rule,
    /// Decision status.
    pub status: RuleEvaluationStatus,
    /// Reason shown to the user.
    pub reason: String,
    /// Facts behind the decision.
    pub evidence: Vec<RuleEvidence>,
}

impl RuleOutcome {
    /// True when the rule fired.
    #[must_use]
    pub const fn fired(&self) -> bool {
        matches!(self.status, RuleEvaluationStatus::Fired)
    }

    /// Label for the Rules page.
    #[must_use]
    pub fn rule_label(&self) -> String {
        format!("Rule: {}", self.rule.id)
    }
}
