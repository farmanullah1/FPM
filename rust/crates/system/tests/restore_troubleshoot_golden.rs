// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the Restore/Troubleshoot golden vector from C#.

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    RestoreTimelineEntry, TROUBLESHOOT_CANCELLED, TROUBLESHOOT_FAILED_PREFIX,
    TROUBLESHOOT_PREVIEW_HINT, TROUBLESHOOT_RUNNING_PREFIX, TROUBLESHOOT_SKIPPED_ELEVATION,
    TROUBLESHOOT_VERIFIED_PREFIX, TroubleshootCategory, catalog, changed_rows_text,
    default_settings_summary, filter_timeline, find_fix, fixes_for, recommendation_text,
    validate_command, validate_service, validate_typed_action, validate_volume,
};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

#[test]
fn restore_troubleshoot_vector_matches_the_oracle() {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == "restore-troubleshoot")
        .expect("restore-troubleshoot golden");
    assert_eq!(file.vectors.len(), 1);
    let expected = &file.vectors[0].expected;

    let fixes = catalog();
    assert_eq!(fixes.len(), 13);
    let expected_catalog = expected["catalog"].as_array().expect("catalog");
    assert_eq!(fixes.len(), expected_catalog.len());
    for (fix, want) in fixes.iter().zip(expected_catalog) {
        assert_eq!(want["Id"], fix.id, "id {}", fix.id);
        assert_eq!(
            want["Category"],
            fix.category.label(),
            "category {}",
            fix.id
        );
        assert_eq!(want["Title"], fix.title, "title {}", fix.id);
        assert_eq!(
            want["Explanation"], fix.explanation,
            "explanation {}",
            fix.id
        );
        assert_eq!(want["Preview"], fix.preview, "preview {}", fix.id);
        assert_eq!(
            want["RequiresElevation"], fix.requires_elevation,
            "elevation {}",
            fix.id
        );
    }
}

#[test]
fn restore_troubleshoot_validators_and_timeline_match_the_oracle() {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == "restore-troubleshoot")
        .expect("restore-troubleshoot golden");
    assert_eq!(file.vectors.len(), 1);
    let expected = &file.vectors[0].expected;

    let validator_cases = [
        ("RunSfc", "VerifyOnly", "", ""),
        ("RunSfc", "ScanNow", "", ""),
        ("RunSfc", "RestoreHealth", "", ""),
        ("RunDism", "RestoreHealth", "", ""),
        ("RestartService", "", "wuauserv", ""),
        ("RestartService", "", "not-a-service", ""),
        ("ChkdskScan", "", "", "c:"),
        ("ChkdskScan", "", "", ".."),
    ];
    let expected_validators = expected["validators"].as_array().expect("validators");
    assert_eq!(validator_cases.len(), expected_validators.len());
    for ((command, action, service, volume), want) in
        validator_cases.iter().zip(expected_validators)
    {
        let got = validate_command(command, action, service, volume);
        assert_eq!(want["ok"], got.ok, "validator ok {command}");
        assert_eq!(want["action"], got.action, "validator action {command}");
        assert_eq!(want["service"], got.service, "validator service {command}");
        assert_eq!(want["volume"], got.volume, "validator volume {command}");
    }
    assert_eq!(TROUBLESHOOT_CANCELLED, expected["cancel"]);
    assert_eq!(TROUBLESHOOT_PREVIEW_HINT, expected["preview"]);
    assert_eq!(TROUBLESHOOT_RUNNING_PREFIX, expected["runPrefix"]);
    assert_eq!(TROUBLESHOOT_SKIPPED_ELEVATION, expected["declined"]);
    assert!(
        TROUBLESHOOT_VERIFIED_PREFIX.starts_with(expected["verified"].as_str().expect("verified"))
    );
    assert!(TROUBLESHOOT_FAILED_PREFIX.starts_with(expected["failed"].as_str().expect("failed")));
    assert_eq!(fixes_for(TroubleshootCategory::Internet).len(), 2);
    assert_eq!(
        TroubleshootCategory::parse_label("System files"),
        Some(TroubleshootCategory::SystemFiles)
    );
    assert!(find_fix("sfc-verify").is_some());
    assert_eq!(validate_service("WUAUSERV"), Some("wuauserv".to_owned()));
    assert_eq!(validate_service("not-a-service"), None);
    assert!(validate_typed_action("RunSfc", "VerifyOnly", ""));
    assert!(validate_typed_action("RunDism", "RestoreHealth", ""));
    assert!(validate_typed_action("RestartService", "wuauserv", ""));
    assert!(validate_typed_action("ChkdskScan", "", "c:"));
    assert!(!validate_typed_action("RunSfc", "RestoreHealth", ""));
    assert_eq!(validate_volume("c:"), Some("C:".to_owned()));
    assert_eq!(validate_volume(".."), None);

    let entries = vec![
        RestoreTimelineEntry {
            id: "quarantine:q1".into(),
            entry_type: "Cleanup".into(),
            title: "cache.bin".into(),
            detail: "4 KB".into(),
            occurred_unix: 1_800_000_000,
            undo_available: true,
            action_text: "Restore".into(),
            reason: String::new(),
            can_act: true,
        },
        RestoreTimelineEntry {
            id: "cleanup:p1".into(),
            entry_type: "Cleanup".into(),
            title: "Cleanup run".into(),
            detail: "Permanent deletions".into(),
            occurred_unix: 1_700_000_000,
            undo_available: false,
            action_text: "View report".into(),
            reason: "The report can be reviewed, but permanent deletions are not reversible."
                .into(),
            can_act: false,
        },
    ];
    let filtered = filter_timeline(&entries, "Cleanup", "Last 7 days", 1_800_010_000);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "quarantine:q1");
    assert_eq!(
        default_settings_summary(false, 0),
        "No default-setting drift from the accepted baseline."
    );
    assert_eq!(changed_rows_text(0), "No changed rows.");
    assert_eq!(recommendation_text(1), "Recommend restoring 1 item");
    assert_eq!(recommendation_text(3), "Recommend restoring 3 items");
    assert_eq!(expected["cancel"], TROUBLESHOOT_CANCELLED);
}
