// SPDX-License-Identifier: GPL-3.0-or-later
//! Condition comparison with hysteresis (port of C# `RuleConditionMatcher`).

use std::collections::HashMap;
use std::hash::BuildHasher;

use crate::fact::{FactKind, FactValue};
use crate::model::{RuleCondition, RuleOperator};

/// Compares one condition against a fact snapshot and returns the result plus the measured value.
///
/// `latched` is true when this condition held on the previous evaluation. Then the rule releases
/// only once the fact has moved back past the threshold by the stated hysteresis margin.
#[must_use]
pub fn is_satisfied<S: BuildHasher>(
    condition: &RuleCondition,
    facts: &HashMap<String, FactValue, S>,
    latched: bool,
) -> (bool, Option<FactValue>) {
    let actual = facts.get(&condition.fact).cloned();
    let Some(measured) = actual.as_ref() else {
        return (false, None);
    };
    let threshold = condition.value.number();
    let margin = if latched { condition.hysteresis } else { 0.0 };
    let satisfied = match condition.operator {
        RuleOperator::Greater => {
            measured.kind() == FactKind::Number && measured.number() > threshold - margin
        }
        RuleOperator::GreaterOrEqual => {
            measured.kind() == FactKind::Number && measured.number() >= threshold - margin
        }
        RuleOperator::Less => {
            measured.kind() == FactKind::Number && measured.number() < threshold + margin
        }
        RuleOperator::LessOrEqual => {
            measured.kind() == FactKind::Number && measured.number() <= threshold + margin
        }
        RuleOperator::Equal => measured == &condition.value,
        RuleOperator::NotEqual => measured != &condition.value,
    };
    (satisfied, actual)
}
