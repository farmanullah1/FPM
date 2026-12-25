// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `process` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{
    CANCEL_STATUS, CloseOutcome, ICON_KEY, INITIAL_SUMMARY, ProcessBackend, ProcessInfo,
    ProcessManager, ProcessSample, ROW_TEXT_SORT_OPTIONS, Tabs, TerminateOutcome, background,
    end_prompt, filter_and_sort, footprint_text, foreground, is_background, is_user_app, suggested,
};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "process";
const EXPECTED_VECTORS: usize = 2;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn golden_file() -> VectorFile {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("process golden file");
    assert_eq!(file.vectors.len(), EXPECTED_VECTORS);
    file
}

fn vector<'a>(file: &'a VectorFile, name: &str) -> &'a fpm_golden::Vector {
    file.vectors
        .iter()
        .find(|vector| vector.name == name)
        .unwrap_or_else(|| panic!("missing vector {name}"))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

fn names(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("array field {key}"))
        .iter()
        .map(|item| item.as_str().expect("string item").to_owned())
        .collect()
}

fn rows_from(input: &Value) -> Vec<ProcessInfo> {
    input["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            ProcessInfo::new(
                u32::try_from(row["processId"].as_u64().expect("id")).expect("pid"),
                text(row, "name").to_owned(),
                row["cpuPercent"].as_f64().expect("cpu"),
                row["memoryBytes"].as_i64().expect("memory"),
                row["isSystem"].as_bool().expect("system"),
                row["hasMainWindow"].as_bool().expect("window"),
            )
        })
        .collect()
}

#[test]
fn process_list_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "process-list");
    let input = &vector.input;
    let expected = &vector.expected;
    let rows = rows_from(input);
    let apps = foreground(&rows);
    let search = input["search"].as_str();
    let sort = &input["sort"];

    assert_eq!(
        apps.iter().map(|row| row.name.clone()).collect::<Vec<_>>(),
        names(expected, "foregroundNames")
    );
    assert_eq!(
        background(&rows)
            .iter()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        names(expected, "backgroundNames")
    );
    let top = suggested(&apps);
    assert_eq!(
        i64::try_from(top.len()).expect("len"),
        expected["suggestedCount"]
            .as_i64()
            .expect("suggested count")
    );
    assert_eq!(
        top.iter().map(|row| row.name.clone()).collect::<Vec<_>>(),
        names(expected, "suggestedNames")
    );
    assert_eq!(
        filter_and_sort(&rows, search, sort["memory"].as_str())
            .iter()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        names(expected, "searchMemoryNames")
    );
    assert_eq!(
        filter_and_sort(&apps, None, sort["cpu"].as_str())
            .iter()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        names(expected, "cpuOrderNames")
    );
    assert_eq!(
        filter_and_sort(&apps, None, sort["name"].as_str())
            .iter()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        names(expected, "nameOrderNames")
    );
    assert_eq!(
        filter_and_sort(&apps, Some(""), sort["memory"].as_str())
            .iter()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        names(expected, "memoryOrderNames")
    );

    let two = vec![
        ProcessInfo::new(1, "a".to_owned(), 0.0, 1024 * 1024, false, true),
        ProcessInfo::new(2, "b".to_owned(), 0.0, 1024 * 1024, false, true),
    ];
    assert_eq!(footprint_text(&two), text(expected, "twoAppsFootprint"));
    assert_eq!(footprint_text(&two[..1]), text(expected, "oneAppFootprint"));
    let system_window = ProcessInfo::new(1, "svchost".to_owned(), 0.0, 1, true, true);
    assert_eq!(
        is_user_app(&system_window),
        expected["systemWithWindowIsNotUserApp"]
            .as_bool()
            .expect("bool")
    );
    let windowed = ProcessInfo::new(1, "chrome".to_owned(), 0.0, 1, false, true);
    assert_eq!(
        is_background(&windowed),
        expected["windowedIsNotBackground"].as_bool().expect("bool")
    );
    assert_eq!(
        i64::try_from(fpm_system::SUGGESTED_COUNT).expect("count"),
        expected["suggestedCountValue"].as_i64().expect("value")
    );
}

struct FakeBackend {
    rows: Vec<ProcessSample>,
    close_exits: bool,
    ended: bool,
    closed: bool,
}

impl ProcessBackend for FakeBackend {
    fn snapshot(&mut self) -> Result<Vec<ProcessSample>, String> {
        if self.ended {
            return Ok(Vec::new());
        }
        Ok(self.rows.clone())
    }

    fn request_close(&mut self, _pid: u32, _wait_ms: u32) -> Result<CloseOutcome, String> {
        if self.close_exits {
            self.closed = true;
            Ok(CloseOutcome::Closed)
        } else {
            Ok(CloseOutcome::StillRunning)
        }
    }

    fn terminate(&mut self, _pid: u32) -> TerminateOutcome {
        self.ended = true;
        TerminateOutcome::Ended
    }
}

fn controller(close_exits: bool) -> ProcessManager<FakeBackend> {
    ProcessManager::new(
        FakeBackend {
            rows: vec![ProcessSample {
                process_id: 7,
                name: "editor".to_owned(),
                cpu_ticks: 0,
                memory_bytes: 1_000_000,
                session_id: 1,
                has_main_window: true,
            }],
            close_exits,
            ended: false,
            closed: false,
        },
        99_999,
        "FPM".to_owned(),
    )
}

#[test]
fn process_texts_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "process-texts");
    let input = &vector.input;
    let expected = &vector.expected;
    let row = &input["row"];
    let process = ProcessInfo::new(
        u32::try_from(row["processId"].as_u64().expect("pid")).expect("pid"),
        text(row, "name").to_owned(),
        row["cpuPercent"].as_f64().expect("cpu"),
        row["memoryBytes"].as_i64().expect("memory"),
        false,
        true,
    );
    assert_eq!(ICON_KEY, text(expected, "iconKey"));
    assert_eq!(process.pid_text(), text(expected, "pidText"));
    assert_eq!(process.memory_line(), text(expected, "memoryLine"));
    assert_eq!(process.cpu_text(), text(expected, "cpuText"));
    assert_eq!(process.memory_text(), text(expected, "memoryText"));
    assert_eq!(
        ROW_TEXT_SORT_OPTIONS.to_vec(),
        names(expected, "sortOptions")
    );
    assert_eq!(text(&input["tabs"], "apps"), Tabs::APPS);
    assert_eq!(input["tabs"]["background"], Tabs::BACKGROUND);
    assert_eq!(input["tabs"]["memory"], Tabs::MEMORY);

    let mut failing = controller(false);
    let rows = failing.refresh(1_000, 4).expect("refresh");
    assert_eq!(
        footprint_text(&foreground(&rows)),
        text(expected, "summary")
    );
    let outcome = failing.request_close(7, 5_000).expect("close");
    assert!(!outcome.success);
    assert_eq!(outcome.message, text(expected, "stillRunningStatus"));
    assert_eq!(
        outcome.needs_confirm,
        expected["needsConfirm"].as_bool().expect("bool")
    );
    assert_eq!(end_prompt("editor"), text(expected, "endPrompt"));
    assert_eq!(CANCEL_STATUS, text(expected, "cancelStatus"));
    let rows = failing.refresh(2_000, 4).expect("refresh");
    assert_eq!(rows.len(), 1);
    let outcome = failing.request_close(7, 5_000).expect("close");
    assert!(outcome.needs_confirm);
    let ended = failing.confirm_end(7).expect("confirm");
    assert!(ended.success);
    assert_eq!(ended.message, text(expected, "endedStatus"));

    let mut closing = controller(true);
    let rows = closing.refresh(1_000, 4).expect("refresh");
    assert_eq!(
        footprint_text(&foreground(&rows)),
        text(expected, "summary")
    );
    let outcome = closing.request_close(7, 5_000).expect("close");
    assert!(outcome.success);
    assert_eq!(outcome.message, text(expected, "closedStatus"));
    assert_eq!(
        outcome.needs_confirm,
        expected["needsConfirmAfterClose"].as_bool().expect("bool")
    );
    assert_eq!(INITIAL_SUMMARY, text(expected, "initialSummary"));
}
