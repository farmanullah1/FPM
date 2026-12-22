// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads and writes the user override file (port of C# `RuleOverridesFile`).
//!
//! The override file lives at `%LOCALAPPDATA%\FPM\rules\overrides.json` and has the same shape
//! that [`crate::overrides::apply_overrides`] consumes.

use std::collections::HashMap;
use std::path::PathBuf;

use serde_json::{Map, Value};

use crate::fact::FactValue;

/// Name of the overrides file.
pub const OVERRIDES_FILE_NAME: &str = "overrides.json";

/// One user change to a shipped rule. Every field is optional: `None` means "keep what the file
/// ships".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOverrideEntry {
    /// Stable rule id.
    pub id: String,
    /// Enabled override, if any.
    pub enabled: Option<bool>,
    /// `forSeconds` override, if any.
    pub for_seconds: Option<i32>,
    /// `cooldownSeconds` override, if any.
    pub cooldown_seconds: Option<i32>,
    /// Fact threshold overrides, if any.
    pub thresholds: Option<HashMap<String, FactValue>>,
}

/// Reads the override file. A file that is not the expected shape is reported in `warnings` and
/// treated as empty.
pub fn load_overrides_file(json: &str, warnings: &mut Vec<String>) -> Vec<RuleOverrideEntry> {
    if json.trim().is_empty() {
        return Vec::new();
    }

    let root: Value = match serde_json::from_str(json) {
        Ok(value) => value,
        Err(source) => {
            warnings.push(format!(
                "Overrides ignored: the file is not valid JSON ({source})."
            ));
            return Vec::new();
        }
    };

    let Some(root_object) = root.as_object() else {
        warnings.push("Overrides ignored: the file needs a \"rules\" array.".to_owned());
        return Vec::new();
    };

    let Some(entries) = root_object.get("rules").and_then(Value::as_array) else {
        warnings.push("Overrides ignored: the file needs a \"rules\" array.".to_owned());
        return Vec::new();
    };

    let mut result = Vec::with_capacity(entries.len());

    for entry in entries {
        let Some(entry_object) = entry.as_object() else {
            warnings.push("Override ignored: an entry has no string \"id\".".to_owned());
            continue;
        };

        let Some(id) = entry_object.get("id").and_then(Value::as_str) else {
            warnings.push("Override ignored: an entry has no string \"id\".".to_owned());
            continue;
        };

        let thresholds = entry_object
            .get("thresholds")
            .and_then(Value::as_object)
            .map(|thresholds| {
                let mut values = HashMap::new();
                for (name, value) in thresholds {
                    if let Some(parsed) = FactValue::from_json(value) {
                        values.insert(name.clone(), parsed);
                    } else {
                        warnings.push(format!(
                            "Override ignored: the threshold \"{name}\" has an unknown type."
                        ));
                    }
                }
                values
            });

        result.push(RuleOverrideEntry {
            id: id.to_owned(),
            enabled: entry_object.get("enabled").and_then(Value::as_bool),
            for_seconds: entry_object
                .get("forSeconds")
                .and_then(Value::as_i64)
                .and_then(|v| i32::try_from(v).ok())
                .filter(|v| *v >= 0),
            cooldown_seconds: entry_object
                .get("cooldownSeconds")
                .and_then(Value::as_i64)
                .and_then(|v| i32::try_from(v).ok())
                .filter(|v| *v >= 0),
            thresholds,
        });
    }

    result
}

/// Returns the overrides file path for a data folder.
#[must_use]
pub fn overrides_path_for(data_folder: &str) -> PathBuf {
    PathBuf::from(data_folder)
        .join("rules")
        .join(OVERRIDES_FILE_NAME)
}

/// Serialises `entries` in the shape the loader and the engine both accepts.
///
/// # Panics
///
/// Panics if serialisation fails, which should not happen for in-memory data.
#[must_use]
pub fn save_overrides_file(entries: &[RuleOverrideEntry]) -> String {
    let mut rules_array = Vec::with_capacity(entries.len());

    for entry in entries {
        let mut entry_object = Map::new();
        entry_object.insert("id".to_owned(), Value::String(entry.id.clone()));

        if let Some(enabled) = entry.enabled {
            entry_object.insert("enabled".to_owned(), Value::Bool(enabled));
        }

        if let Some(for_seconds) = entry.for_seconds {
            entry_object.insert("forSeconds".to_owned(), Value::Number(for_seconds.into()));
        }

        if let Some(cooldown_seconds) = entry.cooldown_seconds {
            entry_object.insert(
                "cooldownSeconds".to_owned(),
                Value::Number(cooldown_seconds.into()),
            );
        }

        if let Some(thresholds) = &entry.thresholds
            && !thresholds.is_empty()
        {
            let mut thresholds_object = Map::new();
            for (name, value) in thresholds {
                thresholds_object.insert(name.clone(), fact_value_to_json(value));
            }
            entry_object.insert("thresholds".to_owned(), Value::Object(thresholds_object));
        }

        rules_array.push(Value::Object(entry_object));
    }

    let mut root = Map::new();
    root.insert("schemaVersion".to_owned(), Value::Number(1.into()));
    root.insert("rules".to_owned(), Value::Array(rules_array));

    serde_json::to_string_pretty(&Value::Object(root)).unwrap()
}

fn fact_value_to_json(value: &FactValue) -> Value {
    match value {
        FactValue::Number(n) => serde_json::Number::from_f64(*n).map_or(Value::Null, Value::Number),
        FactValue::Text(text) => Value::String(text.clone()),
        FactValue::Flag(flag) => Value::Bool(*flag),
    }
}
