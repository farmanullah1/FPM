// SPDX-License-Identifier: GPL-3.0-or-later
//! Direct tests for health handoff, elevated targets and text helpers beyond the golden matrix.

mod review_common;

use std::time::{Duration, UNIX_EPOCH};

use fpm_cleanup::{
    Action, CleanupItemOutcome, Confidence, DriveMeasurement, HealthCleanupRequest, HealthStage,
    Tier, confidence_text, display_date, elevated_all, elevated_get, elevated_try_get,
    format_bytes, format_delta, group_digits, health_apply_request, health_includes_candidate,
    is_actionable, is_recycle_action, utc_date,
};
use review_common::candidate;

#[test]
fn health_requests_tick_only_space_rows() {
    let empty = HealthCleanupRequest {
        stages: Vec::new(),
        cards: 0,
        bytes: 0,
    };
    assert!(empty.is_empty());
    assert_eq!(empty.button_text(), "Optimize now");
    assert!(!empty.includes(HealthStage::Space));

    let request = HealthCleanupRequest {
        stages: vec![HealthStage::Space],
        cards: 2,
        bytes: 1536,
    };
    assert!(!request.is_empty());
    assert_eq!(request.button_text(), "Optimize now · 2 · 1.5 KB");
    for stage in [
        HealthStage::PcInformation,
        HealthStage::Network,
        HealthStage::Apps,
        HealthStage::UsageTraces,
        HealthStage::Defaults,
        HealthStage::Startup,
    ] {
        assert!(!is_actionable(stage));
        assert!(!request.includes(stage));
    }
    assert!(is_actionable(HealthStage::Space));

    let safe = candidate(
        "windows.temp",
        "Windows cleanup",
        Tier::Safe,
        10,
        false,
        false,
    );
    assert!(health_includes_candidate(&request, &safe));
    let mut rows = vec![
        safe.clone(),
        candidate(
            "windows.caution",
            "Windows cleanup",
            Tier::Caution,
            10,
            false,
            false,
        ),
        candidate(
            "windows.opt",
            "Windows cleanup",
            Tier::OptIn,
            10,
            true,
            false,
        ),
        candidate(
            "windows.zero",
            "Windows cleanup",
            Tier::Safe,
            0,
            true,
            false,
        ),
    ];
    let ticked = health_apply_request(&request, &mut rows);
    assert_eq!(ticked, 2);
    assert_eq!(
        rows.iter().map(|row| row.is_selected).collect::<Vec<_>>(),
        [true, true, false, false]
    );
    assert!(!health_includes_candidate(&empty, &safe));
}

#[test]
fn elevated_targets_resolve_ids_and_fall_back_predictably() {
    let windows = "C:\\Windows";
    let targets = elevated_all(windows);
    assert_eq!(targets.len(), 5);
    assert_eq!(targets[0].rule_id, "windows.system-temp");
    assert_eq!(targets[1].rule_id, "windows.update-cache");
    assert!(targets[1].stop_update_services);
    assert_eq!(targets[4].roots, ["C:\\Windows\\Installer\\$PatchCache$"]);

    let update = elevated_get("WINDOWS.UPDATE-CACHE", windows).expect("case-insensitive id");
    assert_eq!(update.display_name, "Windows Update downloads");
    assert!(elevated_get("windows.missing", windows).is_none());

    let (found, target) = elevated_try_get(Some("windows.logs"), windows);
    assert!(found);
    assert_eq!(target.rule_id, "windows.logs");
    for rule_id in [None, Some("windows.missing")] {
        let (found, target) = elevated_try_get(rule_id, windows);
        assert!(!found);
        assert_eq!(target.rule_id, "windows.system-temp");
    }
}

#[test]
fn text_helpers_cover_row_result_outcome_and_drive_fields() {
    let epoch = UNIX_EPOCH;
    assert_eq!(utc_date(epoch), "1970-01-01");
    assert_eq!(utc_date(epoch + Duration::from_hours(24)), "1970-01-02");
    assert_eq!(group_digits(999), "999");
    assert_eq!(group_digits(1_000), "1,000");
    assert_eq!(format_delta(-1536), "-1.5 KB");
    assert_eq!(format_bytes(1_048_576), "1 MB");
    assert_eq!(confidence_text(Confidence::Probable), "Probable");
    assert_eq!(confidence_text(Confidence::Unverified), "Unverified");

    let mut row = candidate(
        "windows.temp",
        "Windows cleanup",
        Tier::Safe,
        2048,
        true,
        true,
    );
    assert_eq!(row.size_text(), format_bytes(2048));
    assert_eq!(row.path_text(), "Recycle Bin");
    row.roots = vec!["C:\\Temp".to_owned(), "C:\\Other".to_owned()];
    assert_eq!(row.path_text(), "C:\\Temp\r\nC:\\Other");
    row.rule.requires_elevation = true;
    row.folder_count = 1234;
    row.file_count = 5678;
    assert_eq!(row.confidence_text(), "Verified");
    let oldest = epoch + Duration::from_hours(24);
    let newest = epoch + Duration::from_hours(48);
    row.oldest_write = Some(oldest);
    row.newest_write = Some(newest);
    let detail = row.detail_text();
    assert!(detail.starts_with("5,678 files · 1,234 subfolders · modified "));
    assert!(detail.contains(&display_date(oldest)));
    assert!(detail.contains(&display_date(newest)));
    assert!(detail.contains("Verified identity"));
    assert!(detail.contains("application is running"));
    assert!(detail.contains("needs administrator rights"));
    assert_eq!(row.safety_text(), "Safety note");
    assert_eq!(row.rebuild_text(), "Rebuild impact");
    assert!(!row.is_opt_in());
    assert!(!row.is_caution());
    assert_eq!(row.tier_text(), "Safe");

    let mut recycle = row.clone();
    recycle.rule.action = Action::EmptyRecycleBin;
    assert!(is_recycle_action(&recycle));
    assert!(!is_recycle_action(&row));

    let mut zero = row.clone();
    zero.bytes = 0;
    zero.is_selected = true;
    let result = fpm_cleanup::ScanResult {
        items: vec![row, zero],
        notes: Vec::new(),
    };
    assert_eq!(result.selected_bytes(), 2048);
    assert_eq!(result.selectable_count(), 1);
    assert_eq!(result.total_text(), "2 KB found · 2 KB selected");

    let outcomes = [
        (CleanupItemOutcome::Deleted, "DELETED"),
        (CleanupItemOutcome::PartiallyDeleted, "PARTIAL"),
        (CleanupItemOutcome::Quarantined, "QUARANTINED"),
        (
            CleanupItemOutcome::PartiallyQuarantined,
            "PARTIAL_QUARANTINE",
        ),
        (CleanupItemOutcome::DryRun, "DRYRUN"),
        (CleanupItemOutcome::SkippedProtected, "SKIPPED_PROTECTED"),
        (CleanupItemOutcome::SkippedLocked, "SKIPPED_LOCKED"),
        (CleanupItemOutcome::SkippedElevation, "SKIPPED_ELEVATION"),
        (CleanupItemOutcome::SkippedRunning, "SKIPPED_RUNNING"),
        (CleanupItemOutcome::ChangedSinceScan, "CHANGED_SINCE_SCAN"),
        (CleanupItemOutcome::Failed, "FAILED"),
    ];
    for (outcome, label) in outcomes {
        assert_eq!(outcome.outcome_text(), label);
    }

    let drive = DriveMeasurement {
        drive: "C:".to_owned(),
        free_before: 3 * 1024 * 1024,
        free_after: 1024 * 1024,
    };
    assert_eq!(drive.delta(), -2 * 1024 * 1024);
    assert_eq!(drive.text(), "C: 3 MB → 1 MB free (-2 MB)");
    let shrink = DriveMeasurement {
        drive: "D:".to_owned(),
        free_before: 8 * 1024 * 1024 * 1024,
        free_after: 4 * 1024 * 1024 * 1024,
    };
    assert_eq!(shrink.delta(), -4 * 1024 * 1024 * 1024);
    assert_eq!(shrink.text(), "D: 8 GB → 4 GB free (-4 GB)");
}
