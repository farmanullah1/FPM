// SPDX-License-Identifier: GPL-3.0-or-later
//! JSON scenario runner mirroring `AudioGuardGoldenScenarioRunner.cs` (card V10-R4-01).
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fpm_audio::{
    AudioEndpoint, AudioGuardController, AudioGuardJournal, AudioGuardObserver, AudioLogger,
    ControllerOptions, DeviceWatcher, EndpointController, GuardianProbe, SessionController,
    SystemTimerScheduler, journal_path,
};
use serde_json::{Map, Value, json};
use tempfile::TempDir;

use super::fakes::{
    FakeDeviceWatcher, FakeEndpointController, FakeGuardianProbe, FakeSessionController,
    RecordingObserver, TestLogger,
};
use super::scenario_run::apply_failure;
pub use super::scenario_run::run_case;
use super::support::{
    FixedClock, bool_of, entry_from_spec, entry_snapshots, f32_of, i32_of, num, session_from_value,
    strings, text,
};

fn empty_object() -> Value {
    Value::Object(Map::new())
}

pub struct Harness {
    pub(super) temp: TempDir,
    journal_path: PathBuf,
    endpoints: Arc<FakeEndpointController>,
    sessions: Arc<FakeSessionController>,
    watcher: Arc<FakeDeviceWatcher>,
    guardian: Arc<FakeGuardianProbe>,
    logger: Arc<TestLogger>,
    observer: Arc<RecordingObserver>,
    pub controller: AudioGuardController,
}

fn default_playback_from(setup: &Value) -> Option<String> {
    if setup.get("defaultPlaybackEndpointId").is_some() {
        setup
            .get("defaultPlaybackEndpointId")
            .and_then(Value::as_str)
            .map(str::to_owned)
    } else {
        Some("speaker".to_owned())
    }
}

fn add_endpoint_list(watcher: &FakeDeviceWatcher, items: &[Value]) {
    for item in items {
        watcher.add_endpoint(AudioEndpoint {
            id: text(item, "id").to_owned(),
            friendly_name: item
                .get("friendlyName")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            is_playback: bool_of(item, "isPlayback"),
            is_bluetooth: bool_of(item, "isBluetooth"),
            is_default_playback: bool_of(item, "isDefaultPlayback"),
            is_default_capture: bool_of(item, "isDefaultCapture"),
        });
    }
}

fn seed_journal(journal_path: &Path, setup: &Value) {
    if let Some(initial) = setup.get("journalInitialText").and_then(Value::as_str) {
        if let Some(parent) = journal_path.parent() {
            fs::create_dir_all(parent).expect("journal parent");
        }
        fs::write(journal_path, initial.as_bytes()).expect("journal seed text");
    } else if let Some(items) = setup.get("journalInitialEntries").and_then(Value::as_array) {
        let seed = AudioGuardJournal::new(journal_path.to_path_buf(), None);
        for item in items {
            seed.try_add(&entry_from_spec(item));
        }
    }
}

impl Harness {
    pub(super) fn new(setup: &Value) -> Self {
        let temp = tempfile::tempdir().expect("temp dir");
        let journal_path = journal_path(temp.path());
        let endpoints = Arc::new(FakeEndpointController::new());
        let sessions = Arc::new(FakeSessionController::new());
        let watcher = Arc::new(FakeDeviceWatcher::new());
        watcher.set_default_playback(default_playback_from(setup).as_deref());
        watcher.set_connected(bool_of(setup, "watcherConnected"));
        let guardian = Arc::new(FakeGuardianProbe::new(bool_of(setup, "guardianRunning")));

        if let Some(items) = setup.get("endpoints").and_then(Value::as_array) {
            for item in items {
                endpoints.set_endpoint(
                    text(item, "id"),
                    bool_of(item, "muted"),
                    f32_of(item, "volumePercent"),
                );
            }
        }
        if let Some(items) = setup.get("endpointList").and_then(Value::as_array) {
            add_endpoint_list(&watcher, items);
        }
        if let Some(items) = setup.get("sessions").and_then(Value::as_array) {
            for item in items {
                sessions.add_session(session_from_value(item));
            }
        }
        seed_journal(&journal_path, setup);
        if let Some(items) = setup.get("failures").and_then(Value::as_array) {
            for item in items {
                apply_failure(
                    &endpoints,
                    &sessions,
                    text(item, "target"),
                    text(item, "id"),
                    bool_of(item, "fail"),
                );
            }
        }

        let logger = Arc::new(TestLogger::new());
        let observer = Arc::new(RecordingObserver::new());
        let options = ControllerOptions {
            logger: Some(logger.clone() as Arc<dyn AudioLogger>),
            clock: Arc::new(FixedClock),
            scheduler: Arc::new(SystemTimerScheduler),
            meeting_guard_enabled: bool_of(setup, "meetingGuardEnabled"),
            observer: Some(observer.clone() as Arc<dyn AudioGuardObserver>),
        };
        let controller = AudioGuardController::new(
            journal_path.clone(),
            endpoints.clone() as Arc<dyn EndpointController>,
            sessions.clone() as Arc<dyn SessionController>,
            watcher.clone() as Arc<dyn DeviceWatcher>,
            guardian.clone() as Arc<dyn GuardianProbe>,
            options,
        );
        if let Some(value) = setup.get("restoreOnReconnect").and_then(Value::as_bool) {
            controller.set_restore_on_reconnect(value);
        }
        if let Some(value) = setup.get("restoreDelaySeconds").and_then(Value::as_i64) {
            controller.set_restore_delay_seconds(i32::try_from(value).unwrap_or(0));
        }
        if let Some(value) = setup.get("autoMuteOnDisconnect").and_then(Value::as_bool) {
            controller.set_auto_mute_on_disconnect(value);
        }
        Self {
            temp,
            journal_path,
            endpoints,
            sessions,
            watcher,
            guardian,
            logger,
            observer,
            controller,
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn execute(&self, step: &Value) -> Value {
        let action = text(step, "action");
        match action {
            "startFromSettings" => {
                self.controller
                    .start_from_settings(bool_of(step, "enabled"));
                Value::Null
            }
            "enable" => {
                self.controller.enable();
                Value::Null
            }
            "disable" => {
                self.controller.disable();
                Value::Null
            }
            "recoverPending" => {
                self.controller.recover_pending();
                Value::Null
            }
            "pause" => {
                self.controller.pause();
                Value::Null
            }
            "resume" => {
                self.controller.resume();
                Value::Null
            }
            "dispose" => {
                self.controller.dispose();
                Value::Null
            }
            "muteSpeaker" => Value::Bool(
                self.controller
                    .mute_speaker(text(step, "reason"), text(step, "endpointId")),
            ),
            "muteApp" => Value::Bool(
                self.controller
                    .mute_app(text(step, "processName"), text(step, "reason")),
            ),
            "capSpeaker" => Value::Bool(self.controller.cap_speaker(
                text(step, "reason"),
                text(step, "endpointId"),
                f32_of(step, "capPercent"),
            )),
            "restore" => {
                self.controller
                    .restore(step.get("journalId").and_then(Value::as_str));
                Value::Null
            }
            "raiseDisconnected" => {
                self.watcher.raise_disconnected(text(step, "reason"));
                Value::Null
            }
            "raiseReconnected" => {
                self.watcher.raise_reconnected(text(step, "reason"));
                Value::Null
            }
            "setEndpoint" => {
                self.endpoints.set_endpoint(
                    text(step, "id"),
                    bool_of(step, "muted"),
                    f32_of(step, "volumePercent"),
                );
                Value::Null
            }
            "removeEndpoint" => {
                self.endpoints.remove_endpoint(text(step, "id"));
                Value::Null
            }
            "setDefaultPlayback" => {
                self.watcher
                    .set_default_playback(step.get("endpointId").and_then(Value::as_str));
                Value::Null
            }
            "setGuardianRunning" => {
                self.guardian.set_running(bool_of(step, "value"));
                Value::Null
            }
            "setMeetingGuard" => {
                self.controller
                    .set_meeting_guard_enabled(bool_of(step, "value"));
                Value::Null
            }
            "setRestoreOnReconnect" => {
                self.controller
                    .set_restore_on_reconnect(bool_of(step, "value"));
                Value::Null
            }
            "setRestoreDelaySeconds" => {
                self.controller
                    .set_restore_delay_seconds(i32_of(step, "value"));
                Value::Null
            }
            "setAutoMuteOnDisconnect" => {
                self.controller
                    .set_auto_mute_on_disconnect(bool_of(step, "value"));
                Value::Null
            }
            "setSession" => {
                self.sessions.set_session(
                    text(step, "id"),
                    bool_of(step, "muted"),
                    f32_of(step, "volumePercent"),
                    step.get("activeCapture").and_then(Value::as_bool),
                );
                Value::Null
            }
            "addSession" => {
                self.sessions.add_session(session_from_value(step));
                Value::Null
            }
            "removeSession" => {
                self.sessions.remove_session(text(step, "id"));
                Value::Null
            }
            "setFailure" => {
                apply_failure(
                    &self.endpoints,
                    &self.sessions,
                    text(step, "target"),
                    text(step, "id"),
                    bool_of(step, "fail"),
                );
                Value::Null
            }
            other => panic!("unknown controller action {other}"),
        }
    }

    pub(super) fn snapshot(&self, results: &[Value]) -> Value {
        let endpoints = endpoint_snapshots(&self.endpoints);
        let sessions = session_snapshots(&self.sessions);
        let logs = strings(&self.logger.errors());
        let states: Vec<Value> = self
            .observer
            .states()
            .into_iter()
            .map(|state| Value::String(state.as_str().to_owned()))
            .collect();
        let events = strings(&self.observer.events());
        let warnings = strings(&self.observer.warnings());
        let active_entries = entry_snapshots(&self.controller.active_entries());
        let journal = AudioGuardJournal::new(self.journal_path.clone(), None);
        let journal_entries = entry_snapshots(&journal.entries());
        let is_journal_blocked = self.controller.is_journal_blocked();
        let has_pending_recovery = self.controller.has_pending_recovery();
        let journal_exists = self.journal_path.exists();
        let sessions_started = self.sessions.is_started();

        json!({
            "stepResults": results,
            "state": self.controller.state().as_str(),
            "states": states,
            "events": events,
            "warnings": warnings,
            "logs": logs,
            "activeEntries": active_entries,
            "journalEntries": journal_entries,
            "isJournalBlocked": is_journal_blocked,
            "hasPendingRecovery": has_pending_recovery,
            "meetingGuardEnabled": self.controller.meeting_guard_enabled(),
            "restoreOnReconnect": self.controller.restore_on_reconnect(),
            "restoreDelaySeconds": self.controller.restore_delay_seconds(),
            "autoMuteOnDisconnect": self.controller.auto_mute_on_disconnect(),
            "journalExists": journal_exists,
            "endpoints": endpoints,
            "sessions": sessions,
            "sessionsStarted": sessions_started,
            "calls": self.call_snapshot(),
        })
    }

    fn call_snapshot(&self) -> Value {
        json!({
            "endpoint": {
                "getState": self.endpoints.get_state_calls(),
                "mute": self.endpoints.mute_calls(),
                "restore": self.endpoints.restore_calls(),
                "setVolume": self.endpoints.set_volume_calls(),
                "total": self.endpoints.total_calls(),
            },
            "session": {
                "start": self.sessions.start_calls(),
                "stop": self.sessions.stop_calls(),
                "dispose": self.sessions.dispose_calls(),
                "enumerate": self.sessions.enumerate_calls(),
                "mute": self.sessions.mute_calls(),
                "restore": self.sessions.restore_calls(),
                "total": self.sessions.total_calls(),
            },
            "watcher": {
                "start": self.watcher.start_calls(),
                "stop": self.watcher.stop_calls(),
                "dispose": self.watcher.dispose_calls(),
                "defaultPlayback": self.watcher.default_playback_calls(),
            },
            "guardian": self.guardian.calls(),
        })
    }
}

fn endpoint_snapshots(endpoints: &FakeEndpointController) -> Vec<Value> {
    endpoints
        .endpoint_ids()
        .into_iter()
        .map(|id| {
            let state = endpoints.peek(&id);
            json!({
                "id": state.endpoint_id,
                "isMuted": state.is_muted,
                "volumePercent": num(state.volume_percent),
            })
        })
        .collect()
}

fn session_snapshots(sessions: &FakeSessionController) -> Vec<Value> {
    sessions
        .sessions()
        .into_iter()
        .map(|session| {
            json!({
                "id": session.id,
                "processName": session.process_name,
                "isMuted": session.is_muted,
                "volumePercent": num(session.volume_percent),
                "hasActiveCapture": session.has_active_capture,
            })
        })
        .collect()
}
