// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays `fpm-helper/helper-hosts-backup.json` exported from the C# oracle (card V10-R4-04).

use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_helper::hosts::{DEFAULT_KEEP, SEARCH_PATTERN, is_backup_name, select_obsolete};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn vector_file(behaviour: &str) -> VectorFile {
    let files = load_golden_dir(golden_root()).expect("golden load");
    files
        .into_iter()
        .find(|file| file.component == "fpm-helper" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden file {behaviour}"))
}

fn string_array(value: &serde_json::Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} array"))
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

#[test]
fn helper_hosts_backup_golden_matches_oracle() {
    let file = vector_file("helper-hosts-backup");
    let expected = &file.vectors[0].expected;
    assert_eq!(DEFAULT_KEEP, 20);
    assert_eq!(
        expected["defaultKeep"].as_u64().expect("defaultKeep"),
        DEFAULT_KEEP as u64
    );
    assert_eq!(SEARCH_PATTERN, "hosts-*.hosts");
    assert_eq!(
        expected["searchPattern"].as_str().expect("searchPattern"),
        SEARCH_PATTERN
    );

    for case in expected["nameCases"].as_array().expect("nameCases") {
        let file_name = case["fileName"].as_str().expect("fileName");
        let wanted = case["expected"].as_bool().expect("expected");
        assert_eq!(is_backup_name(file_name), wanted, "name case {file_name:?}");
    }

    for case in expected["selectCases"].as_array().expect("selectCases") {
        let name = case["name"].as_str().expect("name");
        let paths = string_array(case, "paths");
        let keep = usize::try_from(case["keep"].as_u64().expect("keep")).expect("keep fit");
        let wanted = string_array(case, "expected");
        assert_eq!(select_obsolete(&paths, keep), wanted, "select case {name}");
    }
}
