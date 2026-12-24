// SPDX-License-Identifier: GPL-3.0-or-later
//! Direct tests for cleanup profiles, modes and review groups beyond the golden matrix.

mod review_common;

use fpm_cleanup::{
    CleanupMode, CleanupProfileKind, Tier, apply_mode, build_groups, find_mode, profile_includes,
    profile_includes_candidate, profiles, summarize, summarize_all, tier_text,
};
use review_common::{blank_row, candidate};

#[test]
fn profiles_and_modes_follow_the_review_rules() {
    assert_eq!(profiles().len(), 6);
    assert_eq!(fpm_cleanup::modes().len(), 6);

    assert!(profile_includes(
        CleanupProfileKind::QuickClean,
        "windows.temp",
        Tier::Safe,
        false
    ));
    assert!(!profile_includes(
        CleanupProfileKind::QuickClean,
        "windows.temp",
        Tier::Caution,
        false
    ));
    assert!(!profile_includes(
        CleanupProfileKind::QuickClean,
        "windows.temp",
        Tier::OptIn,
        false
    ));
    assert!(!profile_includes(
        CleanupProfileKind::QuickClean,
        "windows.temp",
        Tier::Safe,
        true
    ));
    assert!(profile_includes(
        CleanupProfileKind::DeveloperClean,
        "DEV.NPM",
        Tier::Safe,
        false
    ));
    assert!(profile_includes(
        CleanupProfileKind::DeveloperClean,
        "ai.cursor",
        Tier::Safe,
        false
    ));
    assert!(!profile_includes(
        CleanupProfileKind::DeveloperClean,
        "browser.edge",
        Tier::Safe,
        false
    ));
    assert!(!profile_includes(
        CleanupProfileKind::AiWorkspaceClean,
        "dev.npm",
        Tier::Safe,
        false
    ));
    assert!(profile_includes(
        CleanupProfileKind::AiWorkspaceClean,
        "ai.cursor",
        Tier::Safe,
        false
    ));
    assert!(profile_includes(
        CleanupProfileKind::BrowserClean,
        "browser.edge",
        Tier::Safe,
        false
    ));
    assert!(profile_includes(
        CleanupProfileKind::WindowsClean,
        "windows.temp",
        Tier::Safe,
        false
    ));
    assert!(profile_includes(
        CleanupProfileKind::DeepReview,
        "x.caution",
        Tier::Caution,
        false
    ));
    assert!(!profile_includes(
        CleanupProfileKind::DeepReview,
        "x.opt",
        Tier::OptIn,
        false
    ));

    let row = candidate("dev.npm", "Developer cache", Tier::Safe, 10, false, false);
    assert!(profile_includes_candidate(
        CleanupProfileKind::DeveloperClean,
        &row
    ));
    let running = candidate("dev.npm", "Developer cache", Tier::Safe, 10, true, true);
    assert!(!profile_includes_candidate(
        CleanupProfileKind::DeveloperClean,
        &running
    ));

    let custom = find_mode(Some("CUSTOM")).expect("custom mode");
    assert_eq!(custom.id, "custom");
    assert!(find_mode(Some("missing")).is_none());
    assert!(find_mode(None).is_none());
    assert!(
        fpm_cleanup::modes()
            .iter()
            .all(|mode| mode.is_selectable == mode.profile.is_some())
    );
}

#[test]
fn apply_mode_ticks_profile_rows_and_preserves_health_selection() {
    let mut rows = vec![
        candidate(
            "windows.temp",
            "Windows cleanup",
            Tier::Safe,
            10,
            false,
            false,
        ),
        candidate(
            "browser.edge",
            "Browser & app cache",
            Tier::Safe,
            20,
            true,
            false,
        ),
        candidate(
            "dev.yarn",
            "Developer cache",
            Tier::Caution,
            30,
            true,
            false,
        ),
    ];
    let quick = find_mode(Some("one-click")).expect("quick mode");
    let ticked = apply_mode(&quick, &mut rows);
    assert_eq!(ticked, 2);
    assert_eq!(
        rows.iter().map(|row| row.is_selected).collect::<Vec<_>>(),
        [true, true, false]
    );

    let health_mode = CleanupMode {
        id: "from-health-check",
        label: "From Health check",
        hint: "Only the cards ticked in the health check.",
        profile: None,
        is_selectable: false,
    };
    let before: Vec<bool> = rows.iter().map(|row| row.is_selected).collect();
    let ticked = apply_mode(&health_mode, &mut rows);
    assert_eq!(ticked, 2);
    assert_eq!(
        rows.iter().map(|row| row.is_selected).collect::<Vec<_>>(),
        before
    );
}

#[test]
fn groups_fall_back_sort_tiers_and_summarize_selected_rows() {
    let mut rows = vec![
        blank_row(1, "windows.safe"),
        candidate(
            "custom.opt",
            "My custom category",
            Tier::OptIn,
            5,
            true,
            false,
        ),
        candidate(
            "windows.opt",
            "WINDOWS CLEANUP",
            Tier::OptIn,
            40,
            true,
            false,
        ),
        candidate(
            "windows.caution",
            "Windows cleanup",
            Tier::Caution,
            30,
            true,
            false,
        ),
        candidate(
            "windows.safe-small",
            "Windows cleanup",
            Tier::Safe,
            25,
            true,
            false,
        ),
        candidate(
            "windows.safe-big",
            "Windows cleanup",
            Tier::Safe,
            100,
            false,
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
    rows[0].bytes = 25;
    rows[0].number = 2;

    let groups = build_groups(&rows);
    assert_eq!(groups.len(), 2);
    let windows = &groups[0];
    assert_eq!(windows.key, "Windows cleanup");
    assert_eq!(windows.title, "Windows");
    assert_eq!(windows.icon_key, "Temp");
    assert_eq!(windows.tier(), Tier::OptIn);
    assert_eq!(windows.tier_text(), "Opt-in");
    assert_eq!(windows.count_text(), "6 rows");
    assert_eq!(windows.bytes(), 220);
    let order: Vec<&str> = windows
        .rows
        .iter()
        .map(|row| row.rule.id.as_str())
        .collect();
    assert_eq!(
        order,
        [
            "windows.safe-big",
            "windows.safe-small",
            "windows.safe",
            "windows.zero",
            "windows.caution",
            "windows.opt",
        ]
    );

    let custom = &groups[1];
    assert_eq!(custom.title, "My custom category");
    assert_eq!(custom.icon_key, "Cache");
    assert_eq!(custom.count_text(), "1 row");
    assert_eq!(tier_text(Tier::Safe), "Safe");
    assert_eq!(tier_text(Tier::Caution), "Caution");

    let all = summarize_all(&rows);
    assert_eq!(all.count, 5);
    assert_eq!(all.bytes, 125);
    assert_eq!(all.size_text(), "125 B");
    assert_eq!(all.summary_text(), "5 selected · 125 B potential recovery");
    let filtered = summarize(&rows, |row| row.rule.id.starts_with("windows.safe"));
    assert_eq!((filtered.count, filtered.bytes), (2, 50));
    let empty = summarize(&rows, |_| false);
    assert!(empty.is_empty());
    assert_eq!(empty.summary_text(), "Nothing selected");
}
