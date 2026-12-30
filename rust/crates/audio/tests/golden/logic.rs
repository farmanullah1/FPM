// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the pure-logic Audio Guard golden vectors (guardian names, debouncer, versioned list).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use fpm_audio::{
    AudioConnectionDebouncer, AudioGuardJournalEntry, DEFAULT_DELAY_SECONDS, DebounceObserver,
    ReadResult, is_guardian_name, read_list, read_version, write_list,
};
use serde_json::{Value, json};

use crate::common::support::{
    assert_json_eq, bool_of, entry_from_spec, entry_snapshots, golden_behaviours, golden_expected,
    text,
};
use crate::common::timers::FakeTimerScheduler;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn guardian_name_golden_is_replayed() {
    let expected = golden_expected("guardian-name");
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let want = case["expected"].as_bool().expect("expected");
        assert_eq!(is_guardian_name(name), want, "{name}");
    }
}

struct RecordingDebounceObserver {
    events: Arc<Mutex<Vec<String>>>,
}

impl DebounceObserver for RecordingDebounceObserver {
    fn disconnected(&self) {
        lock(&self.events).push("Disconnected:Earphones disconnected".to_owned());
    }

    fn reconnected(&self) {
        lock(&self.events).push("Reconnected:Earphones reconnected".to_owned());
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn debouncer_golden_is_replayed() {
    let expected = golden_expected("debouncer");
    assert_eq!(
        expected["defaultDelaySeconds"].as_u64(),
        Some(DEFAULT_DELAY_SECONDS)
    );
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let scheduler = Arc::new(FakeTimerScheduler::new());
        let delay_seconds = case.get("delaySeconds").and_then(Value::as_f64);
        let debouncer = match delay_seconds {
            Some(seconds) => {
                AudioConnectionDebouncer::new(scheduler.clone(), Duration::from_secs_f64(seconds))
            }
            None => AudioConnectionDebouncer::with_default_delay(scheduler.clone()),
        };
        let events = Arc::new(Mutex::new(Vec::new()));
        debouncer.set_observer(Arc::new(RecordingDebounceObserver {
            events: Arc::clone(&events),
        }));

        let mut snapshots = Vec::new();
        for step in case["steps"].as_array().expect("steps") {
            match text(step, "op") {
                "setInitial" => debouncer.set_initial(bool_of(step, "connected")),
                "report" => debouncer.report(bool_of(step, "connected")),
                "stop" => debouncer.stop(),
                "dispose" => debouncer.dispose(),
                "fireAll" => scheduler.fire_all(),
                other => panic!("unknown debouncer op {other}"),
            }
            snapshots.push(json!({
                "reportedConnected": debouncer.reported_connected(),
                "activeTimers": scheduler.active_count(),
                "events": lock(&events).len(),
            }));
        }

        let delays_json: Vec<Value> = scheduler
            .scheduled_seconds()
            .into_iter()
            .map(Value::from)
            .collect();
        let event_json: Vec<Value> = lock(&events).iter().cloned().map(Value::String).collect();
        let actual = json!({
            "scheduledDelaysSeconds": delays_json,
            "events": event_json,
            "reportedConnected": debouncer.reported_connected(),
            "activeTimers": scheduler.active_count(),
            "snapshots": snapshots,
        });
        for key in [
            "scheduledDelaysSeconds",
            "events",
            "reportedConnected",
            "activeTimers",
            "snapshots",
        ] {
            assert_json_eq(&actual[key], &case[key], &format!("{name} {key}"));
        }
        debouncer.dispose();
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn versioned_list_golden_is_replayed() {
    let expected = golden_expected("versioned-list");
    for item in expected["readVersion"].as_array().expect("readVersion") {
        let input = item["input"].as_str().expect("input");
        let want = item["version"].as_i64().expect("version");
        assert_eq!(i64::from(read_version(input)), want, "{input:?}");
    }

    for case in expected["reads"].as_array().expect("reads") {
        let name = text(case, "name");
        let json = text(case, "json");
        let result: ReadResult<AudioGuardJournalEntry> = read_list(json);
        assert_eq!(result.ok, bool_of(case, "ok"), "{name} ok");
        assert_eq!(
            i64::from(result.version),
            case["version"].as_i64().expect("version"),
            "{name} version"
        );
        let problem = match &result.problem {
            Some(problem) => Value::String(problem.as_str().to_owned()),
            None => Value::Null,
        };
        assert_json_eq(&problem, &case["problem"], &format!("{name} problem"));
        assert_json_eq(
            &entry_snapshots(&result.entries),
            &case["entries"],
            &format!("{name} entries"),
        );
    }

    for case in expected["writes"].as_array().expect("writes") {
        let name = text(case, "name");
        let entries: Vec<AudioGuardJournalEntry> = case["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .map(entry_from_spec)
            .collect();
        let written = write_list(&entries).expect("write");
        let actual_json: Value = serde_json::from_str(&written).expect("parse written");
        let expected_json: Value =
            serde_json::from_str(text(case, "json")).expect("parse expected");
        assert_json_eq(&actual_json, &expected_json, &format!("{name} json"));

        let reread: ReadResult<AudioGuardJournalEntry> = read_list(&written);
        assert!(reread.ok, "{name} reread");
        assert_json_eq(
            &entry_snapshots(&reread.entries),
            &entry_snapshots(&entries),
            &format!("{name} reread entries"),
        );
    }
}

#[test]
fn golden_inventory_covers_all_fpm_audio_behaviours() {
    let expected: BTreeMap<&str, usize> = [
        ("audio-facts", 1),
        ("audio-guard-autostart", 1),
        ("audio-guard-hotkey", 1),
        ("audio-guard-tray", 1),
        ("audio-rules-actions", 1),
        ("audio-rules-power", 1),
        ("battery-reader", 1),
        ("quiet-hours", 1),
        ("controller-blocked-journal", 1),
        ("controller-cap", 1),
        ("controller-coexistence", 1),
        ("controller-disable-dispose", 1),
        ("controller-failures", 1),
        ("controller-lifecycle", 1),
        ("controller-mute", 1),
        ("controller-ownership", 1),
        ("controller-pause", 1),
        ("controller-recovery", 1),
        ("controller-restore", 1),
        ("controller-session-guard", 1),
        ("controller-session-mute", 1),
        ("controller-session-recovery", 1),
        ("controller-settings", 1),
        ("debouncer", 1),
        ("guardian-name", 1),
        ("journal-file", 1),
        ("journal-file-blocked", 1),
        ("versioned-list", 1),
    ]
    .into_iter()
    .collect();
    let actual: BTreeMap<String, usize> = golden_behaviours().into_iter().collect();
    let expected: BTreeMap<String, usize> = expected
        .into_iter()
        .map(|(name, count)| (name.to_owned(), count))
        .collect();
    assert_eq!(actual, expected);
}
