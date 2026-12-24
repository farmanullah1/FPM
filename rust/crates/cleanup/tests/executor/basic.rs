// SPDX-License-Identifier: GPL-3.0-or-later
//! Dry run, deletion, safety refusal and staleness tests for the cleanup executor.

use crate::common::*;
use fpm_cleanup::{Action, Executor, MissingElevatedHelper, SafetyGuard};
use std::path::Path;
use tempfile::tempdir;

#[test]
fn dry_run_reports_would_be_deleted_and_keeps_every_file() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("cache").join("a.tmp");
    old_file(&file, 128);
    let rows = vec![row(
        1,
        vec![root.clone()],
        128,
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
        values: vec![1_000, 2_000],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute(&plan, true);
    assert!(file.exists());
    assert!(report.dry_run);
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].outcome_text(), "DRYRUN");
    assert_eq!(report.items[0].bytes_deleted, 0);
    assert!(report.items[0].message.contains("Nothing was removed"));
    assert!(
        report
            .summary
            .starts_with("Dry run: 1 item(s), 128 B would be removed.")
    );
}

#[test]
fn deletes_old_files_only_removes_empty_folders_and_keeps_root() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let old_file_path = dir.path().join("nested").join("a.tmp");
    old_file(&old_file_path, 128);
    let new_file_path = dir.path().join("nested").join("new.tmp");
    fresh_file(&new_file_path, 64);
    let rows = vec![row(
        1,
        vec![root.clone()],
        128,
        1,
        60,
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
        values: vec![1_000, 1_500],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute(&plan, false);
    assert!(!old_file_path.exists());
    assert!(new_file_path.exists());
    assert!(Path::new(&root).is_dir());
    assert_eq!(report.items[0].outcome_text(), "DELETED");
    assert_eq!(report.items[0].bytes_deleted, 128);
    assert_eq!(report.items[0].bytes_remaining, 64);
    assert_eq!(report.measured_freed_bytes(), 500);
    assert_eq!(report.drive_changes.len(), 1);
}

#[test]
fn whitelisted_root_is_refused_and_logged() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("a.tmp");
    old_file(&file, 128);
    let rows = vec![row(
        1,
        vec![root.clone()],
        128,
        1,
        0,
        Action::DeleteContents,
        false,
        false,
        None,
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = SafetyGuard::new(DenyPath {
        denied: root.clone(),
    })
    .expect("guard");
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
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute(&plan, false);
    assert!(file.exists());
    assert_eq!(report.items[0].outcome_text(), "SKIPPED_PROTECTED");
    assert!(
        report.items[0]
            .message
            .starts_with("Skipped: the safety guard refused")
    );
    assert!(log.items.iter().any(|line| line.contains("root refused")));
}

#[test]
fn changed_folder_after_scan_is_skipped_and_nothing_is_deleted() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("a.tmp");
    old_file(&file, 128);
    let rows = vec![row(
        1,
        vec![root.clone()],
        10 * 1024 * 1024,
        5,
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
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute(&plan, false);
    assert!(file.exists());
    assert_eq!(report.items[0].outcome_text(), "CHANGED_SINCE_SCAN");
    assert!(
        report.items[0]
            .message
            .contains("folder changed after the scan")
    );
    assert!(
        report.items[0]
            .message
            .contains("Scan again and approve a fresh plan.")
    );
}
