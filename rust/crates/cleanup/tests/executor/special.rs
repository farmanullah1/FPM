// SPDX-License-Identifier: GPL-3.0-or-later
//! Expiry, Recycle Bin, running-app, elevated-helper and log tests for the cleanup executor.

use crate::common::*;
use fpm_cleanup::{
    Action, ApprovalKind, CleanupLog, CleanupPlanItem, ElevationOutcome, Executor,
    MissingElevatedHelper, Tier, parse_approval,
};
use std::fs;
use std::time::{Duration, SystemTime};
use tempfile::tempdir;

#[test]
fn expired_approval_deletes_nothing_and_says_so() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("a.tmp");
    old_file(&file, 128);
    let rows = vec![row(
        1,
        vec![root],
        128,
        1,
        0,
        Action::DeleteContents,
        false,
        false,
        None,
    )];
    let result = parse_approval("proceed", &rows);
    let plan = result.plan.expect("approved");
    assert_eq!(result.kind, ApprovalKind::Approved);
    // A real plan expires after 15 minutes; execution at "now + 16 minutes" comes from the
    // public execute_at clock, so the plan is expired without forging an ApprovedPlan.
    let later = SystemTime::now() + Duration::from_mins(16);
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
    let report = executor.execute_at(&plan, false, later);
    assert!(file.exists());
    assert!(report.expired);
    assert_eq!(report.items.len(), 0);
    assert_eq!(
        report.summary,
        "The approval expired after 15 minutes. Nothing was deleted. Scan again and approve a fresh plan."
    );
    assert!(log.lines.iter().any(|line| line.contains("PLAN_EXPIRED")));
}

#[test]
fn recycle_bin_empty_row_is_never_run_in_dry_run() {
    let rows = vec![row(
        1,
        Vec::new(),
        5_000,
        0,
        0,
        Action::EmptyRecycleBin,
        false,
        false,
        None,
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = guard();
    let mut log = RecordingLog::default();
    let recycle = FakeRecycleBin {
        size: std::cell::Cell::new(5_000),
        empty_result: 4_000,
        emptied: std::cell::Cell::new(false),
    };
    let processes = FixedProcesses { running: false };
    let free = SequenceFreeSpace {
        values: vec![],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let dry = executor.execute(&plan, true);
    assert!(!recycle.emptied.get());
    assert_eq!(dry.items[0].outcome_text(), "DRYRUN");
    let report = executor.execute(&plan, false);
    assert!(recycle.emptied.get());
    assert_eq!(report.items[0].outcome_text(), "DELETED");
    assert_eq!(report.items[0].bytes_deleted, 4_000);
    assert_eq!(report.items[0].bytes_remaining, 1_000);
    assert_eq!(
        report.items[0].message,
        "3.91 KB released by emptying the Recycle Bin."
    );
}

#[test]
fn running_application_skips_the_row_without_deleting() {
    let dir = tempdir().expect("temp");
    let root = dir.path().to_string_lossy().into_owned();
    let file = dir.path().join("a.tmp");
    old_file(&file, 128);
    let rows = vec![row(
        1,
        vec![root],
        128,
        1,
        0,
        Action::DeleteContents,
        false,
        true,
        Some("Demo.exe"),
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = guard();
    let mut log = RecordingLog::default();
    let recycle = FakeRecycleBin {
        size: std::cell::Cell::new(0),
        empty_result: 0,
        emptied: std::cell::Cell::new(false),
    };
    let processes = FixedProcesses { running: true };
    let free = SequenceFreeSpace {
        values: vec![],
        calls: std::cell::Cell::new(0),
    };
    let elevation = MissingElevatedHelper;
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &elevation);
    let report = executor.execute(&plan, false);
    assert!(file.exists());
    assert_eq!(report.items[0].outcome_text(), "SKIPPED_RUNNING");
    assert_eq!(
        report.items[0].message,
        "Skipped: the application is running. Close it and clean again."
    );
}

#[test]
fn missing_elevated_helper_skips_and_a_present_helper_reports_its_result() {
    let rows = vec![row(
        1,
        vec!["C:\\Windows\\Temp".to_owned()],
        256,
        2,
        0,
        Action::DeleteContents,
        true,
        false,
        None,
    )];
    let plan = plan_for(&rows, "proceed");
    let guard = guard();
    let processes = FixedProcesses { running: false };
    let free = SequenceFreeSpace {
        values: vec![],
        calls: std::cell::Cell::new(0),
    };
    let recycle = FakeRecycleBin {
        size: std::cell::Cell::new(0),
        empty_result: 0,
        emptied: std::cell::Cell::new(false),
    };

    let mut log = RecordingLog::default();
    let mut executor = Executor::new(
        &guard,
        &mut log,
        &recycle,
        &processes,
        &free,
        &MissingElevatedHelper,
    );
    let report = executor.execute(&plan, false);
    assert_eq!(report.items[0].outcome_text(), "SKIPPED_ELEVATION");
    assert_eq!(
        report.items[0].message,
        "Skipped: the elevated helper is missing from the application folder."
    );

    let helper = FakeElevation {
        available: true,
        outcome: Ok(ElevationOutcome {
            success: true,
            cancelled: false,
            bytes_freed: 200,
            files_deleted: 2,
            files_skipped: 0,
            message: "Cleaned 2 files.".to_owned(),
        }),
    };
    let mut log = RecordingLog::default();
    let mut executor = Executor::new(&guard, &mut log, &recycle, &processes, &free, &helper);
    let report = executor.execute(&plan, false);
    assert_eq!(report.items[0].outcome_text(), "DELETED");
    assert_eq!(report.items[0].bytes_deleted, 200);
    assert!(
        log.items
            .iter()
            .any(|line| line.contains("elevated helper"))
    );
}

#[test]
fn log_file_writes_item_lines_and_plan_lines() {
    let dir = tempdir().expect("temp");
    let log = fpm_cleanup::FileCleanupLog::new(dir.path().join("logs"));
    let item = CleanupPlanItem {
        number: 1,
        rule_id: "test.1".to_owned(),
        name: "Row 1".to_owned(),
        roots: vec!["C:\\Fake\\Root1".to_owned()],
        bytes: 10,
        file_count: 1,
        tier: Tier::Safe,
        action: Action::DeleteContents,
        minimum_age_minutes: 0,
        requires_elevation: false,
        requires_app_closed: false,
        process_name: None,
        category: "Test".to_owned(),
    };
    let mut log = log;
    log.write_line("PLAN_START");
    log.write_item(&item, fpm_cleanup::CleanupItemOutcome::Deleted, 10, "done");
    let text = fs::read_to_string(dir.path().join("logs").join("cleanup_log.txt")).expect("log");
    assert!(text.contains("PLAN_START"));
    assert!(text.contains("\t#1\ttest.1\tC:\\Fake\\Root1\t10 B\tDELETED\tdone"));
}
