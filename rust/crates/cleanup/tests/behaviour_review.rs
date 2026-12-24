// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R2-02 review golden vectors for groups, candidate/result text and
//! elevated targets exported from the C# oracle.

mod common;

use common::{file_for, golden_files, rows_of};
use fpm_cleanup::{
    CleanupItemOutcome, CleanupSelection, DriveMeasurement, ElevatedCleanTarget, Rule,
    ScanCandidate, ScanResult, build_groups, elevated_all, elevated_try_get, summarize,
    summarize_all,
};
use serde_json::{Value, json};

#[test]
fn group_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "cleanup-groups");
    assert_eq!(file.vectors.len(), 2);
    for vector in &file.vectors {
        let rows = rows_of(&vector.input, "rows");
        let actual = match vector.name.as_str() {
            "groups-order-and-worst-tier" => {
                let groups: Vec<Value> = build_groups(&rows)
                    .iter()
                    .map(|group| {
                        json!({
                            "key": group.key,
                            "title": group.title,
                            "iconKey": group.icon_key,
                            "bytes": group.bytes(),
                            "sizeText": group.size_text(),
                            "countText": group.count_text(),
                            "tier": serde_json::to_value(group.tier()).expect("tier"),
                            "tierText": group.tier_text(),
                            "rowNumbers": group.rows.iter().map(|row| row.number).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                json!({ "groups": groups })
            }
            "summarize-and-filter" => {
                let selection = |value: CleanupSelection| {
                    json!({
                        "count": value.count,
                        "bytes": value.bytes,
                        "sizeText": value.size_text(),
                        "summaryText": value.summary_text(),
                        "isEmpty": value.is_empty(),
                    })
                };
                let filter_ids: Vec<String> = vector.input["filterRuleIds"]
                    .as_array()
                    .expect("filterRuleIds")
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                let filtered = summarize(&rows, |row| filter_ids.contains(&row.rule.id));
                let empty: Vec<ScanCandidate> = Vec::new();
                json!({
                    "all": selection(summarize_all(&rows)),
                    "filtered": selection(filtered),
                    "empty": selection(summarize_all(&empty)),
                })
            }
            other => panic!("unknown cleanup-groups vector {other}"),
        };
        assert_eq!(vector.expected, actual, "cleanup-groups {}", vector.name);
    }
}

#[test]
fn text_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "cleanup-text");
    assert_eq!(file.vectors.len(), 3);
    for vector in &file.vectors {
        let actual = match vector.name.as_str() {
            "candidate-fields-and-text" => {
                let rows: Vec<Value> = vector.input["rows"]
                    .as_array()
                    .expect("rows")
                    .iter()
                    .map(|row| {
                        let rule: Rule = serde_json::from_value(row["rule"].clone()).expect("rule");
                        let mut candidate = common::row_candidate(row);
                        candidate.rule = rule;
                        json!({
                            "title": candidate.title(),
                            "category": candidate.rule.category,
                            "application": candidate.rule.application,
                            "tierText": candidate.tier_text(),
                            "confidenceText": candidate.confidence_text(),
                            "isOptIn": candidate.is_opt_in(),
                            "isCaution": candidate.is_caution(),
                            "sizeText": candidate.size_text(),
                            "pathText": candidate.path_text(),
                            "detailText": candidate.detail_text(),
                            "safetyText": candidate.safety_text(),
                            "rebuildText": candidate.rebuild_text(),
                        })
                    })
                    .collect();
                json!({ "rows": rows })
            }
            "scan-result-totals" => {
                let items = rows_of(&vector.input, "rows");
                let result = ScanResult {
                    items,
                    notes: vec!["note".to_owned()],
                };
                json!({
                    "selectedBytes": result.selected_bytes(),
                    "selectableCount": result.selectable_count(),
                    "totalText": result.total_text(),
                    "notes": result.notes,
                })
            }
            "outcome-and-drive-text" => {
                let outcome_text: Vec<&str> = vector.input["outcomes"]
                    .as_array()
                    .expect("outcomes")
                    .iter()
                    .map(|value| {
                        let outcome: CleanupItemOutcome =
                            serde_json::from_value(value.clone()).expect("outcome");
                        outcome.outcome_text()
                    })
                    .collect();
                let drives: Vec<Value> = vector.input["drives"]
                    .as_array()
                    .expect("drives")
                    .iter()
                    .map(|value| {
                        let drive: DriveMeasurement =
                            serde_json::from_value(value.clone()).expect("drive");
                        json!({ "delta": drive.delta(), "text": drive.text() })
                    })
                    .collect();
                json!({ "outcomeText": outcome_text, "drives": drives })
            }
            other => panic!("unknown cleanup-text vector {other}"),
        };
        assert_eq!(vector.expected, actual, "cleanup-text {}", vector.name);
    }
}

#[test]
fn elevated_target_vectors_match_oracle() {
    let files = golden_files();
    let file = file_for(&files, "elevated-targets");
    assert_eq!(file.vectors.len(), 1);
    for vector in &file.vectors {
        let windows = vector.input["windowsFolder"]
            .as_str()
            .expect("windowsFolder");
        let lookups: Vec<Value> = vector.input["ruleIds"]
            .as_array()
            .expect("ruleIds")
            .iter()
            .map(|value| {
                let (found, target): (bool, ElevatedCleanTarget) =
                    elevated_try_get(value.as_str(), windows);
                let mut object = serde_json::to_value(&target).expect("target");
                let map = object.as_object_mut().expect("target object");
                map.insert("found".to_owned(), Value::Bool(found));
                map.insert("inputRuleId".to_owned(), value.clone());
                object
            })
            .collect();
        let actual = json!({
            "all": elevated_all(windows),
            "lookups": lookups,
        });
        assert_eq!(vector.expected, actual, "elevated-targets {}", vector.name);
    }
}
