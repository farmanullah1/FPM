// SPDX-License-Identifier: GPL-3.0-or-later
//! The V9-74 rules applied to the sidecar's own file: upgrade version 0, never overwrite a newer
//! FPM's queue, keep a corrupt file beside the new one instead of wiping it.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use fpm_dl_ipc::{DownloadItem, DownloadKind, DownloadState};
use fpm_dl_store::{SCHEMA_VERSION, Store, StoreNotice};

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fpm-store-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&directory).expect("temp dir");
        Self(directory)
    }

    fn state(&self) -> PathBuf {
        self.0.join("downloads").join("state.json")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn item(id: &str) -> DownloadItem {
    DownloadItem {
        id: id.to_owned(),
        url: format!("https://example.invalid/{id}.bin"),
        dir: "C:\\Downloads".to_owned(),
        name: None,
        kind: DownloadKind::Http,
        state: DownloadState::Queued,
        received: 0,
        total: Some(1024),
    }
}

#[test]
fn a_file_that_does_not_exist_is_an_empty_queue_with_nothing_to_report() {
    let dir = TempDir::new();
    let store = Store::open(dir.state());

    assert_eq!(store.items().len(), 0);
    assert_eq!(store.notice(), None);
    assert!(store.writable());
}

#[test]
fn a_saved_queue_reads_back_unchanged() {
    let dir = TempDir::new();
    let mut store = Store::open(dir.state());
    store.replace_items(vec![item("d1"), item("d2")]);
    store.save().expect("saved");

    let reopened = Store::open(dir.state());

    assert_eq!(reopened.items(), store.items());
    assert_eq!(reopened.notice(), None);
    assert!(reopened.writable());
}

#[test]
fn saving_creates_the_folder_and_leaves_no_temporary_file() {
    let dir = TempDir::new();
    let path = dir.state();
    let mut store = Store::open(&path);
    store.replace_items(vec![item("d1")]);
    store.save().expect("saved");

    assert!(path.exists());
    assert!(!path.with_extension("json.tmp").exists());
}

#[test]
fn the_written_file_carries_its_version() {
    let dir = TempDir::new();
    let path = dir.state();
    let mut store = Store::open(&path);
    store.replace_items(vec![item("d1")]);
    store.save().expect("saved");

    let text = std::fs::read_to_string(&path).expect("readable");

    assert!(
        text.contains(&format!("\"schemaVersion\": {SCHEMA_VERSION}")),
        "{text}"
    );
}

#[test]
fn a_bare_array_from_before_versioning_is_upgraded() {
    let dir = TempDir::new();
    let path = dir.state();
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(
        &path,
        serde_json::to_vec(&vec![item("old-1"), item("old-2")]).expect("serialisable"),
    )
    .expect("written");

    let mut store = Store::open(&path);

    assert_eq!(store.items().len(), 2);
    assert_eq!(store.notice(), Some(StoreNotice::MigratedFromVersionZero));
    assert!(store.writable());

    store.replace_items(store.items().to_vec());
    store.save().expect("saved with a version");
    assert_eq!(Store::open(&path).notice(), None);
}

#[test]
fn an_object_with_version_zero_is_treated_the_same_way() {
    let dir = TempDir::new();
    let path = dir.state();
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(
        &path,
        "{\"schemaVersion\":0,\"items\":[{\"id\":\"a\",\"url\":\"https://example.invalid/a\",\"dir\":\"C:\\\\D\",\"kind\":\"http\",\"state\":\"queued\",\"received\":0}]}",
    )
    .expect("written");

    let store = Store::open(&path);

    assert_eq!(store.items().len(), 1);
    assert_eq!(store.notice(), Some(StoreNotice::MigratedFromVersionZero));
}

#[test]
fn a_queue_from_a_newer_fpm_is_read_but_never_overwritten() {
    let dir = TempDir::new();
    let path = dir.state();
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    let original = format!(
        "{{\"schemaVersion\":{},\"items\":[{{\"id\":\"future\",\"url\":\"https://example.invalid/f\",\"dir\":\"C:\\\\D\",\"kind\":\"http\",\"state\":\"running\",\"received\":5}}],\"segmentMap\":[1,2]}}",
        SCHEMA_VERSION + 1
    );
    std::fs::write(&path, &original).expect("written");

    let mut store = Store::open(&path);

    assert_eq!(
        store.notice(),
        Some(StoreNotice::NewerFile(SCHEMA_VERSION + 1))
    );
    assert!(!store.writable());
    assert_eq!(
        store.items().len(),
        1,
        "the queue is still shown to the user"
    );

    store.replace_items(Vec::new());
    let error = store.save().expect_err("refused");

    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert_eq!(
        std::fs::read_to_string(&path).expect("readable"),
        original,
        "the newer file's bytes must be untouched"
    );
}

#[test]
fn a_corrupt_file_is_kept_beside_the_new_one() {
    let dir = TempDir::new();
    let path = dir.state();
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(&path, b"{ this is not json").expect("written");

    let mut store = Store::open(&path);

    assert_eq!(store.notice(), Some(StoreNotice::Corrupt));
    assert_eq!(store.items().len(), 0);
    assert!(
        store.writable(),
        "a corrupt file does not make the store read-only"
    );

    let backup = path.with_extension("corrupt.bak");
    assert_eq!(
        std::fs::read(&backup).expect("backup written"),
        b"{ this is not json"
    );

    store.replace_items(vec![item("d1")]);
    store.save().expect("saved over the corrupt file");
    assert_eq!(Store::open(&path).items().len(), 1);
}

#[test]
fn an_object_without_items_is_corrupt_rather_than_empty() {
    let dir = TempDir::new();
    let path = dir.state();
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(&path, format!("{{\"schemaVersion\":{SCHEMA_VERSION}}}")).expect("written");

    let store = Store::open(&path);

    assert_eq!(store.notice(), Some(StoreNotice::Corrupt));
    assert!(path.with_extension("corrupt.bak").exists());
}

#[test]
fn an_unknown_property_in_an_item_is_ignored() {
    let dir = TempDir::new();
    let path = dir.state();
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(
        &path,
        format!(
            "{{\"schemaVersion\":{SCHEMA_VERSION},\"items\":[{{\"id\":\"a\",\"url\":\"https://example.invalid/a\",\"dir\":\"C:\\\\D\",\"kind\":\"http\",\"state\":\"queued\",\"received\":0,\"segmentCount\":4}}]}}"
        ),
    )
    .expect("written");

    let store = Store::open(&path);

    assert_eq!(store.items().len(), 1);
    assert_eq!(store.notice(), None);
}
