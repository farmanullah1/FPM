// SPDX-License-Identifier: GPL-3.0-or-later
//! One-shot timer abstraction used by the debouncer and delayed reconnect restore (card V10-R4-01).
//!
//! The scheduler is injected so tests fire callbacks deterministically without waiting; the
//! production scheduler uses a plain sleeping thread and needs no OS API.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

/// Cancels one scheduled one-shot callback.
pub trait TimerHandle: Send + Sync {
    /// Cancels the callback; calling it after the callback fired is a no-op.
    fn cancel(&self);
}

/// Schedules one-shot callbacks after a delay.
pub trait TimerScheduler: Send + Sync {
    /// Schedules `callback` to run once after `delay`, returning its cancellation handle.
    fn schedule(
        &self,
        delay: Duration,
        callback: Box<dyn FnOnce() + Send + 'static>,
    ) -> Arc<dyn TimerHandle>;
}

/// Production scheduler backed by a sleeping worker thread per timer.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemTimerScheduler;

struct ThreadTimer {
    fired_or_cancelled: Arc<AtomicBool>,
}

impl TimerHandle for ThreadTimer {
    fn cancel(&self) {
        self.fired_or_cancelled.store(true, Ordering::SeqCst);
    }
}

impl TimerScheduler for SystemTimerScheduler {
    fn schedule(
        &self,
        delay: Duration,
        callback: Box<dyn FnOnce() + Send + 'static>,
    ) -> Arc<dyn TimerHandle> {
        let fired_or_cancelled = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&fired_or_cancelled);
        let _ = thread::Builder::new()
            .name("fpm-audio-timer".to_owned())
            .spawn(move || {
                thread::sleep(delay);
                if !flag.swap(true, Ordering::SeqCst) {
                    callback();
                }
            });
        Arc::new(ThreadTimer { fired_or_cancelled })
    }
}
