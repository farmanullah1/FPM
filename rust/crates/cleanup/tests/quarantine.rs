// SPDX-License-Identifier: GPL-3.0-or-later
//! Real temp-directory tests for `QuarantineService` (card V10-R2-04), mirroring the C#
//! `QuarantineServiceTests` facts.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use fpm_cleanup::{QuarantineRefusalKind, QuarantineService};
use tempfile::TempDir;

struct Workspace {
    _dir: TempDir,
    root: PathBuf,
    quarantine: PathBuf,
}

impl Workspace {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path().to_path_buf();
        let quarantine = root.join("quarantine");
        Self {
            _dir: dir,
            root,
            quarantine,
        }
    }

    fn create_file(&self, name: &str, content: &str) -> PathBuf {
        let path = self.root.join("files").join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(&path, content).expect("write");
        path
    }

    fn manifest(&self) -> PathBuf {
        self.quarantine.join("manifest.json")
    }

    fn stored(&self, stored_path: &str) -> PathBuf {
        self.quarantine
            .join(stored_path.replace('\\', std::path::MAIN_SEPARATOR_STR))
    }

    fn service(&self) -> QuarantineService {
        QuarantineService::with_root(self.quarantine.clone())
    }
}

fn quarantine_single(service: &QuarantineService, path: &Path) -> fpm_cleanup::QuarantineEntry {
    let result = service.quarantine_files(
        &[path.to_string_lossy().into_owned()],
        "rule.dev.npm",
        "npm cache",
    );
    assert_eq!(result.len(), 1);
    result[0].entry.clone().expect("quarantined entry")
}

#[test]
fn quarantine_moves_the_file_and_records_it_in_the_manifest() {
    let workspace = Workspace::new();
    let source = workspace.create_file("cache.bin", "payload");
    let service = workspace.service();
    let entry = quarantine_single(&service, &source);

    assert!(!source.exists());
    let stored = workspace.stored(&entry.stored_path);
    assert!(stored.exists());
    assert_eq!(fs::read_to_string(&stored).expect("stored text"), "payload");
    assert_eq!(entry.name(), "cache.bin");
    assert_eq!(entry.bytes, fs::metadata(&stored).expect("metadata").len());
    assert_eq!(entry.sha256.len(), 64);
    assert_eq!(entry.sha256, entry.sha256.to_uppercase());

    let reloaded = workspace.service().get_entries();
    assert_eq!(reloaded.len(), 1);
    assert_eq!(reloaded[0].id, entry.id);
    assert_eq!(reloaded[0].original_path, entry.original_path);
}

#[test]
fn restore_puts_the_file_back_and_drops_the_entry() {
    let workspace = Workspace::new();
    let source = workspace.create_file("cache.bin", "payload");
    let service = workspace.service();
    let entry = quarantine_single(&service, &source);

    let result = service.restore(&entry.id);

    assert!(result.success, "{}", result.message);
    assert_eq!(
        fs::read_to_string(&source).expect("restored text"),
        "payload"
    );
    assert_eq!(service.get_entries().len(), 0);
    assert!(!workspace.stored(&entry.stored_path).exists());
}

#[test]
fn delete_then_undo_round_trip_restores_bytes_and_timestamps() {
    let workspace = Workspace::new();
    let source = workspace.create_file("old.tmp", "0123456789abcdef");
    let modified = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    fs::OpenOptions::new()
        .write(true)
        .open(&source)
        .expect("open")
        .set_modified(modified)
        .expect("set mtime");
    let original_modified = fs::metadata(&source)
        .expect("metadata")
        .modified()
        .expect("mtime");

    let service = workspace.service();
    let entry = quarantine_single(&service, &source);
    let result = service.restore(&entry.id);

    assert!(result.success, "{}", result.message);
    assert_eq!(fs::read(&source).expect("bytes"), b"0123456789abcdef");
    assert_eq!(fs::metadata(&source).expect("metadata").len(), entry.bytes);
    let restored_modified = fs::metadata(&source)
        .expect("metadata")
        .modified()
        .expect("mtime");
    assert_eq!(restored_modified, original_modified);
}

#[test]
fn restore_refuses_when_the_original_path_is_occupied() {
    let workspace = Workspace::new();
    let source = workspace.create_file("cache.bin", "old");
    let service = workspace.service();
    let entry = quarantine_single(&service, &source);
    fs::write(&source, "new").expect("occupy");

    let result = service.restore(&entry.id);

    assert!(!result.success);
    assert_eq!(fs::read_to_string(&source).expect("text"), "new");
    assert_eq!(
        fs::read_to_string(workspace.stored(&entry.stored_path)).expect("stored"),
        "old"
    );
    assert_eq!(service.get_entries().len(), 1);
}

#[test]
fn restore_refuses_a_manifest_entry_that_points_outside_the_quarantine() {
    let workspace = Workspace::new();
    let outside = workspace.create_file("outside.bin", "secret");
    fs::create_dir_all(&workspace.quarantine).expect("quarantine folder");
    fs::write(
        workspace.manifest(),
        r#"[{"Id":"tampered","OriginalPath":"C:\\temp\\missing.bin","StoredPath":"files\\..\\..\\outside.bin","QuarantinedUtc":"2026-01-01T00:00:00Z","Sha256":"","Bytes":6,"RuleId":"rule","Reason":"reason"}]"#,
    )
    .expect("manifest");

    let service = workspace.service();
    let result = service.restore("tampered");

    assert!(!result.success);
    assert!(outside.exists());
    assert_eq!(service.get_entries().len(), 1);
}

#[test]
fn quarantine_refuses_databases_and_credentials() {
    let workspace = Workspace::new();
    let database = workspace.create_file("state.db", "sqlite");
    let credentials = workspace.create_file("Login Data", "passwords");
    let service = workspace.service();

    let results = service.quarantine_files(
        &[
            database.to_string_lossy().into_owned(),
            credentials.to_string_lossy().into_owned(),
        ],
        "rule",
        "reason",
    );

    assert_eq!(results.len(), 2);
    for result in &results {
        assert_eq!(result.refusal, QuarantineRefusalKind::Refused);
        assert!(result.entry.is_none());
    }
    assert!(database.exists());
    assert!(credentials.exists());
    assert_eq!(service.get_entries().len(), 0);
}

#[test]
fn purge_removes_expired_entries_and_their_files() {
    let workspace = Workspace::new();
    let source = workspace.create_file("cache.bin", "payload");
    let service = workspace.service();
    let entry = quarantine_single(&service, &source);

    let purge = service.purge(Duration::ZERO, u64::MAX);

    assert_eq!(purge.entries_removed, 1);
    assert_eq!(purge.bytes_removed, entry.bytes);
    assert_eq!(service.get_entries().len(), 0);
    assert!(!workspace.stored(&entry.stored_path).exists());
}

#[test]
fn purge_evicts_the_oldest_entries_beyond_the_size_limit() {
    let workspace = Workspace::new();
    let first = workspace.create_file("first.bin", &"a".repeat(4096));
    let second = workspace.create_file("second.bin", &"b".repeat(4096));
    let service = workspace.service();
    let older = quarantine_single(&service, &first);
    std::thread::sleep(Duration::from_millis(20));
    let newer = quarantine_single(&service, &second);

    let purge = service.purge(Duration::from_hours(365 * 24), 4096);

    assert_eq!(purge.entries_removed, 1);
    let remaining = service.get_entries();
    assert!(!remaining.iter().any(|entry| entry.id == older.id));
    assert!(remaining.iter().any(|entry| entry.id == newer.id));
    assert!(!workspace.stored(&older.stored_path).exists());
    assert!(workspace.stored(&newer.stored_path).exists());
}

#[test]
fn a_batch_reports_each_file_separately() {
    let workspace = Workspace::new();
    let first = workspace.create_file("first.bin", "one");
    let second = workspace.create_file("second.bin", "two");
    let service = workspace.service();

    let results = service.quarantine_files(
        &[
            first.to_string_lossy().into_owned(),
            second.to_string_lossy().into_owned(),
        ],
        "rule",
        "reason",
    );

    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|result| result.entry.is_some()));
    assert_eq!(service.get_entries().len(), 2);
    assert!(!first.exists());
    assert!(!second.exists());
}

#[test]
fn a_manifest_write_failure_puts_the_file_back() {
    let workspace = Workspace::new();
    let source = workspace.create_file("cache.bin", "payload");
    fs::create_dir_all(workspace.manifest()).expect("manifest directory");
    let service = workspace.service();

    let results =
        service.quarantine_files(&[source.to_string_lossy().into_owned()], "rule", "reason");

    assert_eq!(results.len(), 1);
    assert!(results[0].entry.is_none());
    assert_eq!(results[0].refusal, QuarantineRefusalKind::Failed);
    assert!(source.exists());
    assert_eq!(fs::read_to_string(&source).expect("text"), "payload");
}
