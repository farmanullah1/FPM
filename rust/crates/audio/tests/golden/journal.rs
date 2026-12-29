// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the file-backed ownership journal golden vectors (`journal-file` and
//! `journal-file-blocked`) against `fpm_audio::AudioGuardJournal`.

use std::fs;
use std::sync::Arc;

use fpm_audio::{AudioGuardJournal, AudioLogger, journal_path};
use serde_json::{Value, json};

use crate::common::fakes::TestLogger;
use crate::common::support::{
    assert_json_eq, bool_of, entry_from_spec, entry_snapshots, golden_expected, strings, text,
};

#[test]
fn journal_file_golden_is_replayed() {
    replay_journal_behaviour("journal-file");
}

#[test]
fn journal_file_blocked_golden_is_replayed() {
    replay_journal_behaviour("journal-file-blocked");
}

fn assert_file_text_eq(actual: Option<&str>, expected: Option<&str>, context: &str) {
    match (actual, expected) {
        (None, None) => {}
        (Some(actual), Some(expected)) => {
            // Formatting-only difference: the Rust serializer uses LF and its own spacing.
            match (
                serde_json::from_str::<Value>(actual),
                serde_json::from_str::<Value>(expected),
            ) {
                (Ok(actual_json), Ok(expected_json)) => {
                    assert_json_eq(&actual_json, &expected_json, context);
                }
                _ => assert_eq!(actual, expected, "{context} raw text"),
            }
        }
        _ => panic!("{context}: actual {actual:?}, expected {expected:?}"),
    }
}

fn count_temp_files(path: &std::path::Path) -> usize {
    let Some(directory) = path.parent() else {
        return 0;
    };
    if !directory.is_dir() {
        return 0;
    }
    fs::read_dir(directory).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .count()
    })
}

fn replay_journal_behaviour(behaviour: &str) {
    let expected = golden_expected(behaviour);
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let context = format!("{behaviour}/{name}");
        let temp = tempfile::tempdir().expect("tempdir");
        let mut path = journal_path(temp.path());
        if bool_of(case, "parentIsFile") {
            let blocker = temp.path().join("blocker");
            fs::write(&blocker, b"not a directory").expect("blocker");
            path = blocker.join("journal.json");
        } else if let Some(initial) = case.get("initialText").and_then(Value::as_str) {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("journal parent");
            }
            fs::write(&path, initial.as_bytes()).expect("initial text");
        }

        let logger = Arc::new(TestLogger::new());
        let journal =
            AudioGuardJournal::new(path.clone(), Some(logger.clone() as Arc<dyn AudioLogger>));
        let mut results = Vec::new();
        for step in case["steps"].as_array().expect("steps") {
            let value = match text(step, "action") {
                "entries" => entry_snapshots(&journal.entries()),
                "isBlocked" => Value::Bool(journal.is_blocked()),
                "tryAdd" => Value::Bool(journal.try_add(&entry_from_spec(&step["entry"]))),
                "tryRemove" => Value::Bool(journal.try_remove(text(step, "journalId"))),
                other => panic!("unknown journal op {other}"),
            };
            results.push(value);
        }

        let logs = strings(&logger.errors());
        let blocked = journal.is_blocked();
        let file_exists = path.exists();
        let final_text = if file_exists {
            fs::read_to_string(&path).ok()
        } else {
            None
        };
        let final_entries = entry_snapshots(&journal.entries());
        let temp_files = count_temp_files(&path);

        assert_json_eq(
            &json!(results),
            &case["results"],
            &format!("{context} results"),
        );
        assert_json_eq(&logs, &case["logs"], &format!("{context} logs"));
        assert_json_eq(
            &Value::Bool(blocked),
            &case["blocked"],
            &format!("{context} blocked"),
        );
        assert_json_eq(
            &Value::Bool(file_exists),
            &case["fileExists"],
            &format!("{context} fileExists"),
        );
        assert_file_text_eq(
            final_text.as_deref(),
            case["finalFileText"].as_str(),
            &format!("{context} finalFileText"),
        );
        assert_json_eq(
            &final_entries,
            &case["finalEntries"],
            &format!("{context} finalEntries"),
        );
        assert_json_eq(
            &Value::from(temp_files),
            &case["tempFilesLeft"],
            &format!("{context} tempFilesLeft"),
        );
    }
}
