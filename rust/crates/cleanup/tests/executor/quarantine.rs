// SPDX-License-Identifier: GPL-3.0-or-later
//! Quarantine-mode executor tests (card V10-R2-04): the approved plan moves files into the
//! quarantine and the undo restores bytes and timestamps.

use crate::common::*;
use fpm_cleanup::{Action, Executor, MissingElevatedHelper, QuarantinePolicy, QuarantineService};
use std::fs;
use tempfile::tempdir;

#[test]
fn quarantined_run_moves_files_and_undo_restores_bytes_and_timestamps() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("cache").join("a.tmp");
    old_file(&file, 128);
    fs::write(&file, b"0123456789abcdef").expect("content");
    let modified = fs::metadata(&file)
        .expect("metadata")
        .modified()
        .expect("mtime");
    let rows = vec![row(
        1,
        vec![root.clone()],
        16,
        1,
        0,
        Action::DeleteContents,
        false,
        false,
        None,
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = guard();
    let mut log = RecordingLog::default();
    let recycle = FakeRecycleBin {
        size: std::cell::Cell::new(0),
        empty_result: 0,
        emptied: std::cell::Cell::new(false),
    };
    let processes = FixedProcesses { running: false };
    let free = SequenceFreeSpace {
        values: vec![1_000, 1_000],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let service = QuarantineService::with_root(dir.path().join("data").join("quarantine"));
    let policy = QuarantinePolicy {
        retention_days: 30,
        max_bytes: 1024 * 1024,
    };
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute_with_quarantine(&plan, false, &service, policy);

    assert!(!file.exists());
    assert_eq!(report.items[0].outcome_text(), "QUARANTINED");
    assert_eq!(report.items[0].files_quarantined, 1);
    assert_eq!(report.items[0].bytes_quarantined, 16);
    assert_eq!(report.files_quarantined, 1);
    assert_eq!(report.quarantine_entries.len(), 1);
    assert!(report.summary.contains("to quarantine"));

    let entry = report.quarantine_entries[0].clone();
    let restored = service.restore(&entry.id);
    assert!(restored.success, "{}", restored.message);
    assert_eq!(fs::read(&file).expect("bytes"), b"0123456789abcdef");
    assert_eq!(
        fs::metadata(&file)
            .expect("metadata")
            .modified()
            .expect("mtime"),
        modified
    );
    assert_eq!(service.get_entries().len(), 0);
}

#[test]
fn quarantine_dry_run_keeps_files_and_reports_the_quarantine_wording() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("a.tmp");
    old_file(&file, 64);
    let rows = vec![row(
        1,
        vec![root],
        64,
        1,
        0,
        Action::DeleteContents,
        false,
        false,
        None,
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = guard();
    let mut log = RecordingLog::default();
    let recycle = FakeRecycleBin {
        size: std::cell::Cell::new(0),
        empty_result: 0,
        emptied: std::cell::Cell::new(false),
    };
    let processes = FixedProcesses { running: false };
    let free = SequenceFreeSpace {
        values: vec![1_000, 1_000],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let service = QuarantineService::with_root(dir.path().join("quarantine"));
    let policy = QuarantinePolicy {
        retention_days: 30,
        max_bytes: 1024 * 1024,
    };
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute_with_quarantine(&plan, true, &service, policy);

    assert!(file.exists());
    assert_eq!(report.items[0].outcome_text(), "DRYRUN");
    assert!(
        report.items[0]
            .message
            .contains("would be moved to quarantine")
    );
    assert!(report.summary.starts_with(
        "Dry run: 1 item(s), 64 B would be moved to quarantine or permanently removed."
    ));
    assert_eq!(service.get_entries().len(), 0);
}

#[test]
fn quarantine_policy_is_applied_before_a_real_run() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("a.tmp");
    old_file(&file, 64);
    let data = tempdir().expect("data temp");
    let service = QuarantineService::with_root(data.path().join("quarantine"));
    let previous = dir.path().join("previous.tmp");
    old_file(&previous, 32);
    let moved =
        service.quarantine_files(&[previous.to_string_lossy().into_owned()], "rule", "reason");
    assert!(moved[0].entry.is_some());
    // A zero-day retention purges entries older than the purge tick. Move the recorded time
    // well into the past so the purge result does not depend on clock resolution.
    let manifest = service.manifest_path();
    let mut json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&manifest).expect("manifest")).expect("json");
    json["entries"][0]["QuarantinedUtc"] =
        serde_json::Value::String("2000-01-01T00:00:00Z".to_owned());
    fs::write(
        &manifest,
        serde_json::to_string(&json).expect("manifest json"),
    )
    .expect("write manifest");

    let rows = vec![row(
        1,
        vec![root],
        64,
        1,
        0,
        Action::DeleteContents,
        false,
        false,
        None,
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = guard();
    let mut log = RecordingLog::default();
    let recycle = FakeRecycleBin {
        size: std::cell::Cell::new(0),
        empty_result: 0,
        emptied: std::cell::Cell::new(false),
    };
    let processes = FixedProcesses { running: false };
    let free = SequenceFreeSpace {
        values: vec![1_000, 1_000],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let policy = QuarantinePolicy {
        retention_days: 0,
        max_bytes: 1024 * 1024,
    };
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute_with_quarantine(&plan, false, &service, policy);

    assert_eq!(report.items[0].outcome_text(), "QUARANTINED");
    assert!(
        log.lines
            .iter()
            .any(|line| line.contains("QUARANTINE_PURGE"))
    );
    let entries = service.get_entries();
    assert_eq!(entries.len(), 1, "old entry was purged before the new run");
    assert_eq!(entries[0].original_path, file.to_string_lossy().to_string());
}
