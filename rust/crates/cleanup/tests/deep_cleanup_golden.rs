// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `deep-cleanup-window` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_cleanup::{
    CleanupSelection, DriveMeasurement, REVIEW_CANCEL_HINT, confirm_button_text,
    delete_button_text, drive_chip_text, expand_text, format_bytes, from_health_check_text,
    group_selected_text, method_for, method_note, mode_message, path_summary, report_drive_text,
    report_freed_text, report_row_detail, report_skipped_text, report_text, review_headline,
    review_tier_text, scan_nothing_text, steps, undo_button_text, undo_summary_text, why_text,
};
use fpm_golden::{VectorFile, load_golden_dir};
use serde_json::{Value, json};

const COMPONENT: &str = "fpm-cleanup";
const BEHAVIOUR: &str = "deep-cleanup-window";
const EXPECTED_VECTORS: usize = 2;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

fn number(value: &Value, key: &str) -> u64 {
    value
        .get(key)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("number field {key}"))
}

fn count(value: &Value, key: &str) -> usize {
    usize::try_from(number(value, key)).expect("usize")
}

fn boolean(value: &Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("bool field {key}"))
}

fn string_array(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("array field {key}"))
        .iter()
        .map(|item| item.as_str().expect("string item").to_owned())
        .collect()
}

fn size(value: &Value, key: &str) -> String {
    format_bytes(i64::try_from(number(value, key)).expect("bytes"))
}

fn replay_window_texts(input: &Value, expected: &Value) {
    let modes: Vec<String> = input["modeCases"]
        .as_array()
        .expect("modeCases")
        .iter()
        .map(|case| mode_message(text(case, "label"), count(case, "ticked")))
        .collect();
    assert_eq!(expected["modeMessages"], json!(modes), "modeMessages");

    let selection = &input["selection"];
    let selected_count = count(selection, "count");
    let selection_text = CleanupSelection {
        count: selected_count,
        bytes: number(selection, "bytes"),
    }
    .summary_text();
    assert_eq!(expected["selectionText"], selection_text, "selectionText");
    assert_eq!(
        expected["deleteButtonText"],
        delete_button_text(selected_count, &size(selection, "bytes")),
        "deleteButtonText"
    );

    let review = &input["review"];
    let row_count = count(review, "count");
    let total = size(review, "bytes");
    let quarantine = boolean(review, "quarantine");
    assert_eq!(
        expected["reviewHeadline"],
        review_headline(row_count, &total),
        "reviewHeadline"
    );
    assert_eq!(
        expected["reviewTierText"],
        review_tier_text(count(review, "caution"), count(review, "optIn")),
        "reviewTierText"
    );
    assert_eq!(
        expected["confirmButtonText"],
        confirm_button_text(row_count, &total),
        "confirmButtonText"
    );
    assert_eq!(
        expected["methodNote"],
        method_note(quarantine),
        "methodNote"
    );

    let rows: Vec<Value> = input["reviewRows"]
        .as_array()
        .expect("reviewRows")
        .iter()
        .map(|row| {
            json!({
                "numberText": format!("#{}", number(row, "number")),
                "name": text(row, "name"),
                "category": text(row, "category"),
                "sizeText": size(row, "sizeBytes"),
                "tierText": text(row, "tier"),
                "methodText": method_for(boolean(review, "isRecycleBin"), quarantine),
            })
        })
        .collect();
    assert_eq!(expected["reviewRows"], json!(rows), "reviewRows");
}

fn replay_window_labels(input: &Value, expected: &Value) {
    let step_views: Vec<Value> = steps(Some(count(input, "stepsCurrent")))
        .into_iter()
        .map(|step| json!({ "label": step.label, "current": step.current, "done": step.done }))
        .collect();
    assert_eq!(expected["steps"], json!(step_views), "steps");
    assert_eq!(expected["cancelHint"], REVIEW_CANCEL_HINT, "cancelHint");
    let review_step = steps(Some(1)).into_iter().find(|step| step.current);
    assert_eq!(
        expected["cancelStepIsReview"],
        json!(review_step.is_some_and(|step| step.label == "Review")),
        "cancelStepIsReview"
    );

    let summaries: Vec<String> = input["pathCases"]
        .as_array()
        .expect("pathCases")
        .iter()
        .map(|case| path_summary(&string_array(case, "roots")))
        .collect();
    assert_eq!(expected["pathSummaries"], json!(summaries), "pathSummaries");
    assert_eq!(
        expected["healthCheckText"],
        from_health_check_text(count(input, "healthCards")),
        "healthCheckText"
    );
    let group = &input["groupCase"];
    assert_eq!(
        expected["groupSelectedText"],
        group_selected_text(count(group, "selected"), count(group, "total")),
        "groupSelectedText"
    );
    let toggles = &input["toggles"];
    assert_eq!(
        expected["expandText"],
        expand_text(boolean(toggles, "expanded")),
        "expandText"
    );
    assert_eq!(
        expected["whyText"],
        why_text(boolean(toggles, "whyVisible")),
        "whyText"
    );
    assert_eq!(
        expected["driveChipText"],
        drive_chip_text(None, "", ""),
        "driveChipText"
    );
    assert_eq!(
        expected["emptyScanText"],
        scan_nothing_text(),
        "emptyScanText"
    );
}

fn replay_report_rows(input: &Value, expected: &Value) {
    let rows: Vec<Value> = input["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| {
            json!({
                "numberText": format!("#{}", number(item, "number")),
                "name": text(item, "name"),
                "outcomeText": text(item, "outcomeText"),
                "detailText": report_row_detail(
                    number(item, "deletedBytes"),
                    u32::try_from(number(item, "deletedFiles")).expect("u32"),
                    number(item, "quarantinedBytes"),
                    u32::try_from(number(item, "quarantinedFiles")).expect("u32"),
                    text(item, "message"),
                ),
                "isSkipped": boolean(item, "isSkipped"),
            })
        })
        .collect();
    assert_eq!(expected["reportRows"], json!(rows), "reportRows");
}

fn replay_report_texts(input: &Value, expected: &Value) {
    let freed = input["freedCases"].as_array().expect("freedCases");
    let measured = &freed[0];
    assert_eq!(
        expected["reportFreedText"],
        report_freed_text(
            boolean(measured, "hasMeasured"),
            &size(measured, "measuredBytes"),
            &size(measured, "deletedBytes")
        ),
        "reportFreedText"
    );
    let unmeasured = &freed[1];
    assert_eq!(
        expected["unmeasuredFreedText"],
        report_freed_text(
            boolean(unmeasured, "hasMeasured"),
            "",
            &size(unmeasured, "deletedBytes")
        ),
        "unmeasuredFreedText"
    );
    assert_eq!(
        expected["reportSkippedText"],
        report_skipped_text(count(input, "skippedCount")),
        "reportSkippedText"
    );

    let lines: Vec<String> = input["driveMeasurements"]
        .as_array()
        .expect("driveMeasurements")
        .iter()
        .map(|item| {
            DriveMeasurement {
                drive: text(item, "drive").to_owned(),
                free_before: number(item, "freeBefore"),
                free_after: number(item, "freeAfter"),
            }
            .text()
        })
        .collect();
    assert_eq!(
        expected["reportDriveText"],
        report_drive_text(&lines),
        "reportDriveText"
    );
    assert_eq!(
        expected["unmeasuredDriveText"],
        report_drive_text(&[]),
        "unmeasuredDriveText"
    );
    assert_eq!(
        expected["reportText"],
        report_text("", text(input, "summary")),
        "reportText"
    );

    let undo = &input["undo"];
    let undo_count = count(undo, "count");
    assert_eq!(
        expected["undoBeforeText"],
        undo_button_text(undo_count, boolean(undo, "beforeCompleted")),
        "undoBeforeText"
    );
    assert_eq!(
        expected["undoAfterText"],
        undo_button_text(undo_count, boolean(undo, "afterCompleted")),
        "undoAfterText"
    );
    assert_eq!(
        expected["runStatus"],
        undo_summary_text(count(undo, "restored"), count(undo, "total"), &[]),
        "runStatus"
    );
}

fn replay(file: &VectorFile) -> usize {
    let mut replayed = 0;
    for vector in &file.vectors {
        match vector.name.as_str() {
            "deep-cleanup-window" => {
                replay_window_texts(&vector.input, &vector.expected);
                replay_window_labels(&vector.input, &vector.expected);
            }
            "deep-cleanup-report" => {
                replay_report_rows(&vector.input, &vector.expected);
                replay_report_texts(&vector.input, &vector.expected);
            }
            other => panic!("unknown deep-cleanup-window vector {other}"),
        }
        replayed += 1;
    }
    replayed
}

#[test]
fn deep_cleanup_vectors_match_csharp_oracle() {
    let files = load_golden_dir(golden_root()).expect("golden vectors load");
    let file = files
        .iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("deep-cleanup-window golden file");
    assert_eq!(replay(file), EXPECTED_VECTORS);
}
