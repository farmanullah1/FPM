// SPDX-License-Identifier: GPL-3.0-or-later
//! Real temp-directory tests for `CleanupHistoryService` (card V10-R2-04), mirroring the C#
//! `CleanupHistoryTests` facts.

use std::fs;
use std::time::{Duration, SystemTime};

use fpm_cleanup::{CleanupHistoryEntry, CleanupHistoryService, CleanupReport, HistoryNotice};

fn report(plan_id: &str, completed: SystemTime, bytes: u64, dry_run: bool) -> CleanupReport {
    CleanupReport {
        items: Vec::new(),
        estimated_bytes: bytes,
        bytes_deleted: if dry_run { 0 } else { bytes },
        bytes_quarantined: 0,
        files_quarantined: 0,
        files_deleted: 1,
        files_skipped: 0,
        duration: Duration::from_secs(1),
        dry_run,
        expired: false,
        plan_id: plan_id.to_owned(),
        completed_utc: completed,
        drive_changes: Vec::new(),
        drive_measurements: Vec::new(),
        quarantine_entries: Vec::new(),
        summary: "Test report".to_owned(),
    }
}

#[test]
fn completed_runs_are_kept_newest_first() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("cleanup_history.json");
    let service = CleanupHistoryService::new(path.clone());
    let now = SystemTime::now();
    service
        .add(&report(
            "plan-one",
            now - Duration::from_mins(5),
            1024,
            false,
        ))
        .expect("add one");
    service
        .add(&report("plan-two", now, 2048, true))
        .expect("add two");

    let entries = service.get_recent(20);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].plan_id, "plan-two");
    assert!(entries[0].dry_run);
    assert_eq!(entries[1].plan_id, "plan-one");
    assert!(path.is_file());
}

#[test]
fn computed_columns_are_not_persisted() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("cleanup_history.json");
    let service = CleanupHistoryService::new(path.clone());
    service
        .add(&report("plan", SystemTime::now(), 1024, false))
        .expect("add");
    let json = fs::read_to_string(&path).expect("read");
    assert!(!json.contains("DisplayText"));
    assert!(json.contains("plan"));
}

#[test]
fn corrupt_history_returns_an_empty_list_and_blocks_writes() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("cleanup_history.json");
    fs::write(&path, "{not json").expect("write corrupt");
    let service = CleanupHistoryService::new(path.clone());

    assert_eq!(service.get_recent(20).len(), 0);
    assert_eq!(
        service.add(&report("plan", SystemTime::now(), 1, false)),
        Err(HistoryNotice::Blocked)
    );
    assert_eq!(fs::read_to_string(&path).expect("untouched"), "{not json");
}

#[test]
fn newer_history_is_left_untouched() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("cleanup_history.json");
    fs::write(&path, r#"{"schemaVersion":2,"entries":[]}"#).expect("write newer");
    let service = CleanupHistoryService::new(path.clone());

    assert_eq!(service.get_recent(20).len(), 0);
    assert!(
        service
            .add(&report("plan", SystemTime::now(), 1, false))
            .is_err()
    );
    assert_eq!(
        fs::read_to_string(&path).expect("untouched"),
        r#"{"schemaVersion":2,"entries":[]}"#
    );
}

#[test]
fn history_is_capped_at_fifty_entries() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("cleanup_history.json");
    let service = CleanupHistoryService::new(path);
    let now = SystemTime::now();
    for index in 0_u64..55 {
        service
            .add(&report(
                &format!("plan-{index}"),
                now + Duration::from_secs(index),
                index,
                false,
            ))
            .expect("add");
    }
    let entries = service.get_recent(100);
    assert_eq!(entries.len(), 50);
    assert_eq!(entries[0].plan_id, "plan-54");
}

#[test]
fn entry_labels_match_the_oracle() {
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let entry = CleanupHistoryEntry::from_report(&report("plan", now, 4096, false));
    assert_eq!(entry.size_text(), "4 KB");
    assert_eq!(entry.mode_text(), "cleaned");
    assert!(
        entry
            .display_text()
            .ends_with(" · cleaned · 4 KB · 1 file(s)")
    );
    let dry = CleanupHistoryEntry::from_report(&report("plan", now, 0, true));
    assert_eq!(dry.mode_text(), "dry run");
}
