// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `storage-map` golden vectors exported from the C# oracle (card V10-R3-04).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{
    INITIAL_EMPTY_TEXT, INITIAL_SUMMARY_TEXT, StorageFolderItem, StorageMapState, classify_folder,
};
use serde_json::Value;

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
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden file {behaviour}"))
}

fn names(items: &[StorageFolderItem]) -> Vec<String> {
    items.iter().map(|item| item.name.clone()).collect()
}

fn expected_names(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .expect(key)
        .iter()
        .map(|item| item.as_str().expect("name").to_owned())
        .collect()
}

#[test]
#[allow(clippy::too_many_lines)]
fn storage_map_golden_matches_oracle() {
    let file = vector_file("storage-map");
    let vector = &file.vectors[0];
    let input = &vector.input;
    let expected = &vector.expected;

    let mut responses: HashMap<String, Vec<StorageFolderItem>> = HashMap::new();
    for (root, items) in input["responses"].as_object().expect("responses") {
        let list: Vec<StorageFolderItem> = items
            .as_array()
            .expect("items")
            .iter()
            .map(|item| StorageFolderItem {
                name: item["name"].as_str().expect("name").to_owned(),
                full_path: item["fullPath"].as_str().expect("path").to_owned(),
                bytes: item["bytes"].as_i64().expect("bytes"),
                formatted_size: fpm_core::format_bytes(item["bytes"].as_i64().expect("bytes")),
                category: item["category"].as_str().expect("category").to_owned(),
                percent_of_drive: item["percentOfDrive"].as_f64().expect("percent"),
            })
            .collect();
        responses.insert(root.to_ascii_lowercase(), list);
    }
    let fail_roots: HashSet<String> = input["failRoots"]
        .as_array()
        .expect("failRoots")
        .iter()
        .map(|root| root.as_str().expect("root").to_ascii_lowercase())
        .collect();

    let measure = |root: &str| -> Result<Vec<StorageFolderItem>, String> {
        let key = root.to_ascii_lowercase();
        if fail_roots.contains(&key) {
            return Err("boom".to_owned());
        }
        Ok(responses.get(&key).cloned().unwrap_or_default())
    };

    let start = input["startPath"].as_str().expect("startPath");
    let mut state = StorageMapState::new(Some(start));
    let snapshots = expected["snapshots"].as_array().expect("snapshots");
    let steps = input["steps"].as_array().expect("steps");
    assert_eq!(snapshots.len(), steps.len(), "snapshot count");

    for (step, want) in steps.iter().zip(snapshots) {
        match step["action"].as_str().expect("action") {
            "scan" => state.scan_with(&measure),
            "query" => state.set_query(step["value"].as_str().unwrap_or_default()),
            "drillDown" => {
                let path = step["path"].as_str().expect("path");
                let item = state
                    .folders()
                    .iter()
                    .find(|folder| folder.full_path.eq_ignore_ascii_case(path))
                    .expect("drill target")
                    .clone();
                state.drill_down_with(&item, &measure);
            }
            "goUp" => state.go_up_with(&measure),
            other => panic!("unknown action {other}"),
        }

        assert_eq!(
            state.current_path(),
            want["currentPath"].as_str().expect("currentPath"),
            "currentPath"
        );
        assert_eq!(
            state.parent_path(),
            want["parentPath"].as_str().expect("parentPath"),
            "parentPath"
        );
        assert_eq!(
            state.can_go_up(),
            want["canGoUp"].as_bool().expect("canGoUp"),
            "canGoUp"
        );
        assert_eq!(
            state.query(),
            want["query"].as_str().expect("query"),
            "query"
        );
        assert_eq!(
            names(state.folders()),
            expected_names(want, "folders"),
            "folders"
        );
        assert_eq!(
            names(state.visible_folders()),
            expected_names(want, "visible"),
            "visible"
        );
        assert_eq!(
            state.summary_text(),
            want["summaryText"].as_str().expect("summaryText"),
            "summaryText"
        );
        assert_eq!(
            state.status_message(),
            want["statusMessage"].as_str().expect("statusMessage"),
            "statusMessage"
        );
        assert_eq!(
            state.empty_text(),
            want["emptyText"].as_str().expect("emptyText"),
            "emptyText"
        );
        assert_eq!(
            state.has_folders(),
            want["hasFolders"].as_bool().expect("hasFolders"),
            "hasFolders"
        );
    }
}

#[test]
fn storage_map_texts_golden_matches_oracle() {
    let file = vector_file("storage-map-texts");
    let expected = &file.vectors[0].expected;
    assert_eq!(
        INITIAL_EMPTY_TEXT,
        expected["initialEmptyText"].as_str().expect("empty")
    );
    assert_eq!(
        INITIAL_SUMMARY_TEXT,
        expected["initialSummaryText"].as_str().expect("summary")
    );
    assert_eq!(
        fpm_system::TREEMAP_INITIAL,
        expected["treemapInitial"]
            .as_str()
            .expect("treemap initial")
    );
    assert_eq!(
        fpm_system::TREEMAP_MEASURING,
        expected["treemapMeasuring"]
            .as_str()
            .expect("treemap measuring")
    );
    assert_eq!(
        fpm_system::TREEMAP_EMPTY,
        expected["treemapEmpty"].as_str().expect("treemap empty")
    );
    assert_eq!(
        fpm_system::TREEMAP_FAILED,
        expected["treemapFailed"].as_str().expect("treemap failed")
    );
    assert_eq!(
        fpm_system::TREEMAP_UNAVAILABLE,
        expected["treemapUnavailable"]
            .as_str()
            .expect("treemap unavailable")
    );
    assert_eq!(
        fpm_system::treemap_measured(2),
        expected["treemapMeasured2"]
            .as_str()
            .expect("treemap measured")
    );
    assert_eq!(
        fpm_system::HEALTH_READING,
        expected["healthReading"].as_str().expect("health reading")
    );
    assert_eq!(
        fpm_system::HEALTH_NONE,
        expected["healthNone"].as_str().expect("health none")
    );
    assert_eq!(
        fpm_system::HEALTH_FAILED,
        expected["healthFailed"].as_str().expect("health failed")
    );
    assert_eq!(
        fpm_system::HEALTH_UNAVAILABLE,
        expected["healthUnavailable"]
            .as_str()
            .expect("health unavailable")
    );
    assert_eq!(
        fpm_system::health_reported(2),
        expected["healthReported2"]
            .as_str()
            .expect("health reported")
    );
    for (name, category) in expected["systemCategories"]
        .as_object()
        .expect("categories")
    {
        assert_eq!(
            classify_folder(name),
            category.as_str().expect("category"),
            "{name}"
        );
    }
}
