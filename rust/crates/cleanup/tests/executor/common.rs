// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared fixtures for the V10-R2-03 executor tests.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_cleanup::{
    Action, ApprovalKind, CleanupLog, CleanupPlanItem, Confidence, ElevatedCleaner,
    ElevationOutcome, FreeSpaceProbe, NoWhitelist, ProcessProbe, RecycleBinControl, Rule,
    SafetyGuard, ScanCandidate, Tier, Whitelist, parse_approval,
};

#[derive(Default)]
pub(crate) struct RecordingLog {
    pub(crate) lines: Vec<String>,
    pub(crate) items: Vec<String>,
}

impl CleanupLog for RecordingLog {
    fn write_item(
        &mut self,
        item: &CleanupPlanItem,
        outcome: fpm_cleanup::CleanupItemOutcome,
        bytes: u64,
        detail: &str,
    ) {
        self.items.push(format!(
            "#{} {} {} {detail}",
            item.number,
            outcome.outcome_text(),
            bytes
        ));
    }

    fn write_line(&mut self, message: &str) {
        self.lines.push(message.to_owned());
    }
}

pub(crate) struct DenyPath {
    pub(crate) denied: String,
}

impl Whitelist for DenyPath {
    fn is_whitelisted(&self, full_path: &str) -> bool {
        full_path
            .to_lowercase()
            .starts_with(&self.denied.to_lowercase())
    }
}

pub(crate) struct FixedProcesses {
    pub(crate) running: bool,
}

impl ProcessProbe for FixedProcesses {
    fn is_running(&self, _process_name: &str) -> bool {
        self.running
    }
}

pub(crate) struct SequenceFreeSpace {
    pub(crate) values: Vec<u64>,
    pub(crate) calls: std::cell::Cell<usize>,
}

impl FreeSpaceProbe for SequenceFreeSpace {
    fn available_free_space(&self, _drive: &str) -> Option<u64> {
        let index = self.calls.get();
        self.calls.set(index + 1);
        self.values
            .get(index)
            .or_else(|| self.values.last())
            .copied()
    }
}

pub(crate) struct FakeRecycleBin {
    pub(crate) size: std::cell::Cell<u64>,
    pub(crate) empty_result: u64,
    pub(crate) emptied: std::cell::Cell<bool>,
}

impl RecycleBinControl for FakeRecycleBin {
    fn size(&self) -> u64 {
        self.size.get()
    }

    fn empty(&self) -> u64 {
        self.emptied.set(true);
        self.size
            .set(self.size.get().saturating_sub(self.empty_result));
        self.empty_result
    }
}

pub(crate) struct FakeElevation {
    pub(crate) available: bool,
    pub(crate) outcome: Result<ElevationOutcome, String>,
}

impl ElevatedCleaner for FakeElevation {
    fn is_available(&self) -> bool {
        self.available
    }

    fn clean_rule(&self, _rule_id: &str) -> Result<ElevationOutcome, String> {
        self.outcome.clone()
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn row(
    number: usize,
    roots: Vec<String>,
    bytes: u64,
    file_count: u32,
    min_age: u32,
    action: Action,
    requires_elevation: bool,
    requires_app_closed: bool,
    process_name: Option<&str>,
) -> ScanCandidate {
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
            tier: Tier::Safe,
            confidence: Confidence::Verified,
            evidence: String::new(),
            action,
            roots: roots.clone(),
            extensions: Vec::new(),
            minimum_age_minutes: min_age,
            requires_elevation,
            requires_app_closed,
            process_name: process_name.map(str::to_owned),
        },
        roots,
        bytes,
        file_count,
        folder_count: 0,
        oldest_write: None,
        newest_write: None,
        is_selected: true,
        is_running: false,
    }
}

pub(crate) fn old_file(path: &Path, len: usize) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    let file = File::create(path).expect("create file");
    file.set_len(len as u64).expect("set len");
    file.set_modified(UNIX_EPOCH + Duration::from_hours(48))
        .expect("old mtime");
}

#[allow(dead_code)]
fn _unused_path(_: PathBuf) {}

pub(crate) fn fresh_file(path: &Path, len: usize) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    let file = File::create(path).expect("create file");
    file.set_len(len as u64).expect("set len");
    let now = SystemTime::now();
    file.set_modified(now).expect("fresh mtime");
}

pub(crate) fn plan_for(rows: &[ScanCandidate], command: &str) -> fpm_cleanup::ApprovedPlan {
    let result = parse_approval(command, rows);
    assert_eq!(result.kind, ApprovalKind::Approved, "{}", result.message);
    result.plan.expect("approved plan")
}

pub(crate) fn guard() -> SafetyGuard<NoWhitelist> {
    SafetyGuard::new(NoWhitelist).expect("guard")
}
