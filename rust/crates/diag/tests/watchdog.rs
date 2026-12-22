// SPDX-License-Identifier: GPL-3.0-or-later
//! The watchdog reports a stall only after a real gap, and only once per stall.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use fpm_diag::Watchdog;

#[test]
fn heartbeat_keeps_the_watchdog_quiet() {
    let mut watchdog =
        Watchdog::start(Duration::from_millis(80), Duration::from_millis(10), |_| {});

    let until = Instant::now() + Duration::from_millis(200);
    while Instant::now() < until {
        watchdog.heartbeat();
        std::thread::sleep(Duration::from_millis(10));
    }

    assert_eq!(watchdog.stall_count(), 0);
    assert_eq!(watchdog.last_stall_ms(), 0);
    watchdog.stop();
}

#[test]
fn a_missing_heartbeat_is_reported_once() {
    let calls = Arc::new(AtomicU64::new(0));
    let seen = Arc::clone(&calls);
    let last_ms = Arc::new(AtomicU64::new(0));
    let last_handle = Arc::clone(&last_ms);

    let mut watchdog = Watchdog::start(
        Duration::from_millis(40),
        Duration::from_millis(10),
        move |stall| {
            seen.fetch_add(1, Ordering::Relaxed);
            last_handle.store(stall.millis, Ordering::Relaxed);
        },
    );

    // No heartbeat at all: the watchdog must report, then stay quiet until one arrives.
    let deadline = Instant::now() + Duration::from_secs(2);
    while calls.load(Ordering::Relaxed) == 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }

    assert_eq!(
        calls.load(Ordering::Relaxed),
        1,
        "one stall per missing gap"
    );
    assert!(last_ms.load(Ordering::Relaxed) >= 40);
    assert_eq!(watchdog.stall_count(), 1);
    assert!(watchdog.last_stall_ms() >= 40);

    watchdog.stop();
}

#[test]
fn a_new_heartbeat_allows_a_second_report() {
    let calls = Arc::new(AtomicU64::new(0));
    let seen = Arc::clone(&calls);
    let mut watchdog = Watchdog::start(
        Duration::from_millis(40),
        Duration::from_millis(10),
        move |_| {
            seen.fetch_add(1, Ordering::Relaxed);
        },
    );

    wait_for(|| calls.load(Ordering::Relaxed) == 1);
    watchdog.heartbeat();
    wait_for(|| calls.load(Ordering::Relaxed) == 2);
    assert_eq!(watchdog.stall_count(), 2);

    watchdog.stop();
}

#[test]
fn defaults_match_the_csharp_watchdog() {
    let mut watchdog = Watchdog::start_with_defaults(|_| {});
    assert_eq!(watchdog.threshold(), Duration::from_secs(2));
    assert_eq!(watchdog.poll_interval(), Duration::from_millis(500));
    assert_eq!(watchdog.stall_count(), 0);
    watchdog.stop();
}

fn wait_for(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !condition() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
}
