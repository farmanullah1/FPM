// SPDX-License-Identifier: GPL-3.0-or-later
//! Controller options and effect buffering for Audio Guard (card V10-R4-01).

use std::sync::Arc;

use crate::clock::{Clock, SystemClock};
use crate::models::AudioGuardState;
use crate::timer::{SystemTimerScheduler, TimerScheduler};
use crate::traits::{AudioGuardObserver, AudioLogger};

/// Options for [`crate::AudioGuardController::new`]; defaults match the C# constructor defaults.
pub struct ControllerOptions {
    /// Optional logger for journal failures.
    pub logger: Option<Arc<dyn AudioLogger>>,
    /// Timestamp source for journal entries.
    pub clock: Arc<dyn Clock>,
    /// Scheduler used for delayed reconnect restore.
    pub scheduler: Arc<dyn TimerScheduler>,
    /// Meeting guard: while on, an app with an active capture session is never muted.
    pub meeting_guard_enabled: bool,
    /// Observer receiving states, events and warnings outside the controller lock.
    pub observer: Option<Arc<dyn AudioGuardObserver>>,
}

impl Default for ControllerOptions {
    fn default() -> Self {
        Self {
            logger: None,
            clock: Arc::new(SystemClock),
            scheduler: Arc::new(SystemTimerScheduler),
            meeting_guard_enabled: false,
            observer: None,
        }
    }
}

/// Effects collected under the controller lock and flushed outside in warning/state/event order.
#[derive(Default)]
pub(crate) struct Effects {
    pub(crate) states: Vec<AudioGuardState>,
    pub(crate) events: Vec<String>,
    pub(crate) warnings: Vec<String>,
}

impl Effects {
    pub(crate) fn flush(&self, observer: Option<&Arc<dyn AudioGuardObserver>>) {
        let Some(observer) = observer else {
            return;
        };
        for warning in &self.warnings {
            observer.warning_raised(warning);
        }
        for state in &self.states {
            observer.state_changed(*state);
        }
        for event in &self.events {
            observer.event_raised(event);
        }
    }
}
