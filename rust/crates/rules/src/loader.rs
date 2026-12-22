// SPDX-License-Identifier: GPL-3.0-or-later
//! Strict rule-file parser (port of C# `RuleFileLoader`).

use serde_json::{Map, Value};

use crate::condition::parse_condition;
use crate::error::Error;
use crate::model::{
    Rule, RuleAudioAction, RuleDocument, RuleExpression, RuleScope, RuleSeverity,
    RuleSuggestedAction,
};

/// Schema version this build accepts.
pub const SUPPORTED_SCHEMA_VERSION: i32 = 1;

/// Parses a shipped rule file.
///
/// Unknown properties, unknown enum values, unknown fact names and id typos are rejected instead
/// of being dropped quietly, so a broken rule cannot look like a rule that simply did not match.
///
/// # Errors
///
/// Returns [`Error`] when the JSON is invalid or does not meet the schema.
pub fn parse_rule_file(json: &str) -> Result<RuleDocument, Error> {
    let root: Value = serde_json::from_str(json).map_err(|source| {
        Error::invalid_json(format!("The rule file is not valid JSON: {source}"), source)
    })?;
    let Some(root_object) = root.as_object() else {
        return Err(Error::rule("The rule file must be a JSON object."));
    };

    reject_unknown(root_object, "rule file", &["schemaVersion", "rules"])?;

    let version_ok = root_object
        .get("schemaVersion")
        .and_then(Value::as_i64)
        .is_some_and(|version| version == i64::from(SUPPORTED_SCHEMA_VERSION));
    if !version_ok {
        return Err(Error::rule(format!(
            "schemaVersion must be {SUPPORTED_SCHEMA_VERSION}."
        )));
    }

    let Some(rules_value) = root_object.get("rules") else {
        return Err(Error::rule("The rule file needs a \"rules\" array."));
    };
    let Some(rules_array) = rules_value.as_array() else {
        return Err(Error::rule("The rule file needs a \"rules\" array."));
    };

    let mut parsed = Vec::with_capacity(rules_array.len());
    let mut ids = Vec::with_capacity(rules_array.len());
    for element in rules_array {
        let rule = parse_rule(element)?;
        if ids.contains(&rule.id) {
            return Err(Error::rule(format!("Duplicate rule id \"{}\".", rule.id)));
        }
        ids.push(rule.id.clone());
        parsed.push(rule);
    }

    Ok(RuleDocument {
        schema_version: SUPPORTED_SCHEMA_VERSION,
        rules: parsed,
    })
}

#[allow(clippy::too_many_lines)]
fn parse_rule(element: &Value) -> Result<Rule, Error> {
    let Some(object) = element.as_object() else {
        return Err(Error::rule("Every entry of \"rules\" must be an object."));
    };
    let id = required_string(object, "id", "a rule")?;
    if !is_rule_id(&id) {
        return Err(Error::rule(format!(
            "Rule id \"{id}\" must match ^[a-z][a-z0-9_.-]*$."
        )));
    }
    reject_unknown(
        object,
        &format!("rule \"{id}\""),
        &[
            "id",
            "scope",
            "severity",
            "enabled",
            "forSeconds",
            "cooldownSeconds",
            "when",
            "explain",
            "suggestedAction",
            "actsAutomatically",
            "audioAction",
        ],
    )?;

    let scope_text = required_string(object, "scope", &id)?;
    let some_scope = match scope_text.as_str() {
        "home" => Some(RuleScope::Home),
        "health" => Some(RuleScope::Health),
        "process" => Some(RuleScope::Process),
        "storage" => Some(RuleScope::Storage),
        "startup" => Some(RuleScope::Startup),
        "memory" => Some(RuleScope::Memory),
        "cleaner" => Some(RuleScope::Cleaner),
        "audio" => Some(RuleScope::Audio),
        "debloat" => Some(RuleScope::Debloat),
        "toolbar" => Some(RuleScope::Toolbar),
        "downloads" => Some(RuleScope::Downloads),
        "documents" => Some(RuleScope::Documents),
        _ => None,
    };
    let Some(scope) = some_scope else {
        return Err(Error::rule(format!(
            "Rule \"{id}\" has an unknown scope \"{scope_text}\"."
        )));
    };

    let severity_text = required_string(object, "severity", &id)?;
    let some_severity = match severity_text.as_str() {
        "info" => Some(RuleSeverity::Info),
        "warning" => Some(RuleSeverity::Warning),
        "critical" => Some(RuleSeverity::Critical),
        _ => None,
    };
    let Some(severity) = some_severity else {
        return Err(Error::rule(format!(
            "Rule \"{id}\" has an unknown severity \"{severity_text}\"."
        )));
    };

    let Some(enabled) = object.get("enabled").and_then(Value::as_bool) else {
        return Err(Error::rule(format!(
            "Rule \"{id}\" needs a boolean \"enabled\"."
        )));
    };

    let explain = required_string(object, "explain", &id)?;
    if explain.encode_utf16().count() < 10 {
        return Err(Error::rule(format!(
            "Rule \"{id}\" needs an \"explain\" of at least 10 characters."
        )));
    }

    let for_seconds = optional_non_negative_int(object, "forSeconds", &id)?;
    let cooldown_seconds = optional_non_negative_int(object, "cooldownSeconds", &id)?;

    let mut suggested_action = RuleSuggestedAction::None;
    if let Some(action_element) = object.get("suggestedAction") {
        let text = action_element.as_str().unwrap_or("");
        let parsed = match text {
            "none" => Some(RuleSuggestedAction::None),
            "open-page" => Some(RuleSuggestedAction::OpenPage),
            "review-plan" => Some(RuleSuggestedAction::ReviewPlan),
            "end-process" => Some(RuleSuggestedAction::EndProcess),
            "disable-startup" => Some(RuleSuggestedAction::DisableStartup),
            "boost" => Some(RuleSuggestedAction::Boost),
            _ => None,
        };
        let Some(action) = parsed else {
            return Err(Error::rule(format!(
                "Rule \"{id}\" has an unknown suggestedAction \"{text}\"."
            )));
        };
        suggested_action = action;
    }

    let acts_automatically = object
        .get("actsAutomatically")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut audio_action = RuleAudioAction::None;
    if let Some(audio_element) = object.get("audioAction") {
        let text = audio_element.as_str().unwrap_or("");
        let parsed = match text {
            "mute-speaker" => Some(RuleAudioAction::MuteSpeaker),
            "unmute-speaker" => Some(RuleAudioAction::UnmuteSpeaker),
            "notify" => Some(RuleAudioAction::Notify),
            "cap-speaker" => Some(RuleAudioAction::CapSpeaker),
            _ => None,
        };
        let Some(action) = parsed else {
            return Err(Error::rule(format!(
                "Rule \"{id}\" has an unknown audioAction \"{text}\"."
            )));
        };
        audio_action = action;
    }

    let when = parse_when(object, &id)?;

    Ok(Rule {
        id,
        scope,
        severity,
        enabled,
        for_seconds,
        cooldown_seconds,
        when,
        explain,
        suggested_action,
        acts_automatically,
        audio_action,
    })
}

fn parse_when(rule: &Map<String, Value>, rule_id: &str) -> Result<RuleExpression, Error> {
    let Some(when_value) = rule.get("when") else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" needs a \"when\" object."
        )));
    };
    let Some(when) = when_value.as_object() else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" needs a \"when\" object."
        )));
    };
    reject_unknown(when, &format!("rule \"{rule_id}\" when"), &["all", "any"])?;

    let all = when.get("all");
    let any = when.get("any");
    if all.is_some() == any.is_some() {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" must use exactly one of \"all\" or \"any\"."
        )));
    }
    let (list_value, keyword) = match (all, any) {
        (Some(list), None) => (list, "all"),
        (None, Some(list)) => (list, "any"),
        _ => unreachable!("checked exactly one of all or any"),
    };
    let Some(list) = list_value.as_array().filter(|list| !list.is_empty()) else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\" needs at least one condition in \"{keyword}\"."
        )));
    };

    let mut conditions = Vec::with_capacity(list.len());
    for element in list {
        conditions.push(parse_condition(element, rule_id)?);
    }
    Ok(if keyword == "all" {
        RuleExpression {
            all: conditions,
            any: Vec::new(),
        }
    } else {
        RuleExpression {
            all: Vec::new(),
            any: conditions,
        }
    })
}

pub(crate) fn required_string(
    object: &Map<String, Value>,
    name: &str,
    owner: &str,
) -> Result<String, Error> {
    let Some(Value::String(value)) = object.get(name) else {
        return Err(Error::rule(format!("{owner} needs a string \"{name}\".")));
    };
    Ok(value.clone())
}

fn optional_non_negative_int(
    object: &Map<String, Value>,
    name: &str,
    rule_id: &str,
) -> Result<i32, Error> {
    let Some(value) = object.get(name) else {
        return Ok(0);
    };
    let parsed = value
        .as_i64()
        .and_then(|number| i32::try_from(number).ok())
        .filter(|number| *number >= 0);
    let Some(number) = parsed else {
        return Err(Error::rule(format!(
            "Rule \"{rule_id}\": \"{name}\" must be a whole number of seconds, zero or more."
        )));
    };
    Ok(number)
}

pub(crate) fn reject_unknown(
    object: &Map<String, Value>,
    owner: &str,
    known: &[&str],
) -> Result<(), Error> {
    for key in object.keys() {
        if !known.contains(&key.as_str()) {
            return Err(Error::rule(format!(
                "{owner} has an unknown property \"{key}\"."
            )));
        }
    }
    Ok(())
}

fn is_rule_id(value: &str) -> bool {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'.' | b'-')
        })
}
