// SPDX-License-Identifier: GPL-3.0-or-later
//! Card V10-R0-09: the one-way import copies v1 data and never changes the v1 folder.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use fpm_alpha::{
    ALPHA_APP_ID, ALPHA_DATA_FOLDER_NAME, ALPHA_INSTALL_FOLDER, ImportError, STABLE_APP_ID,
    STABLE_DATA_FOLDER_NAME, alpha_data_dir, import_v1_data, stable_data_dir,
};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, bytes).expect("write file");
}

fn sha256_file(path: &Path) -> [u8; 32] {
    let mut file = fs::File::open(path).expect("open file");
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 8192];
    loop {
        let read = file.read(&mut buffer).expect("read file");
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    hasher.finalize().into()
}

/// SHA-256 of every regular file under `root`, keyed by its forward-slash relative path.
fn hash_tree(root: &Path) -> BTreeMap<String, [u8; 32]> {
    let mut hashes = BTreeMap::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(relative) = stack.pop() {
        for entry in fs::read_dir(root.join(&relative)).expect("read dir") {
            let entry = entry.expect("dir entry");
            let child = relative.join(entry.file_name());
            let file_type = entry.file_type().expect("file type");
            if file_type.is_dir() {
                stack.push(child);
            } else if file_type.is_file() {
                let key = child
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                hashes.insert(key, sha256_file(&entry.path()));
            }
        }
    }
    hashes
}

fn v1_fixture(root: &Path) -> BTreeMap<String, [u8; 32]> {
    write(
        &root.join("settings.json"),
        br#"{"schema":1,"theme":"dark","features":{"debloat":false}}"#,
    );
    write(
        &root.join("quarantine").join("index.json"),
        br#"{"entries":[{"id":"q1","path":"C:/temp/a.tmp"}]}"#,
    );
    write(
        &root.join("debloat").join("journal").join("2026-12-01.json"),
        br#"{"actions":[{"id":"t1","applied":true}]}"#,
    );
    write(
        &root.join("rules").join("overrides.json"),
        br#"{"rules":[]}"#,
    );
    write(&root.join("logs").join("app.log"), b"startup ok\n");
    fs::create_dir_all(root.join("empty-folder")).expect("empty dir");
    hash_tree(root)
}

#[test]
fn import_copies_v1_data_and_leaves_v1_hashes_unchanged() {
    let temp = TempDir::new().expect("temp dir");
    let v1 = temp.path().join("v1");
    let alpha = temp.path().join("alpha");
    let before = v1_fixture(&v1);

    let report = import_v1_data(&v1, &alpha).expect("import");
    let expected_bytes: u64 = before
        .keys()
        .map(|key| fs::metadata(v1.join(key)).expect("metadata").len())
        .sum();
    assert_eq!(report.files_copied, 5);
    assert_eq!(report.bytes_copied, expected_bytes);
    assert_eq!(report.links_skipped, 0);
    assert!(alpha.join("empty-folder").is_dir());

    let after = hash_tree(&v1);
    assert_eq!(before, after, "v1 data hashes must not change");
    assert_eq!(hash_tree(&alpha), before, "alpha must hold an exact copy");
}

#[test]
fn refuses_missing_v1_folder() {
    let temp = TempDir::new().expect("temp dir");
    let v1 = temp.path().join("missing");
    let alpha = temp.path().join("alpha");
    let error = import_v1_data(&v1, &alpha).expect_err("must refuse");
    assert!(matches!(error, ImportError::MissingSource(path) if path == v1));
    assert!(!alpha.exists());
}

#[test]
fn refuses_overlapping_folders() {
    let temp = TempDir::new().expect("temp dir");
    let v1 = temp.path().join("v1");
    let before = v1_fixture(&v1);

    let same = import_v1_data(&v1, &v1).expect_err("same folder");
    assert!(matches!(same, ImportError::OverlappingPaths { .. }));

    let inside_v1 = import_v1_data(&v1, &v1.join("nested-alpha")).expect_err("inside v1");
    assert!(matches!(inside_v1, ImportError::OverlappingPaths { .. }));
    assert!(!v1.join("nested-alpha").exists());

    let parent = import_v1_data(&v1, temp.path()).expect_err("parent of v1");
    assert!(matches!(parent, ImportError::OverlappingPaths { .. }));

    assert_eq!(hash_tree(&v1), before, "v1 data hashes must not change");
}

#[test]
fn refuses_non_empty_alpha_folder_and_keeps_existing_data() {
    let temp = TempDir::new().expect("temp dir");
    let v1 = temp.path().join("v1");
    let alpha = temp.path().join("alpha");
    let before = v1_fixture(&v1);
    write(&alpha.join("settings.json"), b"keep-alpha");

    let error = import_v1_data(&v1, &alpha).expect_err("must refuse");
    assert!(matches!(error, ImportError::DestinationNotEmpty(path) if path == alpha));
    assert_eq!(
        fs::read(alpha.join("settings.json")).expect("read alpha"),
        b"keep-alpha"
    );
    assert_eq!(hash_tree(&v1), before, "v1 data hashes must not change");
}

#[test]
fn accepts_empty_alpha_folder() {
    let temp = TempDir::new().expect("temp dir");
    let v1 = temp.path().join("v1");
    let alpha = temp.path().join("alpha");
    let before = v1_fixture(&v1);
    fs::create_dir_all(&alpha).expect("empty alpha");

    let report = import_v1_data(&v1, &alpha).expect("import into empty folder");
    assert_eq!(report.files_copied, 5);
    assert_eq!(hash_tree(&v1), before);
    assert_eq!(hash_tree(&alpha), before);
}

#[test]
fn alpha_identity_is_distinct_from_stable() {
    assert_ne!(ALPHA_APP_ID, STABLE_APP_ID);
    assert_eq!(ALPHA_INSTALL_FOLDER, "FPM Alpha");
    assert_eq!(STABLE_DATA_FOLDER_NAME, "FPM");
    assert_eq!(ALPHA_DATA_FOLDER_NAME, "FPM Alpha");
    let local = Path::new("C:/Users/example/AppData/Local");
    assert_ne!(alpha_data_dir(local), stable_data_dir(local));
    assert_eq!(stable_data_dir(local), local.join("FPM"));
    assert_eq!(alpha_data_dir(local), local.join("FPM Alpha"));
}
