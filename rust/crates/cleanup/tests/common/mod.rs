// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(dead_code)]
//! Shared fixtures for the V10-R2-02 cleanup logic golden replay tests.

use std::path::PathBuf;

use fpm_cleanup::{Action, Confidence, Rule, ScanCandidate, Tier};
use fpm_golden::{VectorFile, load_golden_dir};
use serde_json::Value;

const COMPONENT: &str = "fpm-cleanup";

pub fn golden_files() -> Vec<VectorFile> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    load_golden_dir(root)
        .expect("golden load")
        .into_iter()
        .filter(|file| file.component == COMPONENT)
        .collect()
}

pub fn file_for(files: &[VectorFile], behaviour: &str) -> VectorFile {
    files
        .iter()
        .find(|file| file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing behaviour {behaviour}"))
        .clone()
}

pub fn tier(value: &Value) -> Tier {
    serde_json::from_value(value.clone()).expect("tier")
}

pub fn row_candidate(row: &Value) -> ScanCandidate {
    let rule = Rule {
        id: row
            .get("ruleId")
            .and_then(Value::as_str)
            .unwrap_or("row")
            .to_owned(),
        category: row
            .get("category")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        application: "Test".to_owned(),
        name: "Row".to_owned(),
        description: "Test".to_owned(),
        safety_note: "Test".to_owned(),
        rebuild_impact: "Test".to_owned(),
        tier: row.get("tier").map_or(Tier::Safe, tier),
        confidence: Confidence::Verified,
        evidence: String::new(),
        action: Action::DeleteContents,
        roots: Vec::new(),
        extensions: Vec::new(),
        minimum_age_minutes: 0,
        requires_elevation: false,
        requires_app_closed: false,
        process_name: None,
    };
    let number = row
        .get("number")
        .and_then(Value::as_u64)
        .map_or(0, |value| usize::try_from(value).unwrap_or(0));
    let file_count = row
        .get("fileCount")
        .and_then(Value::as_u64)
        .map_or(0, |value| u32::try_from(value).unwrap_or(0));
    let folder_count = row
        .get("folderCount")
        .and_then(Value::as_u64)
        .map_or(0, |value| u32::try_from(value).unwrap_or(0));
    ScanCandidate {
        number,
        rule,
        roots: row
            .get("roots")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            }),
        bytes: row.get("bytes").and_then(Value::as_u64).unwrap_or(0),
        file_count,
        folder_count,
        oldest_write: None,
        newest_write: None,
        is_selected: row
            .get("isSelected")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        is_running: row
            .get("isRunning")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

pub fn rows_of(input: &Value, key: &str) -> Vec<ScanCandidate> {
    input
        .get(key)
        .and_then(Value::as_array)
        .expect("rows array")
        .iter()
        .map(row_candidate)
        .collect()
}
