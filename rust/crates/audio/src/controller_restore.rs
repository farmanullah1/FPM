// SPDX-License-Identifier: GPL-3.0-or-later
//! Volume cap and restore logic for Audio Guard (port of C# AudioGuardController.Cap.cs
//! and the restore half of AudioGuardController.cs).

use std::collections::HashSet;

use crate::controller::{AudioGuardController, ControllerInner, lock};
use crate::controller_mute::{
    can_act_locked, new_journal_id, recover_journal_locked, remove_entry_locked,
    remove_owned_entry_locked,
};
use crate::models::{AudioGuardJournalEntry, AudioGuardState};
use crate::options::Effects;

const VOLUME_TOLERANCE_PERCENT: f32 = 0.5;

impl AudioGuardController {
    /// Caps the endpoint at `cap_percent` after journaling ownership. False when it did not act.
    #[must_use]
    pub fn cap_speaker(&self, reason: &str, endpoint_id: &str, cap_percent: f32) -> bool {
        let (acted, effects, observer) = {
            let mut state = lock(&self.inner);
            let mut effects = Effects::default();
            let mut acted = false;
            if !state.disposed && can_act_locked(&mut state, &mut effects) {
                acted =
                    cap_endpoint_locked(&mut state, reason, endpoint_id, cap_percent, &mut effects);
            }
            (acted, effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
        acted
    }

    /// Restores one journal entry or every entry, never overwriting manual changes.
    pub fn restore(&self, journal_id: Option<&str>) {
        let (effects, observer) = {
            let mut state = lock(&self.inner);
            if state.disposed {
                return;
            }
            let mut effects = Effects::default();
            let targets = target_entries_locked(&state, journal_id);
            if targets.is_empty() {
                return;
            }
            if state.state == AudioGuardState::Off {
                state.session_controller.start();
                for entry in &targets {
                    restore_entry_locked(&mut state, entry, &mut effects);
                }
                state.session_controller.stop();
            } else {
                for entry in &targets {
                    restore_entry_locked(&mut state, entry, &mut effects);
                }
            }
            if state.state == AudioGuardState::MutedByFpm && state.active_entries.is_empty() {
                state.state = AudioGuardState::Watching;
                effects.states.push(state.state);
            }
            (effects, state.observer.clone())
        };
        effects.flush(observer.as_ref());
    }
}

pub(crate) fn restore_with_temporary_session_locked(
    state: &mut ControllerInner,
    effects: &mut Effects,
) {
    state.session_controller.start();
    recover_journal_locked(state, effects, |_| true);
    state.session_controller.stop();
}
#[allow(clippy::cast_possible_truncation)]
fn whole_percent(value: f32) -> String {
    format!("{}", f64::from(value).round() as i64)
}

fn cap_endpoint_locked(
    state: &mut ControllerInner,
    reason: &str,
    endpoint_id: &str,
    cap_percent: f32,
    effects: &mut Effects,
) -> bool {
    if endpoint_id.trim().is_empty() {
        effects
            .events
            .push("Skipped volume cap: endpoint id unavailable".to_owned());
        return false;
    }
    let cap = cap_percent.clamp(0.0, 100.0);
    let Some(previous) = state.endpoint_controller.get_state(endpoint_id) else {
        effects.events.push(format!(
            "Skipped volume cap: endpoint {endpoint_id} unavailable"
        ));
        return false;
    };
    if previous.is_muted {
        effects.events.push(format!(
            "Skipped volume cap: endpoint {endpoint_id} is muted"
        ));
        return false;
    }
    if previous.volume_percent <= cap {
        effects.events.push(format!(
            "Skipped volume cap: endpoint {endpoint_id} is already at or below {}%",
            whole_percent(cap)
        ));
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
        target_volume_percent: Some(cap),
    };
    if !state.journal.try_add(&entry) {
        effects
            .events
            .push("Skipped volume cap: ownership journal could not be written".to_owned());
        return false;
    }
    if !state.endpoint_controller.set_volume(endpoint_id, cap) {
        let _ = state.journal.try_remove(&entry.journal_id);
        effects.events.push(format!(
            "Skipped volume cap: endpoint {endpoint_id} volume change failed"
        ));
        return false;
    }

    state.active_entries.push(entry);
    if state.state != AudioGuardState::MutedByFpm {
        state.state = AudioGuardState::MutedByFpm;
        effects.states.push(state.state);
    }
    effects.events.push(format!(
        "Capped {endpoint_id} at {}%: {reason}",
        whole_percent(cap)
    ));
    true
}

fn target_entries_locked(
    state: &ControllerInner,
    journal_id: Option<&str>,
) -> Vec<AudioGuardJournalEntry> {
    let journal_entries = state.journal.entries();
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for entry in state.active_entries.iter().chain(journal_entries.iter()) {
        if let Some(filter) = journal_id
            && !filter.is_empty()
            && entry.journal_id != filter
        {
            continue;
        }
        if seen.insert(entry.journal_id.clone()) {
            targets.push(entry.clone());
        }
    }
    targets
}

pub(crate) fn restore_entry_locked(
    state: &mut ControllerInner,
    entry: &AudioGuardJournalEntry,
    effects: &mut Effects,
) {
    if entry.is_session {
        let session = state
            .session_controller
            .enumerate_sessions()
            .into_iter()
            .find(|candidate| candidate.id == entry.endpoint_id);
        let Some(session) = session else {
            remove_entry_locked(state, entry);
            effects.events.push(format!(
                "Restore skipped for session {}: session ended or unavailable",
                entry.endpoint_id
            ));
            return;
        };
        if !is_still_owned(entry, session.is_muted, session.volume_percent) {
            remove_entry_locked(state, entry);
            effects.events.push(format!(
                "Restore skipped for session {}: user changed it meanwhile",
                entry.endpoint_id
            ));
            return;
        }
        if state.session_controller.restore_session(
            &entry.endpoint_id,
            entry.was_muted,
            entry.previous_volume_percent,
        ) {
            remove_entry_locked(state, entry);
            effects.events.push(format!(
                "Restored session {}: {}",
                entry.endpoint_id, entry.reason
            ));
        } else {
            effects
                .events
                .push(format!("Restore failed for session {}", entry.endpoint_id));
        }
        return;
    }

    let Some(current) = state.endpoint_controller.get_state(&entry.endpoint_id) else {
        effects.events.push(format!(
            "Restore skipped for {}: endpoint unavailable",
            entry.endpoint_id
        ));
        return;
    };
    if !is_still_owned(entry, current.is_muted, current.volume_percent) {
        remove_entry_locked(state, entry);
        effects.events.push(format!(
            "Restore skipped for {}: user changed it meanwhile",
            entry.endpoint_id
        ));
        return;
    }
    if state.endpoint_controller.restore(
        &entry.endpoint_id,
        entry.was_muted,
        entry.previous_volume_percent,
    ) {
        remove_entry_locked(state, entry);
        effects
            .events
            .push(format!("Restored {}: {}", entry.endpoint_id, entry.reason));
    } else {
        effects
            .events
            .push(format!("Restore failed for {}", entry.endpoint_id));
    }
}

fn is_still_owned(
    entry: &AudioGuardJournalEntry,
    current_muted: bool,
    current_volume_percent: f32,
) -> bool {
    match entry.target_volume_percent {
        Some(target) => {
            current_muted == entry.was_muted
                && (current_volume_percent - target).abs() <= VOLUME_TOLERANCE_PERCENT
        }
        None => {
            current_muted
                && (current_volume_percent - entry.previous_volume_percent).abs()
                    <= VOLUME_TOLERANCE_PERCENT
        }
    }
}
