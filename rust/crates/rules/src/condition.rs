// SPDX-License-Identifier: GPL-3.0-or-later
//! One `when` condition (port of C# `RuleFileLoader.ParseCondition`).

use serde_json::Value;

use crate::catalog;
use crate::error::Error;
use crate::fact::{FactKind, FactValue};
use crate::loader::{reject_unknown, required_string};
use crate::model::{RuleCondition, RuleOperator};

pub(crate) fn parse_condition(element: &Value, rule_id: &str) -> Result<RuleCondition, Error> {
    let Some(condition) = element.as_object() else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" has a condition that is not an object."
        )));
    };
    reject_unknown(
        condition,
        &format!("rule \"{rule_id}\" condition"),
        &["fact", "op", "value", "hysteresis"],
    )?;

    let fact = required_string(condition, "fact", rule_id)?;
    if !is_fact_name(&fact) {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\": fact \"{fact}\" must match ^[a-z][a-z0-9_.]*$."
        )));
    }
    if !catalog::contains(&fact) {
        let known = catalog::names().join(", ");
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" uses the fact \"{fact}\", which no FPM code produces. Known facts: {known}."
        )));
    }

    let op_text = required_string(condition, "op", rule_id)?;
    let some_operator = match op_text.as_str() {
        ">" => Some(RuleOperator::Greater),
        ">=" => Some(RuleOperator::GreaterOrEqual),
        "<" => Some(RuleOperator::Less),
        "<=" => Some(RuleOperator::LessOrEqual),
        "==" => Some(RuleOperator::Equal),
        "!=" => Some(RuleOperator::NotEqual),
        _ => None,
    };
    let Some(operator) = some_operator else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" uses an unknown operator \"{op_text}\"."
        )));
    };

    let Some(value_element) = condition.get("value") else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" condition on \"{fact}\" needs a \"value\"."
        )));
    };
    let Some(value) = FactValue::from_json(value_element) else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" condition on \"{fact}\" needs a number, string or boolean value."
        )));
    };
    if value.kind() != FactKind::Number
        && !matches!(operator, RuleOperator::Equal | RuleOperator::NotEqual)
    {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" compares \"{fact}\" with \"{op_text}\"; ordering only works on numbers."
        )));
    }

    let mut hysteresis = 0.0;
    if let Some(hysteresis_element) = condition.get("hysteresis") {
        match hysteresis_element.as_f64() {
            Some(value) if value >= 0.0 => hysteresis = value,
            _ => {
                return Err(Error::rule(format!(
                    "Rule \"{rule_id}\": \"hysteresis\" must be zero or more."
                )));
            }
        }
    }

    Ok(RuleCondition {
        fact,
        operator,
        value,
        hysteresis,
    })
}

fn is_fact_name(value: &str) -> bool {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'.')
        })
}
