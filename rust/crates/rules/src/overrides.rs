// SPDX-License-Identifier: GPL-3.0-or-later
//! Applies user overrides to shipped rules (port of C# `RuleOverrides`).

use serde_json::{Map, Value};

use crate::fact::FactValue;
use crate::model::{Rule, RuleDocument, RuleExpression};

/// Applies an overrides JSON document to `shipped` and returns the changed document plus warnings.
///
/// A malformed or unknown entry is ignored and named in the warnings, so the Rules page can show
/// why instead of the change vanishing without a trace.
#[must_use]
pub fn apply_overrides(
    shipped: &RuleDocument,
    overrides_json: Option<&str>,
) -> (RuleDocument, Vec<String>) {
    let mut warnings = Vec::new();
    let Some(text) = overrides_json.filter(|text| !text.trim().is_empty()) else {
        return (shipped.clone(), warnings);
    };

    let parsed: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            warnings.push(format!(
                "Overrides ignored: the file is not valid JSON ({error})."
            ));
            return (shipped.clone(), warnings);
        }
    };

    let Some(root) = parsed.as_object() else {
        warnings.push("Overrides ignored: the file needs a \"rules\" array.".to_owned());
        return (shipped.clone(), warnings);
    };
    let Some(rules) = root.get("rules").and_then(Value::as_array) else {
        warnings.push("Overrides ignored: the file needs a \"rules\" array.".to_owned());
        return (shipped.clone(), warnings);
    };

    let mut updated = shipped.rules.clone();
    for entry in rules {
        let Some(entry_object) = entry.as_object() else {
            warnings.push("Override ignored: an entry has no string \"id\".".to_owned());
            continue;
        };
        let Some(id) = entry_object.get("id").and_then(Value::as_str) else {
            warnings.push("Override ignored: an entry has no string \"id\".".to_owned());
            continue;
        };
        let Some(index) = updated.iter().position(|rule| rule.id == id) else {
            warnings.push(format!("Override ignored: no rule is named \"{id}\"."));
            continue;
        };
        let rule = updated[index].clone();
        updated[index] = apply_entry(rule, entry_object, &mut warnings);
    }

    (
        RuleDocument {
            schema_version: shipped.schema_version,
            rules: updated,
        },
        warnings,
    )
}

fn apply_entry(mut rule: Rule, entry: &Map<String, Value>, warnings: &mut Vec<String>) -> Rule {
    if let Some(enabled) = entry.get("enabled") {
        if let Some(value) = enabled.as_bool() {
            rule.enabled = value;
        } else {
            warnings.push(format!(
                "Override for \"{}\": \"enabled\" must be true or false.",
                rule.id
            ));
        }
    }

    if let Some(value) = entry.get("forSeconds") {
        match read_non_negative_i32(value) {
            Some(number) => rule.for_seconds = number,
            None => warnings.push(format!(
                "Override for \"{}\": \"forSeconds\" must be zero or more.",
                rule.id
            )),
        }
    }

    if let Some(value) = entry.get("cooldownSeconds") {
        match read_non_negative_i32(value) {
            Some(number) => rule.cooldown_seconds = number,
            None => warnings.push(format!(
                "Override for \"{}\": \"cooldownSeconds\" must be zero or more.",
                rule.id
            )),
        }
    }

    if let Some(thresholds) = entry.get("thresholds") {
        if let Some(object) = thresholds.as_object() {
            rule.when = apply_thresholds(&rule, object, warnings);
        } else {
            warnings.push(format!(
                "Override for \"{}\": \"thresholds\" must be an object.",
                rule.id
            ));
        }
    }

    rule
}

fn apply_thresholds(
    rule: &Rule,
    thresholds: &Map<String, Value>,
    warnings: &mut Vec<String>,
) -> RuleExpression {
    let mut target = rule.when.conditions().to_vec();
    for (fact, value) in thresholds {
        let Some(index) = target.iter().position(|condition| condition.fact == *fact) else {
            warnings.push(format!(
                "Override for \"{}\": the rule does not use the fact \"{fact}\".",
                rule.id
            ));
            continue;
        };
        let Some(parsed) = FactValue::from_json(value) else {
            warnings.push(format!(
                "Override for \"{}\": the value for \"{fact}\" has the wrong type.",
                rule.id
            ));
            continue;
        };
        if target[index].value.kind() != parsed.kind() {
            warnings.push(format!(
                "Override for \"{}\": the value for \"{fact}\" has the wrong type.",
                rule.id
            ));
            continue;
        }
        target[index].value = parsed;
    }
    if rule.when.is_all() {
        RuleExpression {
            all: target,
            any: Vec::new(),
        }
    } else {
        RuleExpression {
            all: Vec::new(),
            any: target,
        }
    }
}

fn read_non_negative_i32(value: &Value) -> Option<i32> {
    value
        .as_i64()
        .and_then(|number| i32::try_from(number).ok())
        .filter(|number| *number >= 0)
}
