// SPDX-License-Identifier: GPL-3.0-or-later
//! Guardian, logger and observer fakes split out of `fakes.rs` to keep files under 400 lines.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use fpm_audio::{AudioGuardObserver, AudioGuardState, AudioLogger, GuardianProbe};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Default)]
pub struct FakeGuardianProbe {
    running: AtomicBool,
    calls: AtomicUsize,
}

impl FakeGuardianProbe {
    pub fn new(running: bool) -> Self {
        Self {
            running: AtomicBool::new(running),
            calls: AtomicUsize::new(0),
        }
    }

    pub fn set_running(&self, running: bool) {
        self.running.store(running, Ordering::SeqCst);
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl GuardianProbe for FakeGuardianProbe {
    fn is_running(&self) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.running.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub struct TestLogger {
    errors: Mutex<Vec<String>>,
}

impl TestLogger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn errors(&self) -> Vec<String> {
        lock(&self.errors).clone()
    }
}

impl AudioLogger for TestLogger {
    fn error(&self, message: &str) {
        lock(&self.errors).push(message.to_owned());
    }
}

#[derive(Default)]
pub struct RecordingObserver {
    states: Mutex<Vec<AudioGuardState>>,
    events: Mutex<Vec<String>>,
    warnings: Mutex<Vec<String>>,
}

impl RecordingObserver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn states(&self) -> Vec<AudioGuardState> {
        lock(&self.states).clone()
    }

    pub fn events(&self) -> Vec<String> {
        lock(&self.events).clone()
    }

    pub fn warnings(&self) -> Vec<String> {
        lock(&self.warnings).clone()
    }
}

impl AudioGuardObserver for RecordingObserver {
    fn state_changed(&self, state: AudioGuardState) {
        lock(&self.states).push(state);
    }

    fn event_raised(&self, message: &str) {
        lock(&self.events).push(message.to_owned());
    }

    fn warning_raised(&self, message: &str) {
        lock(&self.warnings).push(message.to_owned());
    }
}
