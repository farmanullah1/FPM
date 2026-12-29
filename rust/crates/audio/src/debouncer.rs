// SPDX-License-Identifier: GPL-3.0-or-later
//! Debounces Bluetooth earphone connection changes (port of C#
//! `PCManager.Services.Audio.AudioConnectionDebouncer`).
//!
//! A change must survive the debounce window (default 3 seconds) before it is reported, and a
//! brief flap cancels the pending notification. The timer scheduler is injected so tests fire
//! callbacks deterministically without waiting or touching hardware.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::timer::{TimerHandle, TimerScheduler};

/// Default debounce window in seconds.
pub const DEFAULT_DELAY_SECONDS: u64 = 3;

/// Receives debounced connection transitions from an [`AudioConnectionDebouncer`].
pub trait DebounceObserver: Send + Sync {
    /// Stable disconnection survived the debounce window.
    fn disconnected(&self);
    /// Stable reconnection survived the debounce window.
    fn reconnected(&self);
}

struct Inner {
    state: Mutex<State>,
    observer: Mutex<Option<Arc<dyn DebounceObserver>>>,
    scheduler: Arc<dyn TimerScheduler>,
    delay: Duration,
}

struct State {
    pending: Option<Arc<dyn TimerHandle>>,
    generation: u64,
    reported: bool,
    initialized: bool,
    disposed: bool,
}

/// Debounces earphone connection changes; cheap to clone (shared state).
#[derive(Clone)]
pub struct AudioConnectionDebouncer {
    inner: Arc<Inner>,
}

impl AudioConnectionDebouncer {
    /// Creates a debouncer with the given delay and scheduler.
    #[must_use]
    pub fn new(scheduler: Arc<dyn TimerScheduler>, delay: Duration) -> Self {
        Self {
            inner: Arc::new(Inner {
                state: Mutex::new(State {
                    pending: None,
                    generation: 0,
                    reported: false,
                    initialized: false,
                    disposed: false,
                }),
                observer: Mutex::new(None),
                scheduler,
                delay,
            }),
        }
    }

    /// Creates a debouncer with the default 3 second window.
    #[must_use]
    pub fn with_default_delay(scheduler: Arc<dyn TimerScheduler>) -> Self {
        Self::new(scheduler, Duration::from_secs(DEFAULT_DELAY_SECONDS))
    }

    /// Registers the observer that receives stable transitions.
    pub fn set_observer(&self, observer: Arc<dyn DebounceObserver>) {
        *lock(&self.inner.observer) = Some(observer);
    }

    /// The connection state last reported to observers (or set as initial).
    #[must_use]
    pub fn reported_connected(&self) -> bool {
        lock(&self.inner.state).reported
    }

    /// Sets the starting state once; raises no event and cancels any pending timer.
    pub fn set_initial(&self, connected: bool) {
        let pending = {
            let mut state = lock(&self.inner.state);
            let pending = state.pending.take();
            state.generation = state.generation.wrapping_add(1);
            state.reported = connected;
            state.initialized = true;
            pending
        };
        if let Some(timer) = pending {
            timer.cancel();
        }
    }

    /// Reports the current observed connection state from a device notification.
    pub fn report(&self, connected: bool) {
        let (previous, generation) = {
            let mut state = lock(&self.inner.state);
            if state.disposed || !state.initialized {
                return;
            }
            let previous = state.pending.take();
            state.generation = state.generation.wrapping_add(1);
            if connected == state.reported {
                drop(state);
                if let Some(timer) = previous {
                    timer.cancel();
                }
                return;
            }
            (previous, state.generation)
        };
        if let Some(timer) = previous {
            timer.cancel();
        }

        let weak = Arc::downgrade(&self.inner);
        let callback = Box::new(move || {
            if let Some(inner) = weak.upgrade() {
                complete(&inner, generation, connected);
            }
        });
        let timer = self.inner.scheduler.schedule(self.inner.delay, callback);

        let keep = {
            let mut state = lock(&self.inner.state);
            let keep = !state.disposed && state.initialized && state.generation == generation;
            if keep {
                state.pending = Some(Arc::clone(&timer));
            }
            keep
        };
        if !keep {
            timer.cancel();
        }
    }

    /// Stops reporting and cancels any pending debounce.
    pub fn stop(&self) {
        let pending = {
            let mut state = lock(&self.inner.state);
            let pending = state.pending.take();
            state.generation = state.generation.wrapping_add(1);
            state.initialized = false;
            pending
        };
        if let Some(timer) = pending {
            timer.cancel();
        }
    }

    /// Marks the debouncer disposed and stops reporting.
    pub fn dispose(&self) {
        lock(&self.inner.state).disposed = true;
        self.stop();
    }
}

fn complete(inner: &Arc<Inner>, generation: u64, connected: bool) {
    let reconnected = {
        let mut state = lock(&inner.state);
        if state.disposed || !state.initialized || state.generation != generation {
            return;
        }
        state.pending = None;
        state.generation = state.generation.wrapping_add(1);
        if connected == state.reported {
            return;
        }
        state.reported = connected;
        connected
    };
    let observer = lock(&inner.observer).clone();
    if let Some(observer) = observer {
        if reconnected {
            observer.reconnected();
        } else {
            observer.disconnected();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
