// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the Audio Guard controller scenario vectors exported from the C# oracle.

use crate::common::scenario::run_case;
use crate::common::support::{assert_json_eq, golden_expected, text};

fn replay(behaviour: &str) {
    let expected = golden_expected(behaviour);
    let cases = expected["cases"].as_array().expect("cases");
    assert!(!cases.is_empty(), "{behaviour} has no cases");
    for case in cases {
        let name = text(case, "name");
        let actual = run_case(case);
        assert_json_eq(&actual, &case["result"], &format!("{behaviour}/{name}"));
    }
}

#[test]
fn controller_blocked_journal_golden_is_replayed() {
    replay("controller-blocked-journal");
}

#[test]
fn controller_cap_golden_is_replayed() {
    replay("controller-cap");
}

#[test]
fn controller_coexistence_golden_is_replayed() {
    replay("controller-coexistence");
}

#[test]
fn controller_disable_dispose_golden_is_replayed() {
    replay("controller-disable-dispose");
}

#[test]
fn controller_failures_golden_is_replayed() {
    replay("controller-failures");
}

#[test]
fn controller_lifecycle_golden_is_replayed() {
    replay("controller-lifecycle");
}

#[test]
fn controller_mute_golden_is_replayed() {
    replay("controller-mute");
}

#[test]
fn controller_ownership_golden_is_replayed() {
    replay("controller-ownership");
}

#[test]
fn controller_pause_golden_is_replayed() {
    replay("controller-pause");
}

#[test]
fn controller_recovery_golden_is_replayed() {
    replay("controller-recovery");
}

#[test]
fn controller_restore_golden_is_replayed() {
    replay("controller-restore");
}

#[test]
fn controller_session_guard_golden_is_replayed() {
    replay("controller-session-guard");
}

#[test]
fn controller_session_mute_golden_is_replayed() {
    replay("controller-session-mute");
}

#[test]
fn controller_session_recovery_golden_is_replayed() {
    replay("controller-session-recovery");
}

#[test]
fn controller_settings_golden_is_replayed() {
    replay("controller-settings");
}
