// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `files-rules` golden vector exported from the C# oracle (card V10-R3-04).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{
    DuplicateGroup, DuplicateKeepRule, FileItem, LargeFileCategory, classify_large_file,
    downloads_detail, downloads_summary, duplicate_review_lines, duplicates_summary,
    file_review_lines, has_extracted_sibling, large_detail, large_summary, large_threshold_text,
    parse_iso_utc, recycle_button_text, recycle_status, review_headline, select_keep_path,
    selection_summary,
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

fn keep_rule_from_name(name: &str) -> DuplicateKeepRule {
    match name {
        "Oldest" => DuplicateKeepRule::Oldest,
        "Newest" => DuplicateKeepRule::Newest,
        "InFolder" => DuplicateKeepRule::InFolder,
        other => panic!("unknown keep rule {other}"),
    }
}

fn expected_names(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("names")
        .iter()
        .map(|item| item.as_str().expect("name").to_owned())
        .collect()
}

fn group_from_input(group: &Value) -> DuplicateGroup {
    DuplicateGroup {
        file_size: group["fileSize"].as_i64().expect("fileSize"),
        paths: group["paths"]
            .as_array()
            .expect("paths")
            .iter()
            .map(|path| path.as_str().expect("path").to_owned())
            .collect(),
        keep_path: group["keepPath"].as_str().expect("keepPath").to_owned(),
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn files_rules_golden_matches_oracle() {
    let file = vector_file("files-rules");
    let vector = &file.vectors[0];
    let input = &vector.input;
    let expected = &vector.expected;

    for path in input["classify"].as_array().expect("classify") {
        let path = path.as_str().expect("path");
        assert_eq!(
            format!("{:?}", classify_large_file(path)),
            expected["classify"][path].as_str().expect("category"),
            "classify {path}"
        );
    }

    let extracted_cases = input["extracted"].as_array().expect("extracted");
    let extracted_expected = expected["extracted"]
        .as_array()
        .expect("extracted expected");
    for (case, want) in extracted_cases.iter().zip(extracted_expected) {
        let directories: HashSet<String> = case["directories"]
            .as_array()
            .expect("directories")
            .iter()
            .map(|dir| dir.as_str().expect("dir").to_ascii_lowercase())
            .collect();
        let path = case["path"].as_str().expect("path");
        let exists = |dir: &str| directories.contains(&dir.to_ascii_lowercase());
        assert_eq!(
            has_extracted_sibling(path, &exists),
            want.as_bool().expect("bool"),
            "extracted {path}"
        );
    }

    let keep = &input["keepRule"];
    let group = group_from_input(&keep["group"]);
    let mut last_writes: HashMap<String, i64> = HashMap::new();
    for (path, time) in keep["lastWrites"].as_object().expect("lastWrites") {
        let secs = parse_iso_utc(time.as_str().expect("time")).expect("time");
        last_writes.insert(path.to_ascii_lowercase(), secs);
    }
    for case in keep["cases"].as_array().expect("keep cases") {
        let name = case["name"].as_str().expect("name");
        let rule = keep_rule_from_name(case["rule"].as_str().expect("rule"));
        let folder = case["preferredFolder"].as_str();
        let with_clock = case["withClock"].as_bool().expect("withClock");
        let stamp = |path: &str| {
            last_writes
                .get(&path.to_ascii_lowercase())
                .copied()
                .unwrap_or(i64::MAX)
        };
        let active = if name == "emptyGroup" {
            DuplicateGroup {
                file_size: 10,
                paths: Vec::new(),
                keep_path: "X".to_owned(),
            }
        } else {
            group.clone()
        };
        let chosen = if with_clock {
            select_keep_path(&active, rule, folder, Some(&stamp))
        } else {
            select_keep_path(&active, rule, folder, None)
        };
        assert_eq!(
            chosen,
            expected["keepRules"][name].as_str().expect("keep path"),
            "keep {name}"
        );
    }

    let want_group = &expected["duplicateGroup"];
    assert_eq!(
        group.waste_bytes(),
        want_group["wasteBytes"].as_i64().expect("waste")
    );
    assert_eq!(
        group.size_text(),
        want_group["sizeText"].as_str().expect("size")
    );
    assert_eq!(
        group.waste_text(),
        want_group["wasteText"].as_str().expect("waste text")
    );
    assert_eq!(
        group.count_text(),
        want_group["countText"].as_str().expect("count")
    );
    assert_eq!(
        group.display_name(),
        want_group["displayName"].as_str().expect("display")
    );
    assert_eq!(
        group.keep_text(),
        want_group["keepText"].as_str().expect("keep")
    );
    assert_eq!(
        group.extra_paths(),
        expected_names(&want_group["extraPaths"])
    );

    let want_summaries = &expected["summaries"];
    let small = large_threshold_text(10 * 1024 * 1024);
    let standard = large_threshold_text(100 * 1024 * 1024);
    let large_limit = large_threshold_text(500 * 1024 * 1024);
    let one_gib = large_threshold_text(1024 * 1024 * 1024);
    assert_eq!(small, want_summaries["threshold10Mb"].as_str().expect("10"));
    assert_eq!(
        standard,
        want_summaries["threshold100Mb"].as_str().expect("100")
    );
    assert_eq!(
        large_limit,
        want_summaries["threshold500Mb"].as_str().expect("500")
    );
    assert_eq!(
        one_gib,
        want_summaries["threshold1Gb"].as_str().expect("1g")
    );
    assert_eq!(
        downloads_summary(0, 0),
        want_summaries["downloadsEmpty"]
            .as_str()
            .expect("downloads empty")
    );
    assert_eq!(
        downloads_summary(3, 5_242_880),
        want_summaries["downloadsThree"]
            .as_str()
            .expect("downloads three")
    );
    assert_eq!(
        large_summary(0, 0, &standard),
        want_summaries["largeEmpty"].as_str().expect("large empty")
    );
    assert_eq!(
        large_summary(2, 3_145_728, &standard),
        want_summaries["largeTwo"].as_str().expect("large two")
    );
    assert_eq!(
        duplicates_summary(0, 0),
        want_summaries["duplicatesEmpty"]
            .as_str()
            .expect("duplicates empty")
    );
    assert_eq!(
        duplicates_summary(2, 4_194_304),
        want_summaries["duplicatesTwo"]
            .as_str()
            .expect("duplicates two")
    );
    assert_eq!(
        selection_summary(0, 0),
        want_summaries["selectionEmpty"]
            .as_str()
            .expect("selection empty")
    );
    assert_eq!(
        selection_summary(2, 3_145_728),
        want_summaries["selectionTwo"]
            .as_str()
            .expect("selection two")
    );
    assert_eq!(
        recycle_button_text(0, 0),
        want_summaries["recycleZero"]
            .as_str()
            .expect("recycle zero")
    );
    assert_eq!(
        recycle_button_text(2, 2_097_152),
        want_summaries["recycleTwo"].as_str().expect("recycle two")
    );
    assert_eq!(
        review_headline(2, 3_145_728),
        want_summaries["reviewHeadline"].as_str().expect("headline")
    );
    assert_eq!(
        duplicate_review_lines(&[&group]),
        vec![
            want_summaries["reviewDuplicateLine"]
                .as_str()
                .expect("dup line")
                .to_owned()
        ]
    );
    assert_eq!(
        recycle_status(2, 2_097_152, 0),
        want_summaries["recycleStatusClean"]
            .as_str()
            .expect("clean")
    );
    assert_eq!(
        recycle_status(1, 1_048_576, 1),
        want_summaries["recycleStatusSkipped"]
            .as_str()
            .expect("skipped")
    );

    let beta = FileItem {
        name: "Beta.iso".to_owned(),
        path: r"D:\Images\Beta.iso".to_owned(),
        size_bytes: 100,
        last_write_unix: parse_iso_utc(input["timestampUtc"].as_str().expect("timestamp"))
            .expect("timestamp"),
        category: LargeFileCategory::DiskImage,
        detail_text: "Disk image".to_owned(),
        is_installer: false,
        is_extracted: false,
        selected: false,
    };
    let file_line = file_review_lines(std::slice::from_ref(&beta));
    assert_eq!(
        file_line,
        vec![
            want_summaries["reviewFileLine"]
                .as_str()
                .expect("file line")
                .to_owned()
        ]
    );
    let want_details = &expected["details"];
    assert_eq!(
        beta.modified_text(),
        want_details["modifiedText"].as_str().expect("modified")
    );
    assert_eq!(
        beta.automation_name(),
        want_details["automationName"].as_str().expect("automation")
    );
    assert_eq!(
        beta.location_text(),
        want_details["locationText"].as_str().expect("location")
    );
    assert_eq!(
        downloads_detail(beta.last_write_unix, false),
        want_details["downloadsPlain"]
            .as_str()
            .expect("downloads plain")
    );
    assert_eq!(
        downloads_detail(beta.last_write_unix, true),
        want_details["downloadsExtracted"]
            .as_str()
            .expect("downloads extracted")
    );
    assert_eq!(
        large_detail(&beta.location_text(), beta.last_write_unix),
        want_details["largeDetail"].as_str().expect("large detail")
    );
}
