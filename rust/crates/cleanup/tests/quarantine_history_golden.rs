// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `quarantine-history` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use fpm_cleanup::{
    CleanupHistoryEntry, QuarantineEntry, QuarantinePurgeResult, RestorePointInfo, build_timeline,
    build_undo_center,
};
use fpm_golden::{VectorFile, load_golden_dir};
use serde_json::{Value, json};

const COMPONENT: &str = "fpm-cleanup";
const BEHAVIOUR: &str = "quarantine-history";
const EXPECTED_VECTORS: usize = 4;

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

fn boolean(value: &Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("bool field {key}"))
}

fn replay(file: &VectorFile) -> usize {
    let mut replayed = 0;
    for vector in &file.vectors {
        let actual = match vector.name.as_str() {
            "quarantine-entry-labels" => {
                let entries = vector.input["entries"].as_array().expect("entries");
                let labels: Vec<Value> = entries
                    .iter()
                    .map(|entry| {
                        let item = QuarantineEntry {
                            id: text(entry, "id").to_owned(),
                            original_path: text(entry, "originalPath").to_owned(),
                            stored_path: text(entry, "storedPath").to_owned(),
                            quarantined_utc: UNIX_EPOCH,
                            sha256: text(entry, "sha256").to_owned(),
                            bytes: number(entry, "bytes"),
                            rule_id: text(entry, "ruleId").to_owned(),
                            reason: text(entry, "reason").to_owned(),
                        };
                        json!({
                            "name": item.name(),
                            "sizeText": item.size_text(),
                            "hashText": item.hash_text(),
                        })
                    })
                    .collect();
                json!({ "labels": labels })
            }
            "quarantine-purge-messages" => {
                let cases = vector.input["cases"].as_array().expect("cases");
                let messages: Vec<String> = cases
                    .iter()
                    .map(|case| {
                        let result = QuarantinePurgeResult {
                            entries_removed: u32::try_from(number(case, "entriesRemoved"))
                                .expect("u32"),
                            bytes_removed: number(case, "bytesRemoved"),
                        };
                        result.message()
                    })
                    .collect();
                json!({ "messages": messages })
            }
            "history-entry-labels" => {
                let entries = vector.input["entries"].as_array().expect("entries");
                let labels: Vec<Value> = entries
                    .iter()
                    .map(|entry| {
                        let history = CleanupHistoryEntry {
                            completed_utc: UNIX_EPOCH,
                            plan_id: text(entry, "planId").to_owned(),
                            dry_run: boolean(entry, "dryRun"),
                            estimated_bytes: 0,
                            bytes_deleted: number(entry, "bytesDeleted"),
                            files_deleted: u32::try_from(number(entry, "filesDeleted"))
                                .expect("u32"),
                            files_skipped: u32::try_from(number(entry, "filesSkipped"))
                                .expect("u32"),
                            summary: String::new(),
                        };
                        let display = history.display_text();
                        let prefix = format!("{} · ", history.completed_text());
                        let tail = display.strip_prefix(&prefix).unwrap_or(&display).to_owned();
                        json!({
                            "sizeText": history.size_text(),
                            "modeText": history.mode_text(),
                            "displayTail": tail,
                        })
                    })
                    .collect();
                json!({ "labels": labels })
            }
            "restore-point-display-text" => {
                let points = vector.input["points"].as_array().expect("points");
                let texts: Vec<String> = points
                    .iter()
                    .map(|point| {
                        let sequence = u32::try_from(number(point, "sequenceNumber")).expect("u32");
                        RestorePointInfo::new(
                            sequence,
                            text(point, "description"),
                            text(point, "createdLocal"),
                        )
                        .display_text()
                    })
                    .collect();
                json!({ "texts": texts })
            }
            other => panic!("unknown quarantine-history vector {other}"),
        };
        assert_eq!(
            vector.expected, actual,
            "quarantine-history vector {}",
            vector.name
        );
        replayed += 1;
    }
    replayed
}

#[test]
fn quarantine_history_vectors_match_csharp_oracle() {
    let files = load_golden_dir(golden_root()).expect("golden vectors load");
    let file = files
        .iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("quarantine-history golden file");
    assert_eq!(replay(file), EXPECTED_VECTORS);

    // The undo-center helpers are pure Rust and covered by unit tests; this guards the wiring.
    let state = build_undo_center(&[], &[], &[], Ok(0));
    assert!(!state.has_quarantine_entries);
    assert_eq!(build_timeline(&[], &[], None).len(), 0);
}
