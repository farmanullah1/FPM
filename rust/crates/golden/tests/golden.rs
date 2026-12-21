// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared golden vectors: at least one component must be exported, and bad files must be refused.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use fpm_golden::{GoldenError, SCHEMA_VERSION, load_golden_dir};

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fpm-golden-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&directory).expect("temp dir");
        Self(directory)
    }

    fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("component dir");
        fs::write(&path, text).expect("written");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

#[test]
fn exported_hosts_file_content_vectors_load() {
    let files = load_golden_dir(golden_root()).expect("golden vectors load");
    assert!(!files.is_empty(), "at least one component must be exported");

    let hosts = files
        .iter()
        .find(|file| file.component == "fpm-core" && file.behaviour == "hosts-file-content")
        .expect("fpm-core/hosts-file-content.json must exist");
    assert_eq!(hosts.vectors.len(), 7);
    assert!(
        hosts
            .vectors
            .iter()
            .all(|vector| vector.schema == SCHEMA_VERSION
                && vector.source.starts_with("HostsFileContentTests.")
                && vector.input.is_object()
                && vector.expected.is_object())
    );
    assert!(
        hosts
            .vectors
            .iter()
            .any(|vector| vector.name == "apply-block-adds-markers-and-domains")
    );
}

#[test]
fn unknown_fields_schema_errors_and_long_files_are_refused() {
    let rejected = [
        (
            "unknown.json",
            "[{\"schema\":1,\"name\":\"case-one\",\"input\":{},\"expected\":{},\"source\":\"T.M\",\"extra\":1}]\n",
            "unknown field",
        ),
        (
            "schema.json",
            "[{\"schema\":2,\"name\":\"case-one\",\"input\":{},\"expected\":{},\"source\":\"T.M\"}]\n",
            "schema 2",
        ),
        (
            "input.json",
            "[{\"schema\":1,\"name\":\"case-one\",\"input\":[],\"expected\":{},\"source\":\"T.M\"}]\n",
            "input must be a JSON object",
        ),
        (
            "source.json",
            "[{\"schema\":1,\"name\":\"case-one\",\"input\":{},\"expected\":{},\"source\":\" \"}]\n",
            "empty source",
        ),
    ];

    for (file_name, text, expected_reason) in rejected {
        let directory = TempDir::new();
        directory.write(&format!("fpm-core/{file_name}"), text);
        let error = load_golden_dir(&directory.0).expect_err("bad vector must fail");
        assert!(
            matches!(error, GoldenError::Invalid { .. }),
            "{file_name} should be Invalid"
        );
        assert!(
            error.to_string().contains(expected_reason),
            "{file_name}: {error}"
        );
    }

    let directory = TempDir::new();
    let long_file = format!("{}[]\n", "\n".repeat(399));
    directory.write("fpm-core/long.json", &long_file);
    let error = load_golden_dir(&directory.0).expect_err("400-line file must fail");
    assert!(error.to_string().contains("400 or more lines"));
}
