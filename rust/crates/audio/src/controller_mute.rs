// SPDX-License-Identifier: GPL-3.0-or-later
//! Mute and per-app mute logic for [`AudioGuardController`] (port of C#
//! `AudioGuardController.Mute.cs`).

use std::collections::HashSet;

use uuid::Uuid;

use crate::controller::{AudioGuardController, ControllerInner, lock, warn_once_locked};
use crate::controller_restore::restore_entry_locked;
use crate::models::{AudioGuardJournalEntry, AudioGuardState, AudioSession};
use crate::options::Effects;

impl AudioGuardController {
    /// Mutes the speaker endpoint after journaling ownership. False when it did not act.
    #[must_use]
    pub fn mute_speaker(&self, reason: &str, endpoint_id: &str) -> bool {
        let (acted, effects, observer) = {
            let mut state = lock(&self.inner);
            let mut effects = Effects::default();
            let mut acted = false;
            if !state.disposed && can_act_locked(&mut state, &mut effects) {
                acted = mute_endpoint_locked(&mut state, reason, endpoint_id, &mut effects);
            }
            (acted, effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
        acted
    }

    /// Per-app mode: mutes matching render sessions after the meeting guard check.
    #[must_use]
    pub fn mute_app(&self, process_name: &str, reason: &str) -> bool {
        let (acted, effects, observer) = {
            let mut state = lock(&self.inner);
            let mut effects = Effects::default();
            let mut acted = false;
            if !state.disposed && can_act_locked(&mut state, &mut effects) {
                acted = mute_app_locked(&mut state, process_name, reason, &mut effects);
            }
            (acted, effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
        acted
    }
}

pub(crate) fn can_act_locked(state: &mut ControllerInner, effects: &mut Effects) -> bool {
    if !matches!(
        state.state,
        AudioGuardState::Watching | AudioGuardState::MutedByFpm
    ) {
        return false;
    }
    if state.guardian_probe.is_running() {
        warn_once_locked(state, effects);
        if state.state != AudioGuardState::Paused {
            state.state = AudioGuardState::Paused;
            effects.states.push(state.state);
        }
        effects
            .events
            .push("Skipped mute: another audio guard is running".to_owned());
        return false;
    }
    true
}

pub(crate) fn recover_journal_locked(
    state: &mut ControllerInner,
    effects: &mut Effects,
    filter: impl Fn(&AudioGuardJournalEntry) -> bool,
) {
    let entries = state.journal.entries();
    for entry in entries.iter().filter(|entry| filter(entry)) {
        restore_entry_locked(state, entry, effects);
    }
}

pub(crate) fn new_journal_id() -> String {
    Uuid::new_v4().simple().to_string()
}

fn endpoint_label_locked(state: &ControllerInner, endpoint_id: &str) -> String {
    for endpoint in state.device_watcher.enumerate_endpoints() {
        if endpoint.is_playback && endpoint.id == endpoint_id {
            let name = endpoint.friendly_name;
            if !name.trim().is_empty() && !name.eq_ignore_ascii_case("Unavailable") {
                return name;
            }
            break;
        }
    }
    "the default speaker".to_owned()
}

pub(crate) fn mute_endpoint_locked(
    state: &mut ControllerInner,
    reason: &str,
    endpoint_id: &str,
    effects: &mut Effects,
) -> bool {
    if endpoint_id.trim().is_empty() {
        effects
            .events
            .push("Skipped mute: endpoint id unavailable".to_owned());
        return false;
    }
    let label = endpoint_label_locked(state, endpoint_id);
    let Some(previous) = state.endpoint_controller.get_state(endpoint_id) else {
        effects
            .events
            .push(format!("Skipped mute: {label} unavailable"));
        return false;
    };
    if previous.is_muted {
        effects
            .events
            .push(format!("Skipped mute: {label} is already muted"));
        return false;
    }
    if previous.volume_percent <= 0.0 {
        effects
            .events
            .push(format!("Skipped mute: {label} is silent"));
        return false;
    }

    remove_owned_entry_locked(state, endpoint_id, false, true);
    let entry = AudioGuardJournalEntry {
        journal_id: new_journal_id(),
        endpoint_id: endpoint_id.to_owned(),
        was_muted: previous.is_muted,
        previous_volume_percent: previous.volume_percent,
        reason: reason.to_owned(),
        recorded_at: state.clock.now(),
        is_session: false,
        target_volume_percent: None,
    };
    if !state.journal.try_add(&entry) {
        effects
            .events
            .push("Skipped mute: ownership journal could not be written".to_owned());
        return false;
    }
    if !state.endpoint_controller.mute(endpoint_id) {
        let _ = state.journal.try_remove(&entry.journal_id);
        effects
            .events
            .push(format!("Skipped mute: {label} mute failed"));
        return false;
    }

    state.active_entries.push(entry);
    if state.state != AudioGuardState::MutedByFpm {
        state.state = AudioGuardState::MutedByFpm;
        effects.states.push(state.state);
    }
    effects.events.push(format!("Muted {label}: {reason}"));
    true
}

fn mute_app_locked(
    state: &mut ControllerInner,
    process_name: &str,
    reason: &str,
    effects: &mut Effects,
) -> bool {
    if process_name.trim().is_empty() {
        effects
            .events
            .push("Skipped app mute: process name unavailable".to_owned());
        return false;
    }
    let sessions = state.session_controller.enumerate_sessions();
    let matching: Vec<AudioSession> = sessions
        .into_iter()
        .filter(|session| {
            !session.id.is_empty() && session.process_name.eq_ignore_ascii_case(process_name)
        })
        .collect();
    if matching.is_empty() {
        effects.events.push(format!(
            "Skipped app mute: no active session for {process_name}"
        ));
        return false;
    }
    if state.meeting_guard_enabled && matching.iter().any(|session| session.has_active_capture) {
        effects.events.push(format!(
            "Skipped app mute for {process_name}: meeting guard capture active"
        ));
        return false;
    }

    let mut acted = false;
    for session in &matching {
        if session.is_muted {
            continue;
        }
        if state
            .active_entries
            .iter()
            .any(|entry| entry.is_session && entry.endpoint_id == session.id)
        {
            remove_owned_entry_locked(state, &session.id, true, true);
        }
        let entry = AudioGuardJournalEntry {
            journal_id: new_journal_id(),
            endpoint_id: session.id.clone(),
            was_muted: session.is_muted,
            previous_volume_percent: session.volume_percent,
            reason: reason.to_owned(),
            recorded_at: state.clock.now(),
            is_session: true,
            target_volume_percent: None,
        };
        if !state.journal.try_add(&entry) {
            effects
                .events
                .push("Skipped mute: ownership journal could not be written".to_owned());
            continue;
        }
        if !state.session_controller.mute_session(&session.id) {
            let _ = state.journal.try_remove(&entry.journal_id);
            effects.events.push(format!(
                "Skipped app mute: session {} mute failed",
                session.id
            ));
            continue;
        }
        state.active_entries.push(entry);
        acted = true;
        effects
            .events
            .push(format!("Muted app {process_name}: {reason}"));
    }
    if acted && state.state != AudioGuardState::MutedByFpm {
        state.state = AudioGuardState::MutedByFpm;
        effects.states.push(state.state);
    }
    acted
}

pub(crate) fn remove_owned_entry_locked(
    state: &mut ControllerInner,
    target_id: &str,
    is_session: bool,
    remove_from_journal: bool,
) {
    let journal_entries = state.journal.entries();
    let mut seen = HashSet::new();
    let mut matches = Vec::new();
    for entry in state
        .active_entries
        .iter()
        .chain(journal_entries.iter())
        .filter(|entry| entry.is_session == is_session && entry.endpoint_id == target_id)
    {
        if seen.insert(entry.journal_id.clone()) {
            matches.push(entry.clone());
        }
    }
    for entry in matches {
        if remove_from_journal {
            let _ = state.journal.try_remove(&entry.journal_id);
        }
        state
            .active_entries
            .retain(|candidate| candidate.journal_id != entry.journal_id);
    }
}

pub(crate) fn remove_entry_locked(state: &mut ControllerInner, entry: &AudioGuardJournalEntry) {
    let _ = state.journal.try_remove(&entry.journal_id);
    state
        .active_entries
        .retain(|candidate| candidate.journal_id != entry.journal_id);
}
