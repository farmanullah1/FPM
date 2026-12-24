// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(dead_code)]
//! Shared row fixtures for the V10-R2-02 review-helper edge tests.

use fpm_cleanup::{Action, Confidence, Rule, ScanCandidate, Tier};

pub fn candidate(
    id: &str,
    category: &str,
    tier: Tier,
    bytes: u64,
    is_selected: bool,
    is_running: bool,
) -> ScanCandidate {
    let rule = Rule {
        id: id.to_owned(),
        category: category.to_owned(),
        application: "Test".to_owned(),
        name: format!("Title {id}"),
        description: "Description".to_owned(),
        safety_note: "Safety note".to_owned(),
        rebuild_impact: "Rebuild impact".to_owned(),
        tier,
        confidence: Confidence::Verified,
        evidence: String::new(),
        action: Action::DeleteContents,
        roots: vec![format!("C:\\Temp\\{id}")],
        extensions: Vec::new(),
        minimum_age_minutes: 0,
        requires_elevation: false,
        requires_app_closed: false,
        process_name: None,
    };
    ScanCandidate {
        number: 1,
        rule,
        roots: Vec::new(),
        bytes,
        file_count: 1,
        folder_count: 0,
        oldest_write: None,
        newest_write: None,
        is_selected,
        is_running,
    }
}

pub fn blank_row(number: usize, id: &str) -> ScanCandidate {
    let mut row = candidate(id, "Windows cleanup", Tier::Safe, 10, true, false);
    row.number = number;
    row
}
