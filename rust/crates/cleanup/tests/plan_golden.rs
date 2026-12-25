// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R2-03 golden vectors for the approval parser, plan freshness and report
//! model exported from the C# oracle.

mod common;

use common::{file_for, golden_files, rows_of};
use fpm_cleanup::{
    ApprovalKind, CleanupItemOutcome, CleanupItemResult, CleanupReport, DriveMeasurement,
    is_plan_stale, parse_approval,
};
use serde_json::{Value, json};
use std::time::Duration;

#[test]
fn approval_vectors_match_oracle() {
    let files = golden_files();
    for behaviour in ["plan-approval", "plan-clarifications"] {
        let file = file_for(&files, behaviour);
        for vector in &file.vectors {
            let rows = rows_of(&vector.input, "rows");
            let command = vector.input["command"].as_str().expect("command");
            let result = parse_approval(command, &rows);
            let kind = match result.kind {
                ApprovalKind::Approved => "Approved",
                ApprovalKind::Clarification => "Clarification",
            };
            let (numbers, total_bytes, total_text) = match &result.plan {
                Some(plan) => {
                    let plan = plan.plan();
                    (
                        plan.items
                            .iter()
                            .map(|item| item.number)
                            .collect::<Vec<_>>(),
                        plan.total_bytes(),
                        plan.total_text(),
                    )
                }
                None => (Vec::new(), 0, "0 B".to_owned()),
            };
            let actual = json!({
                "kind": kind,
                "message": result.message,
                "itemNumbers": numbers,
                "totalBytes": total_bytes,
                "totalText": total_text,
            });
            assert_eq!(vector.expected, actual, "{behaviour} {}", vector.name);
        }
    }
}

#[test]
fn freshness_vectors_match_oracle() {
    let files = golden_files();
    for vector in &file_for(&files, "plan-freshness").vectors {
        let expected_bytes = vector.input["expectedBytes"]
            .as_u64()
            .expect("expectedBytes");
        let expected_files = u32::try_from(vector.input["expectedFiles"].as_u64().expect("files"))
            .expect("u32 files");
        let actual_bytes = vector.input["actualBytes"].as_u64().expect("actualBytes");
        let actual_files = u32::try_from(vector.input["actualFiles"].as_u64().expect("actual"))
            .expect("u32 actual");
        let stale = is_plan_stale(expected_bytes, expected_files, actual_bytes, actual_files);
        assert_eq!(
            vector.expected,
            json!({ "stale": stale }),
            "plan-freshness {}",
            vector.name
        );
    }
}

#[test]
fn report_model_vectors_match_oracle() {
    let files = golden_files();
    for vector in &file_for(&files, "report-model").vectors {
        let actual = match vector.name.as_str() {
            "outcome-labels-match-oracle" => {
                let texts: Vec<&str> = vector.input["outcomes"]
                    .as_array()
                    .expect("outcomes")
                    .iter()
                    .map(|value| {
                        let outcome: CleanupItemOutcome =
                            serde_json::from_value(value.clone()).expect("outcome");
                        outcome.outcome_text()
                    })
                    .collect();
                json!({ "texts": texts })
            }
            "drive-measurement-texts" => {
                let results: Vec<Value> = vector.input["cases"]
                    .as_array()
                    .expect("cases")
                    .iter()
                    .map(|case| {
                        let measurement: DriveMeasurement =
                            serde_json::from_value(case.clone()).expect("measurement");
                        json!({ "delta": measurement.delta(), "text": measurement.text() })
                    })
                    .collect();
                json!({ "results": results })
            }
            "report-counts-and-measured-free-space" => {
                let items: Vec<CleanupItemResult> = vector.input["items"]
                    .as_array()
                    .expect("items")
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let outcome: CleanupItemOutcome =
                            serde_json::from_value(value["outcome"].clone()).expect("outcome");
                        CleanupItemResult {
                            number: index + 1,
                            name: format!("Row {}", index + 1),
                            path_text: "C:\\Fake\\Root1".to_owned(),
                            bytes_deleted: 0,
                            bytes_remaining: 0,
                            files_deleted: 0,
                            files_quarantined: 0,
                            bytes_quarantined: 0,
                            files_skipped: 0,
                            outcome,
                            message: "message".to_owned(),
                        }
                    })
                    .collect();
                let measurements: Vec<DriveMeasurement> = vector.input["measurements"]
                    .as_array()
                    .expect("measurements")
                    .iter()
                    .map(|value| serde_json::from_value(value.clone()).expect("measurement"))
                    .collect();
                let drive_changes: Vec<String> =
                    measurements.iter().map(DriveMeasurement::text).collect();
                let report = CleanupReport {
                    items,
                    estimated_bytes: 0,
                    bytes_deleted: 0,
                    bytes_quarantined: 0,
                    files_quarantined: 0,
                    files_deleted: 0,
                    files_skipped: 0,
                    duration: Duration::ZERO,
                    dry_run: false,
                    expired: false,
                    plan_id: "plan".to_owned(),
                    completed_utc: std::time::SystemTime::UNIX_EPOCH,
                    drive_changes: drive_changes.clone(),
                    drive_measurements: measurements,
                    quarantine_entries: Vec::new(),
                    summary: "summary".to_owned(),
                };
                json!({
                    "deletedItems": report.deleted_items(),
                    "skippedItems": report.skipped_items(),
                    "measuredFreedBytes": report.measured_freed_bytes(),
                    "hasMeasuredFreeSpace": report.has_measured_free_space(),
                    "driveChanges": drive_changes,
                })
            }
            other => panic!("unknown report-model vector {other}"),
        };
        assert_eq!(vector.expected, actual, "report-model {}", vector.name);
    }
}
