// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo Center and restore timeline tests (card V10-R2-04), mirroring C# `UndoCenterTests`.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_cleanup::{
    CleanupHistoryEntry, QuarantineEntry, RestorePointInfo, UndoTarget, build_timeline,
    build_undo_center, restore_many_message, undo_target,
};

fn time(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

fn entry(id: &str, seconds: u64, bytes: u64) -> QuarantineEntry {
    QuarantineEntry {
        id: id.to_owned(),
        original_path: format!("C:\\Temp\\{id}.tmp"),
        stored_path: format!("files\\{id}.bin"),
        quarantined_utc: time(seconds),
        sha256: "hash".to_owned(),
        bytes,
        rule_id: "rule".to_owned(),
        reason: "cleaned by rule".to_owned(),
    }
}

fn run(seconds: u64) -> CleanupHistoryEntry {
    CleanupHistoryEntry {
        completed_utc: time(seconds),
        plan_id: "plan".to_owned(),
        dry_run: false,
        estimated_bytes: 4096,
        bytes_deleted: 4096,
        files_deleted: 3,
        files_skipped: 1,
        summary: "test run".to_owned(),
    }
}

#[test]
fn refresh_lists_quarantine_newest_first_and_summarises_every_source() {
    let quarantine = vec![
        entry("old", 1_700_000_000, 1_000),
        entry("new", 1_700_001_000, 2_048),
    ];
    let state = build_undo_center(
        &quarantine,
        &["C:\\Projects".to_owned()],
        &[run(1_700_002_000), run(1_700_001_500)],
        Ok(4_096),
    );

    assert_eq!(state.quarantine_entries[0].id, "new");
    assert_eq!(state.quarantine_entries[1].id, "old");
    assert!(state.quarantine_summary.contains("2 file(s)"));
    assert!(
        state
            .quarantine_summary
            .contains(&fpm_cleanup::format_bytes(3_048))
    );
    assert!(state.has_quarantine_entries);
    assert_eq!(state.protected_paths.len(), 1);
    assert!(state.protected_summary.contains("1 protected path"));
    assert_eq!(state.recent_runs.len(), 2);
    assert!(state.history_summary.contains("2 recent run(s)"));
    assert!(state.recycle_bin_summary.contains("4 KB"));
    assert_eq!(state.status_message, "Undo Center refreshed.");
}

#[test]
fn empty_sources_report_honest_text_and_no_rows() {
    let state = build_undo_center(&[], &[], &[], Ok(0));
    assert_eq!(state.quarantine_entries.len(), 0);
    assert!(!state.has_quarantine_entries);
    assert!(state.quarantine_summary.contains("Quarantine is empty"));
    assert_eq!(state.protected_paths.len(), 0);
    assert!(state.protected_summary.contains("No protected paths"));
    assert_eq!(state.recent_runs.len(), 0);
    assert!(state.history_summary.contains("No cleanup run"));
    assert!(state.recycle_bin_summary.contains("0 B"));
}

#[test]
fn unreadable_recycle_bin_is_reported_honestly() {
    let state = build_undo_center(&[], &[], &[], Err("denied".to_owned()));
    assert!(
        state
            .recycle_bin_summary
            .starts_with("Recycle Bin size is unavailable: denied")
    );
}

#[test]
fn quarantine_preview_is_capped_so_a_large_manifest_cannot_freeze_the_card() {
    let quarantine: Vec<QuarantineEntry> = (0..60)
        .map(|index| entry(&format!("e{index:02}"), 1_700_000_000 + index, 100))
        .collect();
    let state = build_undo_center(&quarantine, &[], &[], Ok(0));
    assert_eq!(state.quarantine_entries.len(), 20);
    assert!(state.quarantine_summary.contains("60 file(s)"));
    assert!(state.quarantine_summary.contains("20 most recent"));
}

#[test]
fn history_keeps_only_the_newest_five_runs() {
    let history: Vec<CleanupHistoryEntry> =
        (0..8).map(|index| run(1_700_000_000 + index)).collect();
    let state = build_undo_center(&[], &[], &history, Ok(0));
    assert_eq!(state.recent_runs.len(), 5);
}

#[test]
fn timeline_lists_quarantine_restore_history_and_restore_point() {
    let last = time(1_700_010_000);
    let entries = build_timeline(
        &[entry("one", 1_700_000_000, 1_000)],
        &[run(1_700_005_000)],
        Some(last),
    );
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].id, "restore-point:last");
    assert!(!entries[0].undo_available);
    assert!(entries[0].can_act);
    assert!(entries[0].detail.starts_with("Last request completed at "));
    let cleanup = entries
        .iter()
        .find(|item| item.id == "cleanup:plan")
        .expect("cleanup entry");
    assert!(!cleanup.undo_available);
    assert_eq!(cleanup.action_text, "View report");
    let restore = entries
        .iter()
        .find(|item| item.id == "quarantine:one")
        .expect("quarantine entry");
    assert!(restore.undo_available);
    assert_eq!(restore.title, "one.tmp");
    assert_eq!(restore.action_text, "Restore");
}

#[test]
fn undo_target_only_restores_quarantine_entries() {
    assert_eq!(
        undo_target("quarantine:abc"),
        UndoTarget::Quarantine("abc".to_owned())
    );
    assert_eq!(
        undo_target("cleanup:plan"),
        UndoTarget::Unsupported(
            "This entry is restored at the page that owns its journal.".to_owned()
        )
    );
    assert_eq!(
        restore_many_message(2, 2),
        "Restored 2 quarantined file(s) to their original locations."
    );
    assert!(restore_many_message(1, 2).contains("Restored 1 of 2"));
}

#[test]
fn restore_point_display_text_matches_the_oracle() {
    let point = RestorePointInfo::new(12, "Farmanullah PC Manager cleanup", "2026-12-24T08:30:00");
    assert_eq!(
        point.display_text(),
        "2026-12-24 08:30 · Farmanullah PC Manager cleanup"
    );
}
