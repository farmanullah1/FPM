// SPDX-License-Identifier: GPL-3.0-or-later
//! Deterministic timer scheduler fake mirroring C# `FakeDebounceScheduler` (card V10-R4-01).
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use fpm_audio::{TimerHandle, TimerScheduler};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

struct TimerInner {
    callback: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    cancelled: AtomicBool,
    fired: AtomicBool,
}

#[derive(Clone)]
pub struct FakeTimerHandle {
    inner: Arc<TimerInner>,
}

impl FakeTimerHandle {
    pub fn fire(&self) {
        if self.inner.cancelled.load(Ordering::SeqCst)
            || self.inner.fired.swap(true, Ordering::SeqCst)
        {
            return;
        }
        let callback = lock(&self.inner.callback).take();
        if let Some(callback) = callback {
            callback();
        }
    }

    pub fn is_active(&self) -> bool {
        !self.inner.cancelled.load(Ordering::SeqCst) && !self.inner.fired.load(Ordering::SeqCst)
    }
}

impl TimerHandle for FakeTimerHandle {
    fn cancel(&self) {
        self.inner.cancelled.store(true, Ordering::SeqCst);
    }
}

#[derive(Default)]
pub struct FakeTimerScheduler {
    scheduled: Mutex<Vec<(Duration, FakeTimerHandle)>>,
}

impl FakeTimerScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fire_all(&self) {
        let timers: Vec<FakeTimerHandle> = lock(&self.scheduled)
            .iter()
            .map(|(_, timer)| timer.clone())
            .collect();
        for timer in timers {
            timer.fire();
        }
    }

    pub fn active_count(&self) -> usize {
        lock(&self.scheduled)
            .iter()
            .filter(|(_, timer)| timer.is_active())
            .count()
    }

    pub fn scheduled_seconds(&self) -> Vec<f64> {
        lock(&self.scheduled)
            .iter()
            .map(|(delay, _)| delay.as_secs_f64())
            .collect()
    }
}

impl TimerScheduler for FakeTimerScheduler {
    fn schedule(
        &self,
        delay: Duration,
        callback: Box<dyn FnOnce() + Send + 'static>,
    ) -> Arc<dyn TimerHandle> {
        let timer = FakeTimerHandle {
            inner: Arc::new(TimerInner {
                callback: Mutex::new(Some(callback)),
                cancelled: AtomicBool::new(false),
                fired: AtomicBool::new(false),
            }),
        };
        lock(&self.scheduled).push((delay, timer.clone()));
        Arc::new(timer)
    }
}
