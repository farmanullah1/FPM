// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared golden replay helpers for the Audio Guard tests (card V10-R4-01).
#![allow(dead_code)]

use std::path::Path;

use fpm_audio::{AudioGuardJournalEntry, AudioSession, Clock};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

/// Fixed controller timestamp used by the C# golden exporter.
pub const FIXED_NOW: &str = "2026-12-18T14:02:00+00:00";

/// Fixed clock matching the C# scenario runner `() => AudioGuardGoldenSupport.FixedNow`.
pub struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> String {
        FIXED_NOW.to_owned()
    }
}

pub fn golden_expected(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-audio" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    assert_eq!(file.vectors.len(), 1, "{behaviour} must hold one vector");
    file.vectors[0].expected.clone()
}

pub fn golden_behaviours() -> Vec<(String, usize)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    files
        .into_iter()
        .filter(|file| file.component == "fpm-audio")
        .map(|file| (file.behaviour, file.vectors.len()))
        .collect()
}

#[must_use]
pub fn json_eq(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(left), Value::Bool(right)) => left == right,
        (Value::String(left), Value::String(right)) => left == right,
        (Value::Number(left), Value::Number(right)) => match (left.as_f64(), right.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-6,
            _ => false,
        },
        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len() && left.iter().zip(right.iter()).all(|(a, b)| json_eq(a, b))
        }
        (Value::Object(left), Value::Object(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .all(|(key, value)| right.get(key).is_some_and(|other| json_eq(value, other)))
        }
        _ => false,
    }
}

pub fn assert_json_eq(actual: &Value, expected: &Value, context: &str) {
    assert!(
        json_eq(actual, expected),
        "{context}\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(actual).unwrap_or_default(),
        serde_json::to_string_pretty(expected).unwrap_or_default()
    );
}

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing string '{key}'"))
}

pub fn bool_of(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

#[allow(clippy::cast_possible_truncation)]
pub fn f32_of(value: &Value, key: &str) -> f32 {
    value
        .get(key)
        .and_then(Value::as_f64)
        .map_or(0.0, |number| number as f32)
}

pub fn i32_of(value: &Value, key: &str) -> i32 {
    value
        .get(key)
        .and_then(Value::as_i64)
        .map_or(0, |number| i32::try_from(number).unwrap_or(0))
}

pub fn num(value: f32) -> Value {
    Value::from(f64::from(value))
}

pub fn mask_journal_id(journal_id: &str) -> String {
    if journal_id.len() == 32
        && journal_id
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        "<generated>".to_owned()
    } else {
        journal_id.to_owned()
    }
}

pub fn entry_snapshot(entry: &AudioGuardJournalEntry) -> Value {
    json!({
        "journalId": mask_journal_id(&entry.journal_id),
        "endpointId": &entry.endpoint_id,
        "wasMuted": entry.was_muted,
        "previousVolumePercent": num(entry.previous_volume_percent),
        "reason": &entry.reason,
        "recordedAt": &entry.recorded_at,
        "isSession": entry.is_session,
        "targetVolumePercent": match entry.target_volume_percent {
            Some(value) => num(value),
            None => Value::Null,
        },
    })
}

pub fn entry_snapshots(entries: &[AudioGuardJournalEntry]) -> Value {
    Value::Array(entries.iter().map(entry_snapshot).collect())
}

#[allow(clippy::cast_possible_truncation)]
pub fn entry_from_spec(spec: &Value) -> AudioGuardJournalEntry {
    let target = spec
        .get("targetVolumePercent")
        .and_then(Value::as_f64)
        .map(|value| value as f32);
    AudioGuardJournalEntry {
        journal_id: text(spec, "journalId").to_owned(),
        endpoint_id: text(spec, "endpointId").to_owned(),
        was_muted: bool_of(spec, "wasMuted"),
        previous_volume_percent: f32_of(spec, "previousVolumePercent"),
        reason: spec
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        recorded_at: spec
            .get("recordedAt")
            .and_then(Value::as_str)
            .unwrap_or(FIXED_NOW)
            .to_owned(),
        is_session: bool_of(spec, "isSession"),
        target_volume_percent: target,
    }
}

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
pub fn session_from_value(value: &Value) -> AudioSession {
    let pid = value
        .get("pid")
        .and_then(Value::as_i64)
        .map_or(4242, |number| i64::from(number as i32) as u32);
    AudioSession {
        id: text(value, "id").to_owned(),
        process_id: pid,
        process_name: text(value, "processName").to_owned(),
        endpoint_id: value
            .get("endpointId")
            .and_then(Value::as_str)
            .unwrap_or("speaker")
            .to_owned(),
        is_muted: bool_of(value, "muted"),
        volume_percent: f32_of(value, "volumePercent"),
        has_active_capture: bool_of(value, "hasActiveCapture"),
    }
}

pub fn strings(values: &[String]) -> Value {
    Value::Array(
        values
            .iter()
            .map(|value| Value::String(value.clone()))
            .collect(),
    )
}
