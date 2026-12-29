// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R4-02 Audio Guard rule coordinator golden vectors.

use std::sync::{Arc, Mutex, MutexGuard};

use fpm_audio::{
    AudioGuardController, AudioGuardFactSource, AudioGuardMode, AudioQuietHours,
    AudioRuleCoordinator, AudioRuleOptions, DeviceWatcher, EndpointController, PowerWatcher,
    SessionController, journal_path,
};
use fpm_rules::{RuleEngine, parse_rule_file};
use serde_json::{Map, Value, json};
use tempfile::TempDir;

use crate::common::fakes::{
    FakeDeviceWatcher, FakeEndpointController, FakeGuardianProbe, FakeSessionController,
};
use crate::common::fakes_power::{
    FakeAudioClock, FakeBatteryReader, FakeMediaKeySender, FakePowerWatcher,
};
use crate::common::support::{assert_json_eq, bool_of, f32_of, golden_expected, i32_of, text};
use crate::golden_rule_support::{read_battery, read_power};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn bool_text(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

fn volume_text(value: f32) -> String {
    let formatted = format!("{value:.3}");
    formatted
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

struct Harness {
    _temp: TempDir,
    endpoints: Arc<FakeEndpointController>,
    sessions: Arc<FakeSessionController>,
    watcher: Arc<FakeDeviceWatcher>,
    power: Arc<FakePowerWatcher>,
    media: Arc<FakeMediaKeySender>,
    notifications: Arc<Mutex<Vec<String>>>,
    controller: Arc<AudioGuardController>,
    coordinator: AudioRuleCoordinator,
}

impl Harness {
    #[allow(clippy::too_many_lines)]
    fn new(setup: &Value) -> Self {
        let temp = tempfile::tempdir().expect("temp dir");
        let path = journal_path(temp.path());
        let endpoints = Arc::new(FakeEndpointController::new());
        for item in setup["endpoints"].as_array().expect("endpoints") {
            endpoints.set_endpoint(
                text(item, "id"),
                bool_of(item, "muted"),
                f32_of(item, "volumePercent"),
            );
        }
        let sessions = Arc::new(FakeSessionController::new());
        if let Some(items) = setup.get("sessions").and_then(Value::as_array) {
            for item in items {
                sessions.add_session(fpm_audio::AudioSession {
                    id: text(item, "id").to_owned(),
                    process_id: 42,
                    process_name: text(item, "processName").to_owned(),
                    endpoint_id: "speaker".to_owned(),
                    is_muted: bool_of(item, "muted"),
                    volume_percent: f32_of(item, "volumePercent"),
                    has_active_capture: bool_of(item, "activeCapture"),
                });
            }
        }
        let watcher = Arc::new(FakeDeviceWatcher::new());
        watcher.set_default_playback(Some("speaker"));
        watcher.set_connected(
            setup
                .get("connected")
                .and_then(Value::as_bool)
                .unwrap_or(true),
        );
        let guardian = Arc::new(FakeGuardianProbe::new(false));
        let power = Arc::new(FakePowerWatcher::new(read_power(&setup["power"])));
        let battery = Arc::new(match setup.get("battery") {
            Some(value) if value.is_object() => FakeBatteryReader::new(read_battery(value)),
            _ => FakeBatteryReader::unavailable(),
        });
        let quiet = match setup.get("quietHours") {
            Some(value) if value.is_object() => {
                let days: Vec<i32> = value["days"]
                    .as_array()
                    .expect("days")
                    .iter()
                    .map(|day| i32::try_from(day.as_i64().unwrap_or(0)).unwrap_or(0))
                    .collect();
                AudioQuietHours::new(
                    bool_of(value, "enabled"),
                    u16::try_from(i32_of(value, "start")).unwrap_or(0),
                    u16::try_from(i32_of(value, "end")).unwrap_or(0),
                    &days,
                )
            }
            _ => AudioQuietHours::disabled(),
        };
        let options_json = setup["options"].as_object().expect("options");
        let mode = match options_json.get("mode").and_then(Value::as_str) {
            Some("per-app") => AudioGuardMode::PerApp,
            _ => AudioGuardMode::WholeSystem,
        };
        let cap = options_json
            .get("safeVolumeCapPercent")
            .and_then(Value::as_f64)
            .map_or(40.0, |value| {
                value.to_string().parse::<f32>().unwrap_or(40.0)
            });
        let options = AudioRuleOptions {
            mode,
            safe_volume_cap_percent: cap,
            pause_media_on_disconnect: bool_of(&setup["options"], "pauseMediaOnDisconnect"),
            remember_volume_per_device: bool_of(&setup["options"], "rememberVolumePerDevice"),
            per_app_process_names: options_json
                .get("perAppProcessNames")
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                }),
        };
        let clock = Arc::new(FakeAudioClock::new(1_000_000.0, 5, 14 * 60 + 2));
        let controller = Arc::new(AudioGuardController::new(
            path,
            endpoints.clone() as Arc<dyn EndpointController>,
            sessions.clone() as Arc<dyn SessionController>,
            watcher.clone() as Arc<dyn DeviceWatcher>,
            guardian,
            fpm_audio::ControllerOptions::default(),
        ));
        let facts = Arc::new(AudioGuardFactSource::new(
            watcher.clone() as Arc<dyn DeviceWatcher>,
            sessions.clone() as Arc<dyn SessionController>,
            battery,
            power.clone() as Arc<dyn PowerWatcher>,
            quiet,
            clock.clone() as Arc<dyn fpm_audio::AudioClock>,
        ));
        let engine = RuleEngine::new(
            parse_rule_file(text(setup, "rules"))
                .expect("rules parse")
                .rules,
        );
        let media = Arc::new(FakeMediaKeySender::new());
        let notifications = Arc::new(Mutex::new(Vec::new()));
        let notify_target = Arc::clone(&notifications);
        let coordinator = AudioRuleCoordinator::new(
            engine,
            Arc::clone(&controller),
            power.clone() as Arc<dyn PowerWatcher>,
            watcher.clone() as Arc<dyn DeviceWatcher>,
            endpoints.clone() as Arc<dyn EndpointController>,
            facts,
            options,
            Some(media.clone() as Arc<dyn fpm_audio::MediaKeySender>),
            Some(Arc::new(move |message: &str| {
                lock(&notify_target).push(message.to_owned());
            })),
            clock,
        );
        Self {
            _temp: temp,
            endpoints,
            sessions,
            watcher,
            power,
            media,
            notifications,
            controller,
            coordinator,
        }
    }
}

fn snapshot(harness: &Harness, outcomes: &[String], test_outcome: Option<String>) -> Value {
    let endpoints: Vec<Value> = harness
        .endpoints
        .endpoint_ids()
        .into_iter()
        .map(|id| {
            let state = harness.endpoints.peek(&id);
            Value::String(format!(
                "{id}|{}|{}",
                bool_text(state.is_muted),
                volume_text(state.volume_percent)
            ))
        })
        .collect();
    let sessions: Vec<Value> = harness
        .sessions
        .sessions()
        .into_iter()
        .map(|session| {
            Value::String(format!(
                "{}|{}|{}",
                session.id,
                bool_text(session.is_muted),
                volume_text(session.volume_percent)
            ))
        })
        .collect();
    let entries: Vec<Value> = harness
        .controller
        .active_entries()
        .into_iter()
        .map(|entry| {
            let target = entry
                .target_volume_percent
                .map_or_else(String::new, volume_text);
            Value::String(format!(
                "{}|{}|{}|{}|{}|{}",
                entry.endpoint_id,
                bool_text(entry.is_session),
                bool_text(entry.was_muted),
                volume_text(entry.previous_volume_percent),
                target,
                entry.reason
            ))
        })
        .collect();
    let memory: Map<String, Value> = harness
        .coordinator
        .volume_memory()
        .into_iter()
        .map(|(id, volume)| (id, Value::String(volume_text(volume))))
        .collect();
    json!({
        "state": harness.controller.state().as_str(),
        "endpoints": endpoints,
        "sessions": sessions,
        "activeEntries": entries,
        "notifications": lock(&harness.notifications).clone(),
        "mediaCalls": harness.media.calls(),
        "volumeMemory": Value::Object(memory),
        "outcomes": outcomes,
        "testOutcome": test_outcome.map_or(Value::Null, Value::String),
    })
}

fn run_case(input: &Value) -> Value {
    let harness = Harness::new(&input["setup"]);
    let mut steps = Vec::new();
    for step in input["steps"].as_array().expect("steps") {
        let mut outcomes = Vec::new();
        let mut test_outcome = None;
        match text(step, "op") {
            "enable" => harness.controller.enable(),
            "pause" => harness.controller.pause(),
            "attach" => harness.coordinator.attach(),
            "detach" => harness.coordinator.detach(),
            "evaluateNow" => {
                outcomes = harness
                    .coordinator
                    .evaluate_now()
                    .into_iter()
                    .map(|outcome| {
                        format!(
                            "{}|{}|{}",
                            outcome.rule.id,
                            outcome.status.as_str(),
                            outcome.reason
                        )
                    })
                    .collect();
            }
            "testNow" => {
                test_outcome = harness
                    .coordinator
                    .test_now(text(step, "ruleId"))
                    .map(|outcome| {
                        format!(
                            "{}|{}|{}",
                            outcome.rule.id,
                            outcome.status.as_str(),
                            outcome.reason
                        )
                    });
            }
            "powerRaise" => {
                let snapshot = step.get("snapshot").map(read_power);
                harness.power.raise(text(step, "reason"), snapshot);
            }
            "disconnect" => {
                harness.watcher.set_connected(false);
                harness.watcher.raise_disconnected(text(step, "reason"));
            }
            "reconnect" => {
                harness.watcher.set_connected(true);
                harness.watcher.raise_reconnected(text(step, "reason"));
            }
            "setVolume" => {
                let id = text(step, "endpointId");
                let muted = harness.endpoints.peek(id).is_muted;
                harness
                    .endpoints
                    .set_endpoint(id, muted, f32_of(step, "volumePercent"));
            }
            "restoreAll" => harness.controller.restore(None),
            other => panic!("unknown rule op {other}"),
        }
        steps.push(Value::String(
            snapshot(&harness, &outcomes, test_outcome).to_string(),
        ));
    }
    harness.coordinator.dispose();
    harness.controller.dispose();
    json!({ "name": text(input, "name"), "steps": steps })
}

fn replay(behaviour: &str) {
    let expected = golden_expected(behaviour);
    let cases = expected["cases"].as_array().expect("cases");
    let results = expected["results"].as_array().expect("results");
    assert_eq!(cases.len(), results.len(), "{behaviour} result count");
    for (input, expected_result) in cases.iter().zip(results) {
        let name = text(input, "name");
        let actual = run_case(input);
        assert_eq!(text(&actual, "name"), name, "{behaviour} case order");
        let actual_steps = actual["steps"].as_array().expect("actual steps");
        let expected_steps = expected_result["steps"].as_array().expect("expected steps");
        assert_eq!(
            actual_steps.len(),
            expected_steps.len(),
            "{name} step count"
        );
        for (index, (actual_step, expected_step)) in
            actual_steps.iter().zip(expected_steps).enumerate()
        {
            let actual_value: Value =
                serde_json::from_str(actual_step.as_str().expect("actual step string"))
                    .expect("parse actual step");
            let expected_value: Value =
                serde_json::from_str(expected_step.as_str().expect("expected step string"))
                    .expect("parse expected step");
            assert_json_eq(
                &actual_value,
                &expected_value,
                &format!("{behaviour}/{name} step {index}"),
            );
        }
    }
}

#[test]
fn audio_rules_power_golden_is_replayed() {
    replay("audio-rules-power");
}

#[test]
fn audio_rules_actions_golden_is_replayed() {
    replay("audio-rules-actions");
}
