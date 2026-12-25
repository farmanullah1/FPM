// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `startup` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{
    FILTERS, INITIAL_HEADER, StartupApp, StartupSource, approved_enabled, baseline_ids,
    baseline_status, can_toggle, filter_apps, folder_entry_name, header_text, impact_text,
    publisher_text, signature_text, source_text, toggle_message, undo_done_status, undo_text,
};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "startup";
const EXPECTED_VECTORS: usize = 2;

fn golden_file() -> VectorFile {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("startup golden file");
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

fn bool_field(value: &Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("bool field {key}"))
}

fn names(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("array field {key}"))
        .iter()
        .map(|item| item.as_str().expect("string item").to_owned())
        .collect()
}

fn source_from(name: &str) -> StartupSource {
    match name {
        "RegistryCurrentUser" => StartupSource::RegistryCurrentUser,
        "RegistryLocalMachine" => StartupSource::RegistryLocalMachine,
        "TaskScheduler" => StartupSource::TaskScheduler,
        "StartupFolder" => StartupSource::StartupFolder,
        other => panic!("unknown source {other}"),
    }
}

fn apps_from(input: &Value) -> Vec<StartupApp> {
    input["apps"]
        .as_array()
        .expect("apps")
        .iter()
        .map(|row| {
            let mut app = StartupApp::new(
                text(row, "id").to_owned(),
                text(row, "name").to_owned(),
                format!("C:\\Tools\\{}.exe", text(row, "name")),
                bool_field(row, "isEnabled"),
                source_from(text(row, "source")),
                "HKCU".to_owned(),
                "Location".to_owned(),
                text(row, "name").to_owned(),
            );
            app.is_system = bool_field(row, "isSystem");
            app
        })
        .collect()
}

#[test]
fn startup_rows_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "startup-rows");
    let apps = apps_from(&vector.input);
    let expected = &vector.expected;
    let rows = expected["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), apps.len());
    for (app, row) in apps.iter().zip(rows) {
        assert_eq!(source_text(app.source), text(row, "sourceText"));
        assert_eq!(publisher_text(app), text(row, "publisherText"));
        assert_eq!(signature_text(app), text(row, "signatureText"));
        assert_eq!(impact_text(app), text(row, "impactText"));
        assert_eq!(can_toggle(app), bool_field(row, "canToggle"));
    }
    assert_eq!(
        toggle_message("One", true),
        text(expected, "toggleEnabledMessage")
    );
    assert_eq!(
        toggle_message("Two", false),
        text(expected, "toggleDisabledMessage")
    );
    assert_eq!(undo_text("One"), text(expected, "undoText"));
    assert_eq!(undo_done_status("One"), text(expected, "undoDoneStatus"));
    assert_eq!(baseline_status(), text(expected, "baselineStatus"));
    assert_eq!(
        approved_enabled(Some(0x02)),
        bool_field(expected, "approvedEven")
    );
    assert_eq!(
        approved_enabled(Some(0x03)),
        bool_field(expected, "approvedOdd")
    );
    assert_eq!(
        approved_enabled(None),
        bool_field(expected, "approvedMissing")
    );
    let (enabled_name, enabled) = folder_entry_name("MyApp.lnk").expect("enabled lnk");
    assert_eq!(enabled_name, text(expected, "folderEnabledName"));
    assert_eq!(enabled, bool_field(expected, "folderEnabledIsEnabled"));
    let (disabled_name, disabled) = folder_entry_name("MyApp.lnk.disabled").expect("disabled lnk");
    assert_eq!(disabled_name, text(expected, "folderDisabledName"));
    assert_eq!(disabled, bool_field(expected, "folderDisabledIsEnabled"));
    assert_eq!(
        folder_entry_name("notes.txt").is_some(),
        bool_field(expected, "folderIgnored")
    );
}

#[test]
fn startup_page_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "startup-page");
    let input = &vector.input;
    let expected = &vector.expected;
    let apps = apps_from(input);
    let baseline: Vec<String> = input["baselineIds"]
        .as_array()
        .expect("baseline")
        .iter()
        .map(|item| item.as_str().expect("id").to_owned())
        .collect();

    assert_eq!(FILTERS.to_vec(), names(expected, "filters"));
    let names_of = |filter: &str| -> Vec<String> {
        filter_apps(&apps, Some(filter), Some(&baseline))
            .into_iter()
            .map(|app| app.name)
            .collect()
    };
    assert_eq!(names_of("All"), names(expected, "allNames"));
    assert_eq!(names_of("Enabled"), names(expected, "enabledNames"));
    assert_eq!(names_of("Disabled"), names(expected, "disabledNames"));
    assert_eq!(names_of("New"), names(expected, "newNames"));
    assert_eq!(
        filter_apps(&apps, Some("New"), None).len(),
        usize::try_from(expected["newWithoutBaselineCount"].as_u64().expect("count"))
            .expect("usize")
    );
    let enabled_count = apps.iter().filter(|app| app.is_enabled).count();
    assert_eq!(
        u64::try_from(enabled_count).expect("count"),
        expected["enabledCount"].as_u64().expect("enabled")
    );
    assert_eq!(
        u64::try_from(apps.len()).expect("count"),
        expected["totalCount"].as_u64().expect("total")
    );
    let last_boot = "Last boot 25.0 s · 2026-11-29 08:00";
    assert_eq!(
        header_text(enabled_count, last_boot),
        text(expected, "headerText")
    );
    assert_eq!(INITIAL_HEADER, text(expected, "initialHeaderText"));
    assert_eq!(baseline_ids(&apps), names(expected, "baselineIds"));
    let _ = Path::new("");
}
