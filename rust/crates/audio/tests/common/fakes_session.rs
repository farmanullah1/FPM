// SPDX-License-Identifier: GPL-3.0-or-later
//! Per-app session fake split out of `fakes.rs` to keep files under 400 lines.
#![allow(dead_code)]

use std::collections::HashSet;
use std::sync::Mutex;

use fpm_audio::{AudioSession, SessionController};

use super::fakes::{lock, toggle};

#[derive(Default)]
struct SessionInner {
    sessions: Vec<AudioSession>,
    started: bool,
    start_calls: usize,
    stop_calls: usize,
    dispose_calls: usize,
    enumerate_calls: usize,
    mute_calls: Vec<String>,
    restore_calls: Vec<(String, bool, f32)>,
    fail_mute: HashSet<String>,
    fail_restore: HashSet<String>,
}

#[derive(Default)]
pub struct FakeSessionController {
    inner: Mutex<SessionInner>,
}

impl FakeSessionController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_session(&self, session: AudioSession) {
        lock(&self.inner).sessions.push(session);
    }

    pub fn remove_session(&self, session_id: &str) {
        lock(&self.inner)
            .sessions
            .retain(|session| session.id != session_id);
    }

    pub fn set_session(
        &self,
        session_id: &str,
        muted: bool,
        volume_percent: f32,
        active_capture: Option<bool>,
    ) {
        let mut inner = lock(&self.inner);
        if let Some(session) = inner.sessions.iter_mut().find(|s| s.id == session_id) {
            session.is_muted = muted;
            session.volume_percent = volume_percent;
            if let Some(capture) = active_capture {
                session.has_active_capture = capture;
            }
        }
    }

    pub fn set_fail_mute(&self, id: &str, fail: bool) {
        toggle(&mut lock(&self.inner).fail_mute, id, fail);
    }

    pub fn set_fail_restore(&self, id: &str, fail: bool) {
        toggle(&mut lock(&self.inner).fail_restore, id, fail);
    }

    pub fn sessions(&self) -> Vec<AudioSession> {
        lock(&self.inner).sessions.clone()
    }

    pub fn is_started(&self) -> bool {
        lock(&self.inner).started
    }

    pub fn start_calls(&self) -> usize {
        lock(&self.inner).start_calls
    }

    pub fn stop_calls(&self) -> usize {
        lock(&self.inner).stop_calls
    }

    pub fn dispose_calls(&self) -> usize {
        lock(&self.inner).dispose_calls
    }

    pub fn enumerate_calls(&self) -> usize {
        lock(&self.inner).enumerate_calls
    }

    pub fn mute_calls(&self) -> usize {
        lock(&self.inner).mute_calls.len()
    }

    pub fn restore_calls(&self) -> usize {
        lock(&self.inner).restore_calls.len()
    }

    /// Mirrors C# `TotalCalls`: dispose is intentionally excluded.
    pub fn total_calls(&self) -> usize {
        let inner = lock(&self.inner);
        inner.start_calls
            + inner.stop_calls
            + inner.enumerate_calls
            + inner.mute_calls.len()
            + inner.restore_calls.len()
    }
}

impl SessionController for FakeSessionController {
    fn enumerate_sessions(&self) -> Vec<AudioSession> {
        let mut inner = lock(&self.inner);
        inner.enumerate_calls += 1;
        if inner.started {
            inner.sessions.clone()
        } else {
            Vec::new()
        }
    }

    fn mute_session(&self, session_id: &str) -> bool {
        let mut inner = lock(&self.inner);
        inner.mute_calls.push(session_id.to_owned());
        let fail = inner.fail_mute.contains(session_id);
        let started = inner.started;
        if !started || fail {
            return false;
        }
        let Some(session) = inner.sessions.iter_mut().find(|s| s.id == session_id) else {
            return false;
        };
        session.is_muted = true;
        true
    }

    fn restore_session(
        &self,
        session_id: &str,
        was_muted: bool,
        previous_volume_percent: f32,
    ) -> bool {
        let mut inner = lock(&self.inner);
        inner
            .restore_calls
            .push((session_id.to_owned(), was_muted, previous_volume_percent));
        let fail = inner.fail_restore.contains(session_id);
        let started = inner.started;
        if !started || fail {
            return false;
        }
        let Some(session) = inner.sessions.iter_mut().find(|s| s.id == session_id) else {
            return false;
        };
        session.is_muted = was_muted;
        session.volume_percent = previous_volume_percent;
        true
    }

    fn start(&self) {
        let mut inner = lock(&self.inner);
        inner.start_calls += 1;
        inner.started = true;
    }

    fn stop(&self) {
        let mut inner = lock(&self.inner);
        inner.stop_calls += 1;
        inner.started = false;
    }

    fn dispose(&self) {
        let mut inner = lock(&self.inner);
        inner.dispose_calls += 1;
        inner.started = false;
    }
}
