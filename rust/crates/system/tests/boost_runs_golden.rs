// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `boost-runs` golden vector exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    BoostBackend, BoostCoordinator, BoostRunError, BoostTrigger, MemorySnapshot, MemoryTrimResult,
};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "boost-runs";

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

struct FakeBoost {
    before: MemorySnapshot,
    after: MemorySnapshot,
    working_sets_trimmed: u32,
    temp_bytes: i64,
    fail_trim: bool,
    cancel_trim: bool,
    trim_calls: u32,
    temp_calls: u32,
}

impl BoostBackend for FakeBoost {
    fn memory_snapshot(&mut self) -> MemorySnapshot {
        MemorySnapshot::default()
    }

    fn optimize(
        &mut self,
        _cancelled: &dyn Fn() -> bool,
    ) -> Result<MemoryTrimResult, BoostRunError> {
        self.trim_calls = self.trim_calls.saturating_add(1);
        if self.fail_trim {
            return Err(BoostRunError::Failed("trim exploded".to_owned()));
        }
        if self.cancel_trim {
            return Err(BoostRunError::Cancelled);
        }
        Ok(MemoryTrimResult {
            before: self.before,
            after: self.after,
            working_sets_trimmed: self.working_sets_trimmed,
        })
    }

    fn clean_safe_temp_files(
        &mut self,
        _cancelled: &dyn Fn() -> bool,
    ) -> Result<i64, BoostRunError> {
        self.temp_calls = self.temp_calls.saturating_add(1);
        Ok(self.temp_bytes)
    }
}

fn snapshot(value: &Value) -> MemorySnapshot {
    MemorySnapshot {
        load_percent: u32::try_from(value["loadPercent"].as_u64().expect("load")).expect("load"),
        available_bytes: value["availableBytes"].as_u64().expect("available"),
        ..MemorySnapshot::default()
    }
}

fn fake(input: &Value) -> FakeBoost {
    FakeBoost {
        before: snapshot(&input["before"]),
        after: snapshot(&input["after"]),
        working_sets_trimmed: u32::try_from(input["workingSetsTrimmed"].as_u64().expect("trimmed"))
            .expect("trimmed"),
        temp_bytes: input["tempBytes"].as_i64().expect("temp"),
        fail_trim: false,
        cancel_trim: false,
        trim_calls: 0,
        temp_calls: 0,
    }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

fn assert_run(coordinator: &BoostCoordinator, boost: &FakeBoost, want: &Value, label: &str) {
    assert_eq!(
        coordinator.phase().as_str(),
        text(want, "phase"),
        "{label} phase"
    );
    assert_eq!(
        coordinator.headline(),
        text(want, "headline"),
        "{label} headline"
    );
    assert_eq!(
        coordinator.result_text(),
        text(want, "resultText"),
        "{label} result"
    );
    assert_eq!(
        coordinator.temp_freed_bytes(),
        want["tempFreedBytes"].as_i64().expect("freed"),
        "{label} freed"
    );
    assert_eq!(
        coordinator.was_cancelled(),
        want["wasCancelled"].as_bool().expect("cancelled"),
        "{label} cancelled"
    );
    assert_eq!(
        coordinator.is_busy(),
        want["isBusy"].as_bool().expect("busy"),
        "{label} busy"
    );
    assert_eq!(
        i64::from(boost.trim_calls),
        want["trimCalls"].as_i64().expect("trim calls"),
        "{label} trim calls"
    );
    assert_eq!(
        i64::from(boost.temp_calls),
        want["tempCalls"].as_i64().expect("temp calls"),
        "{label} temp calls"
    );
    assert_eq!(
        coordinator
            .last_result()
            .map_or(0, |result| i64::from(result.working_sets_trimmed)),
        want["workingSetsTrimmed"].as_i64().expect("trimmed"),
        "{label} trimmed"
    );
    let delta = coordinator
        .last_result()
        .map_or_else(String::new, MemoryTrimResult::available_delta_text);
    assert_eq!(delta, text(want, "availableDeltaText"), "{label} delta");
}

#[test]
fn boost_runs_vector_matches_the_oracle() {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("boost-runs golden file");
    assert_eq!(file.vectors.len(), 1);
    let vector = &file.vectors[0];
    let input = &vector.input;
    let expected = &vector.expected;

    let mut manual = fake(input);
    let mut manual_coordinator = BoostCoordinator::new();
    manual_coordinator.run(&mut manual, BoostTrigger::Manual, true);
    assert_run(&manual_coordinator, &manual, &expected["manual"], "manual");

    let mut automatic = fake(input);
    let mut automatic_coordinator = BoostCoordinator::new();
    automatic_coordinator.run(&mut automatic, BoostTrigger::Automatic, false);
    assert_run(
        &automatic_coordinator,
        &automatic,
        &expected["automatic"],
        "automatic",
    );

    let mut declined = fake(input);
    let mut declined_coordinator = BoostCoordinator::new();
    declined_coordinator.run(&mut declined, BoostTrigger::Manual, false);
    assert_run(
        &declined_coordinator,
        &declined,
        &expected["declined"],
        "declined",
    );

    let mut failing = fake(input);
    failing.fail_trim = true;
    let mut failing_coordinator = BoostCoordinator::new();
    failing_coordinator.run(&mut failing, BoostTrigger::Manual, false);
    assert_run(
        &failing_coordinator,
        &failing,
        &expected["failing"],
        "failing",
    );

    let mut cancelled = fake(input);
    cancelled.cancel_trim = true;
    let mut cancelled_coordinator = BoostCoordinator::new();
    cancelled_coordinator.run(&mut cancelled, BoostTrigger::Manual, true);
    assert_run(
        &cancelled_coordinator,
        &cancelled,
        &expected["cancelled"],
        "cancelled",
    );

    manual_coordinator.settle();
    assert_eq!(manual_coordinator.phase().as_str(), "Idle");
    assert_eq!(manual_coordinator.headline(), "Ready");
    assert!(!manual_coordinator.is_busy());
}
