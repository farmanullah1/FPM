// SPDX-License-Identifier: GPL-3.0-or-later
//! Scenario failure wiring and `run_case` split out of `scenario.rs`.
#![allow(dead_code)]

use serde_json::{Map, Value};

use super::fakes::{FakeEndpointController, FakeSessionController};
use super::scenario::Harness;

fn empty_object() -> Value {
    Value::Object(Map::new())
}

pub(super) fn apply_failure(
    endpoints: &FakeEndpointController,
    sessions: &FakeSessionController,
    target: &str,
    id: &str,
    fail: bool,
) {
    match target {
        "endpointMute" => endpoints.set_fail_mute(id, fail),
        "endpointRestore" => endpoints.set_fail_restore(id, fail),
        "endpointSetVolume" => endpoints.set_fail_set_volume(id, fail),
        "sessionMute" => sessions.set_fail_mute(id, fail),
        "sessionRestore" => sessions.set_fail_restore(id, fail),
        other => panic!("unknown failure target {other}"),
    }
}

pub fn run_case(case: &Value) -> Value {
    let setup = case.get("setup").cloned().unwrap_or_else(empty_object);
    let steps: Vec<Value> = case
        .get("steps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let harness = Harness::new(&setup);
    let results: Vec<Value> = steps.iter().map(|step| harness.execute(step)).collect();
    let snapshot = harness.snapshot(&results);
    harness.controller.dispose();
    drop(harness.temp);
    snapshot
}
