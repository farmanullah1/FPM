// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `files-ordering` golden vector exported from the C# oracle (card V10-R3-04).

use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{
    DownloadsFilter, FileItem, LargeFileCategory, LargeFileSort, filter_downloads,
    filter_large_files, parse_iso_utc, sort_large_files,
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

fn category_from_name(name: &str) -> LargeFileCategory {
    match name {
        "All" => LargeFileCategory::All,
        "Video" => LargeFileCategory::Video,
        "Archive" => LargeFileCategory::Archive,
        "Installer" => LargeFileCategory::Installer,
        "DiskImage" => LargeFileCategory::DiskImage,
        "Other" => LargeFileCategory::Other,
        other => panic!("unknown category {other}"),
    }
}

fn sort_from_name(name: &str) -> LargeFileSort {
    match name {
        "Size" => LargeFileSort::Size,
        "Name" => LargeFileSort::Name,
        "Modified" => LargeFileSort::Modified,
        "Location" => LargeFileSort::Location,
        other => panic!("unknown sort {other}"),
    }
}

fn filter_from_name(name: &str) -> DownloadsFilter {
    match name {
        "All" => DownloadsFilter::All,
        "OlderThan30Days" => DownloadsFilter::OlderThan30Days,
        "OlderThan90Days" => DownloadsFilter::OlderThan90Days,
        "OlderThan180Days" => DownloadsFilter::OlderThan180Days,
        "Installers" => DownloadsFilter::Installers,
        "ExtractedArchives" => DownloadsFilter::ExtractedArchives,
        other => panic!("unknown filter {other}"),
    }
}

fn item_from_spec(spec: &Value) -> FileItem {
    FileItem {
        name: spec["name"].as_str().expect("name").to_owned(),
        path: spec["path"].as_str().expect("path").to_owned(),
        size_bytes: spec["sizeBytes"].as_i64().expect("size"),
        last_write_unix: parse_iso_utc(spec["lastWriteUtc"].as_str().expect("time")).expect("time"),
        category: category_from_name(spec["category"].as_str().expect("category")),
        detail_text: spec["detailText"].as_str().expect("detail").to_owned(),
        is_installer: spec["isInstaller"].as_bool().expect("installer"),
        is_extracted: spec["isExtracted"].as_bool().expect("extracted"),
        selected: false,
    }
}

fn names(items: &[FileItem]) -> Vec<String> {
    items.iter().map(|item| item.name.clone()).collect()
}

fn expected_names(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("names")
        .iter()
        .map(|item| item.as_str().expect("name").to_owned())
        .collect()
}

#[test]
fn files_ordering_golden_matches_oracle() {
    let file = vector_file("files-ordering");
    let vector = &file.vectors[0];
    let input = &vector.input;
    let expected = &vector.expected;
    let items: Vec<FileItem> = input["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(item_from_spec)
        .collect();

    for case in input["sorts"].as_array().expect("sorts") {
        let name = case["name"].as_str().expect("name");
        let sort = sort_from_name(case["sort"].as_str().expect("sort"));
        assert_eq!(
            names(&sort_large_files(&items, sort)),
            expected_names(&expected["sorts"][name]),
            "sort {name}"
        );
    }

    for case in input["filters"].as_array().expect("filters") {
        let name = case["name"].as_str().expect("name");
        let filter = filter_from_name(case["filter"].as_str().expect("filter"));
        let now = parse_iso_utc(case["nowUtc"].as_str().expect("now")).expect("now");
        assert_eq!(
            names(&filter_downloads(&items, filter, now)),
            expected_names(&expected["filters"][name]),
            "filter {name}"
        );
    }

    for case in input["largeFilters"].as_array().expect("large filters") {
        let name = case["name"].as_str().expect("name");
        let category = category_from_name(case["category"].as_str().expect("category"));
        let sort = sort_from_name(case["sort"].as_str().expect("sort"));
        assert_eq!(
            names(&filter_large_files(&items, category, sort)),
            expected_names(&expected["largeFilters"][name]),
            "large filter {name}"
        );
    }
}
