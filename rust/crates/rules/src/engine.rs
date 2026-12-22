// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure rule evaluation engine (port of C# `RuleEngine`).

use std::collections::HashMap;

use crate::fact::FactValue;
use crate::matcher;
use crate::model::Rule;
use crate::outcome::{RuleEvaluationStatus, RuleEvidence, RuleOutcome};

#[derive(Debug, Clone, Default)]
struct RuleState {
    latched: Vec<bool>,
    held_since: Option<f64>,
    last_fired: Option<f64>,
}

impl RuleState {
    fn with_conditions(condition_count: usize) -> Self {
        Self {
            latched: vec![false; condition_count],
            held_since: None,
            last_fired: None,
        }
    }
}

/// Evaluates rule files against fact snapshots.
///
/// It holds only the bookkeeping rules need (hysteresis latches, hold time and last fire time)
/// and performs no input or output. A rule can never widen a `SafetyGuard` limit: outcomes carry
/// facts and advice only.
#[derive(Debug, Clone, Default)]
pub struct RuleEngine {
    rules: Vec<Rule>,
    states: HashMap<String, RuleState>,
}

impl RuleEngine {
    /// Creates an engine for `rules`, in file order.
    #[must_use]
    pub fn new(rules: Vec<Rule>) -> Self {
        Self {
            rules,
            states: HashMap::new(),
        }
    }

    /// Rules in the order given to the engine.
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// Evaluates every rule and returns one outcome each, fired or not, in file order.
    pub fn evaluate(&mut self, facts: &HashMap<String, FactValue>, now: f64) -> Vec<RuleOutcome> {
        let mut outcomes = Vec::with_capacity(self.rules.len());
        for rule in &self.rules {
            outcomes.push(Self::evaluate_rule(rule, &mut self.states, facts, now));
        }
        outcomes
    }

    /// Forgets every latch, hold and cooldown (the Rules page's reset).
    pub fn reset(&mut self) {
        self.states.clear();
    }

    fn evaluate_rule(
        rule: &Rule,
        states: &mut HashMap<String, RuleState>,
        facts: &HashMap<String, FactValue>,
        now: f64,
    ) -> RuleOutcome {
        let condition_count = rule.when.conditions().len();
        let state = states
            .entry(rule.id.clone())
            .or_insert_with(|| RuleState::with_conditions(condition_count));
        if state.latched.len() != condition_count {
            *state = RuleState::with_conditions(condition_count);
        }

        let conditions = rule.when.conditions();
        let mut satisfied = Vec::with_capacity(condition_count);
        let mut actuals: Vec<Option<FactValue>> = Vec::with_capacity(condition_count);
        let mut missing = false;
        for (index, condition) in conditions.iter().enumerate() {
            let latched = state.latched.get(index).copied().unwrap_or(false);
            let (matched, actual) = matcher::is_satisfied(condition, facts, latched);
            satisfied.push(matched);
            missing |= actual.is_none();
            actuals.push(actual);
        }

        let evidence: Vec<RuleEvidence> = conditions
            .iter()
            .zip(&actuals)
            .map(|(condition, actual)| RuleEvidence {
                fact: condition.fact.clone(),
                operator: condition.operator.symbol().to_owned(),
                threshold: condition.value.clone(),
                actual: actual.clone(),
                hysteresis: condition.hysteresis,
            })
            .collect();

        if !rule.enabled {
            return RuleOutcome {
                rule: rule.clone(),
                status: RuleEvaluationStatus::Disabled,
                reason: "Disabled by the rule file or an override.".to_owned(),
                evidence,
            };
        }

        let matched = if rule.when.is_all() {
            satisfied.iter().all(|value| *value)
        } else {
            satisfied.iter().any(|value| *value)
        };

        if missing && (rule.when.is_all() || !matched) {
            return RuleOutcome {
                rule: rule.clone(),
                status: RuleEvaluationStatus::Unavailable,
                reason: "A fact this rule needs was not measured, so it cannot answer.".to_owned(),
                evidence,
            };
        }

        // Hysteresis state follows the facts that were actually measured.
        for (index, actual) in actuals.iter().enumerate() {
            if actual.is_some()
                && let Some(latched) = state.latched.get_mut(index)
            {
                *latched = satisfied[index];
            }
        }

        if !matched {
            state.held_since = None;
            return RuleOutcome {
                rule: rule.clone(),
                status: RuleEvaluationStatus::NotMatched,
                reason: "Condition is not met.".to_owned(),
                evidence,
            };
        }

        if rule.for_seconds > 0 {
            let held_since = *state.held_since.get_or_insert(now);
            if now - held_since < f64::from(rule.for_seconds) {
                return RuleOutcome {
                    rule: rule.clone(),
                    status: RuleEvaluationStatus::Holding,
                    reason: format!("Condition has held for less than {} s.", rule.for_seconds),
                    evidence,
                };
            }
        }

        if let Some(last) = state.last_fired
            && rule.cooldown_seconds > 0
            && now - last < f64::from(rule.cooldown_seconds)
        {
            return RuleOutcome {
                rule: rule.clone(),
                status: RuleEvaluationStatus::Cooldown,
                reason: format!(
                    "Fired {} ago; cooldown is {} s.",
                    describe_span(now - last),
                    rule.cooldown_seconds
                ),
                evidence,
            };
        }

        state.last_fired = Some(now);
        RuleOutcome {
            rule: rule.clone(),
            status: RuleEvaluationStatus::Fired,
            reason: rule.explain.clone(),
            evidence,
        }
    }
}

fn describe_span(seconds: f64) -> String {
    if seconds / 60.0 >= 1.0 {
        format!("{:.0} min", seconds / 60.0)
    } else {
        format!("{seconds:.0} s")
    }
}
