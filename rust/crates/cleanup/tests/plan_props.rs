// SPDX-License-Identifier: GPL-3.0-or-later
//! Property tests for the approval parser and plan freshness (card V10-R2-03).

use std::time::{Duration, SystemTime};

use fpm_cleanup::{
    Action, ApprovalKind, Confidence, Rule, ScanCandidate, Tier, is_plan_stale, parse_approval,
};
use proptest::prelude::*;

fn row(number: usize, selected: bool, tier: Tier, bytes: u64) -> ScanCandidate {
    ScanCandidate {
        number,
        rule: Rule {
            id: format!("test.{number}"),
            category: "Test".to_owned(),
            application: "Test".to_owned(),
            name: format!("Row {number}"),
            description: "Test rule".to_owned(),
            safety_note: "Nothing else is touched.".to_owned(),
            rebuild_impact: "Rebuilt on demand.".to_owned(),
            tier,
            confidence: Confidence::Verified,
            evidence: String::new(),
            action: Action::DeleteContents,
            roots: vec![format!("C:\\Fake\\Root{number}")],
            extensions: Vec::new(),
            minimum_age_minutes: 0,
            requires_elevation: false,
            requires_app_closed: false,
            process_name: None,
        },
        roots: vec![format!("C:\\Fake\\Root{number}")],
        bytes,
        file_count: 1,
        folder_count: 0,
        oldest_write: None,
        newest_write: None,
        is_selected: selected,
        is_running: false,
    }
}

proptest! {
    #[test]
    fn random_commands_never_approve_without_proceed_only_or_keep(text in ".*") {
        let rows = vec![row(1, true, Tier::Safe, 10), row(2, true, Tier::Safe, 10)];
        let trimmed = text.trim().to_lowercase();
        let known = trimmed == "proceed"
            || trimmed.starts_with("only ")
            || trimmed.starts_with("keep ");
        let result = parse_approval(&text, &rows);
        if !known {
            prop_assert_eq!(result.kind, ApprovalKind::Clarification);
            prop_assert!(result.plan.is_none());
            prop_assert!(!result.message.is_empty());
        }
    }

    #[test]
    fn approved_plan_numbers_are_unique_in_range_and_sorted(
        rows in prop::collection::vec((any::<bool>(), prop_oneof![Just(Tier::Safe), Just(Tier::Caution), Just(Tier::OptIn)], 0u64..5000), 1..8),
        only_first in any::<bool>(),
    ) {
        let rows: Vec<ScanCandidate> = rows
            .into_iter()
            .enumerate()
            .map(|(index, (selected, tier, bytes))| row(index + 1, selected, tier, bytes))
            .collect();
        let command = if only_first { "only 1" } else { "proceed" };
        let result = parse_approval(command, &rows);
        if let Some(plan) = result.plan {
            let numbers: Vec<usize> = plan.plan().items.iter().map(|item| item.number).collect();
            prop_assert!(!numbers.is_empty());
            prop_assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]));
            prop_assert!(numbers.iter().all(|number| (1..=rows.len()).contains(number)));
        }
    }

    #[test]
    fn zero_baseline_is_never_stale(actual_bytes in any::<u64>(), actual_files in any::<u32>()) {
        prop_assert!(!is_plan_stale(0, 0, actual_bytes, actual_files));
    }

    #[test]
    fn huge_changes_are_always_stale(base in 1u64..10_000_000, extra in 0u64..1_000_000) {
        let grown = base + base / 5 + 65_537 + extra;
        prop_assert!(is_plan_stale(base, 10, grown, 10));
        prop_assert!(is_plan_stale(base, 10, base, 10 + 1000));
    }

    #[test]
    fn plan_lifetime_is_fifteen_minutes(_seed in any::<u64>()) {
        let rows = vec![row(1, true, Tier::Safe, 10)];
        let now = SystemTime::UNIX_EPOCH + Duration::from_hours(500_000);
        let result = parse_approval("proceed", &rows);
        let plan = result.plan.expect("approved");
        let plan = plan.plan();
        prop_assert_eq!(plan.expires_utc.duration_since(plan.created_utc).unwrap(), Duration::from_mins(15));
        prop_assert!(now > SystemTime::UNIX_EPOCH);
    }
}
