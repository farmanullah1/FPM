// SPDX-License-Identifier: GPL-3.0-or-later
//! Heartbeat watchdog for a UI thread (port of C# `UiThreadWatchdog`).
//!
//! The UI calls [`Watchdog::heartbeat`] on every frame or timer tick. A background thread checks
//! that heartbeat; when the gap is longer than the threshold it reports one [`Stall`] and waits
//! for the next heartbeat before it can report again, as the C# build does.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// One stall: the UI thread did not answer for this long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stall {
    /// How long the heartbeat was late, in whole milliseconds.
    pub millis: u64,
}

/// Default stall threshold, matching the C# build.
pub const DEFAULT_STALL_THRESHOLD: Duration = Duration::from_secs(2);

/// Default poll interval, matching the C# build.
pub const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(500);

type StallHandler = Arc<dyn Fn(Stall) + Send + Sync>;

/// Heartbeat watchdog.
///
/// Dropping it stops and joins the background thread.
pub struct Watchdog {
    started: Instant,
    last_beat: Arc<AtomicU64>,
    stall_count: Arc<AtomicU64>,
    last_stall_ms: Arc<AtomicU64>,
    stopped: Arc<AtomicBool>,
    waiter: Arc<(Mutex<bool>, Condvar)>,
    threshold: Duration,
    interval: Duration,
    thread: Option<JoinHandle<()>>,
}

impl Watchdog {
    /// Starts a watchdog with the C# defaults: 2 s threshold, 500 ms poll.
    #[must_use]
    pub fn start_with_defaults(handler: impl Fn(Stall) + Send + Sync + 'static) -> Self {
        Self::start(DEFAULT_STALL_THRESHOLD, DEFAULT_POLL_INTERVAL, handler)
    }

    /// Starts a watchdog with an explicit threshold and poll interval.
    ///
    /// `handler` runs on the watchdog thread; it should only log or post work, never block.
    ///
    /// # Panics
    ///
    /// Panics when the background thread cannot be created.
    #[must_use]
    pub fn start(
        threshold: Duration,
        interval: Duration,
        handler: impl Fn(Stall) + Send + Sync + 'static,
    ) -> Self {
        let last_beat = Arc::new(AtomicU64::new(0));
        let stall_count = Arc::new(AtomicU64::new(0));
        let last_stall_ms = Arc::new(AtomicU64::new(0));
        let stopped = Arc::new(AtomicBool::new(false));
        let waiter = Arc::new((Mutex::new(false), Condvar::new()));
        let handler: StallHandler = Arc::new(handler);

        let started = Instant::now();
        let thread = {
            let last_beat = Arc::clone(&last_beat);
            let stall_count = Arc::clone(&stall_count);
            let last_stall_ms = Arc::clone(&last_stall_ms);
            let stopped = Arc::clone(&stopped);
            let waiter = Arc::clone(&waiter);
            let handler = Arc::clone(&handler);

            thread::Builder::new()
                .name("fpm-watchdog".to_owned())
                .spawn(move || {
                    let mut in_stall = false;
                    while !stopped.load(Ordering::Relaxed) {
                        sleep_or_stop(&waiter, interval);
                        if stopped.load(Ordering::Relaxed) {
                            break;
                        }

                        let beat = Duration::from_millis(last_beat.load(Ordering::Relaxed));
                        let elapsed = started.elapsed().saturating_sub(beat);
                        if elapsed > threshold {
                            if !in_stall {
                                in_stall = true;
                                let millis = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
                                stall_count.fetch_add(1, Ordering::Relaxed);
                                last_stall_ms.store(millis, Ordering::Relaxed);
                                handler(Stall { millis });
                            }
                        } else {
                            in_stall = false;
                        }
                    }
                })
                .expect("the watchdog thread must start")
        };

        Self {
            started,
            last_beat,
            stall_count,
            last_stall_ms,
            stopped,
            waiter,
            threshold,
            interval,
            thread: Some(thread),
        }
    }

    /// Records that the UI thread is alive.
    pub fn heartbeat(&self) {
        let millis = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.last_beat.store(millis, Ordering::Relaxed);
    }

    /// Number of stalls reported since start.
    #[must_use]
    pub fn stall_count(&self) -> u64 {
        self.stall_count.load(Ordering::Relaxed)
    }

    /// Length of the last reported stall in milliseconds, `0` when none.
    #[must_use]
    pub fn last_stall_ms(&self) -> u64 {
        self.last_stall_ms.load(Ordering::Relaxed)
    }

    /// Configured threshold.
    #[must_use]
    pub const fn threshold(&self) -> Duration {
        self.threshold
    }

    /// Configured poll interval.
    #[must_use]
    pub const fn poll_interval(&self) -> Duration {
        self.interval
    }

    /// Stops and joins the background thread. Safe to call more than once.
    pub fn stop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        self.wake();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    fn wake(&self) {
        let (lock, condition) = &*self.waiter;
        if let Ok(mut signalled) = lock.lock() {
            *signalled = true;
            condition.notify_all();
        }
    }
}

impl Drop for Watchdog {
    fn drop(&mut self) {
        self.stop();
    }
}

fn sleep_or_stop(waiter: &Arc<(Mutex<bool>, Condvar)>, duration: Duration) {
    let (lock, condition) = &**waiter;
    let Ok(signalled) = lock.lock() else {
        thread::sleep(duration);
        return;
    };
    let (_guard, _timeout) = condition
        .wait_timeout_while(signalled, duration, |signalled| !*signalled)
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}
