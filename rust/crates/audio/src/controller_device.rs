// SPDX-License-Identifier: GPL-3.0-or-later
//! Debounced device-event handling for [`AudioGuardController`] (port of C#
//! `AudioGuardController.Device.cs`).

use std::sync::{Arc, Mutex};

use crate::controller::{
    ControllerInner, lock, restore_after_reconnect_locked, schedule_delayed_restore,
};
use crate::controller_mute::{can_act_locked, mute_endpoint_locked};
use crate::models::AudioGuardState;
use crate::options::Effects;
use crate::timer::TimerScheduler;

pub(crate) fn handle_disconnected(inner: &Arc<Mutex<ControllerInner>>, reason: &str) {
    let (effects, observer) = {
        let mut state = lock(inner);
        if state.disposed || state.state == AudioGuardState::Off {
            return;
        }
        let mut effects = Effects::default();
        if state.auto_mute_on_disconnect && can_act_locked(&mut state, &mut effects) {
            let endpoint_id = state.device_watcher.default_playback_endpoint_id();
            match endpoint_id {
                Some(id) if !id.is_empty() => {
                    mute_endpoint_locked(&mut state, reason, &id, &mut effects);
                }
                _ => effects
                    .events
                    .push("Skipped mute: default playback endpoint unavailable".to_owned()),
            }
        }
        (effects, state.observer.clone())
    };
    effects.flush(observer.as_ref());
}

pub(crate) fn handle_reconnected(inner: &Arc<Mutex<ControllerInner>>, reason: &str) {
    let mut effects = Effects::default();
    let mut delayed: Option<(Arc<dyn TimerScheduler>, i32)> = None;
    let observer;
    {
        let mut state = lock(inner);
        if state.disposed
            || !matches!(
                state.state,
                AudioGuardState::Watching | AudioGuardState::MutedByFpm
            )
        {
            return;
        }
        let delay_seconds = if state.restore_on_reconnect {
            state.restore_delay_seconds
        } else {
            effects.events.push(format!(
                "Earphones reconnected: {reason} (automatic restore is off)"
            ));
            -1
        };
        if delay_seconds == 0 {
            restore_after_reconnect_locked(&mut state, reason, &mut effects);
        } else if delay_seconds > 0 {
            delayed = Some((Arc::clone(&state.scheduler), delay_seconds));
        }
        observer = state.observer.clone();
    }
    if let Some((scheduler, delay_seconds)) = delayed {
        schedule_delayed_restore(inner, &scheduler, delay_seconds, reason);
        return;
    }
    effects.flush(observer.as_ref());
}

pub(crate) fn restore_after_delay(inner: &Arc<Mutex<ControllerInner>>, reason: &str) {
    let (effects, observer) = {
        let mut state = lock(inner);
        if state.disposed
            || !state.restore_on_reconnect
            || !matches!(
                state.state,
                AudioGuardState::Watching | AudioGuardState::MutedByFpm
            )
        {
            return;
        }
        let mut effects = Effects::default();
        restore_after_reconnect_locked(&mut state, reason, &mut effects);
        (effects, state.observer.clone())
    };
    effects.flush(observer.as_ref());
}
