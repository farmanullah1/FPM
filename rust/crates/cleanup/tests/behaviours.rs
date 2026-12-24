// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R2-02 cleanup logic golden vectors for the byte formatter, profiles,
//! modes and health-check handoff exported from the C# oracle.

mod common;

use common::{file_for, golden_files, rows_of, tier};
use fpm_cleanup::{
    ALL_STAGES, CleanupProfileKind, HealthCleanupRequest, HealthStage, ONE_CLICK, apply_mode,
    find_mode, format_bytes, format_delta, health_apply_request, health_includes_row,
    is_actionable, modes, profile_includes, profiles,
};
use serde_json::{Value, json};

#[test]
fn byte_formatter_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "byte-formatter");
    assert_eq!(file.vectors.len(), 1);
    for vector in &file.vectors {
        let values: Vec<i64> = vector.input["values"]
            .as_array()
            .expect("values")
            .iter()
            .map(|value| value.as_i64().expect("i64"))
            .collect();
        let actual = json!({
            "format": values.iter().map(|value| format_bytes(*value)).collect::<Vec<_>>(),
            "delta": values.iter().map(|value| format_delta(*value)).collect::<Vec<_>>(),
        });
        assert_eq!(vector.expected, actual, "byte-formatter {}", vector.name);
    }
}

#[test]
fn profile_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "cleanup-profiles");
    assert_eq!(file.vectors.len(), 2);
    for vector in &file.vectors {
        let actual = match vector.name.as_str() {
            "catalog-and-modes" => {
                let list = modes();
                let selectable: Vec<&str> = list
                    .iter()
                    .filter(|mode| mode.is_selectable)
                    .map(|mode| mode.id)
                    .collect();
                json!({
                    "profiles": profiles(),
                    "modes": list,
                    "selectableIds": selectable,
                    "oneId": ONE_CLICK,
                })
            }
            "includes-matrix" => {
                let results: Vec<bool> = vector.input["cases"]
                    .as_array()
                    .expect("cases")
                    .iter()
                    .map(|case| {
                        let kind: CleanupProfileKind =
                            serde_json::from_value(case["profile"].clone()).expect("profile");
                        profile_includes(
                            kind,
                            case["ruleId"].as_str().expect("ruleId"),
                            tier(&case["tier"]),
                            case["isRunning"].as_bool().unwrap_or(false),
                        )
                    })
                    .collect();
                json!({ "results": results })
            }
            other => panic!("unknown cleanup-profiles vector {other}"),
        };
        assert_eq!(vector.expected, actual, "cleanup-profiles {}", vector.name);
    }
}

#[test]
fn mode_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "cleanup-modes");
    assert_eq!(file.vectors.len(), 1);
    for vector in &file.vectors {
        let base = rows_of(&vector.input, "rows");
        let results: Vec<Value> = vector.input["cases"]
            .as_array()
            .expect("cases")
            .iter()
            .map(|case| {
                let mut rows = base.clone();
                let mode = find_mode(case["modeId"].as_str()).expect("mode exists");
                let ticked = apply_mode(&mode, &mut rows);
                json!({
                    "ticked": ticked,
                    "selected": rows.iter().map(|row| row.is_selected).collect::<Vec<_>>(),
                })
            })
            .collect();
        assert_eq!(
            vector.expected,
            json!({ "results": results }),
            "cleanup-modes {}",
            vector.name
        );
    }
}

#[test]
fn health_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "cleanup-health");
    assert_eq!(file.vectors.len(), 2);
    for vector in &file.vectors {
        let actual = match vector.name.as_str() {
            "requests-and-button-text" => {
                let requests: Vec<Value> = vector.input["requests"]
                    .as_array()
                    .expect("requests")
                    .iter()
                    .map(|value| {
                        let request: HealthCleanupRequest =
                            serde_json::from_value(value.clone()).expect("request");
                        json!({
                            "isEmpty": request.is_empty(),
                            "includesSpace": request.includes(HealthStage::Space),
                            "buttonText": request.button_text(),
                        })
                    })
                    .collect();
                let mut actionable = serde_json::Map::new();
                for stage in ALL_STAGES {
                    actionable.insert(stage.name().to_owned(), Value::Bool(is_actionable(stage)));
                }
                json!({ "requests": requests, "actionable": actionable })
            }
            "apply-selection" => {
                let results: Vec<Value> = vector.input["cases"]
                    .as_array()
                    .expect("cases")
                    .iter()
                    .map(|case| {
                        let request: HealthCleanupRequest =
                            serde_json::from_value(case["request"].clone()).expect("request");
                        let mut rows = rows_of(case, "rows");
                        let includes: Vec<bool> = rows
                            .iter()
                            .map(|row| health_includes_row(&request, row.rule.tier, row.bytes))
                            .collect();
                        let ticked = health_apply_request(&request, &mut rows);
                        json!({
                            "ticked": ticked,
                            "selected": rows.iter().map(|row| row.is_selected).collect::<Vec<_>>(),
                            "includes": includes,
                        })
                    })
                    .collect();
                json!({ "results": results })
            }
            other => panic!("unknown cleanup-health vector {other}"),
        };
        assert_eq!(vector.expected, actual, "cleanup-health {}", vector.name);
    }
}
