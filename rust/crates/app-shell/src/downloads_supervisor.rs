// SPDX-License-Identifier: GPL-3.0-or-later
//! Sidecar restart policy, IPC handshake, and queue protocol helpers ported from C#
//! (`SidecarRestartPolicy.cs`, `SidecarHandshake.cs`, `DownloadsClient.cs`).
//! Pure, synchronous, zero `unsafe`, zero network crates.
#![allow(dead_code)]

use std::time::Duration;

use serde_json::{Value, json};

/// Initial restart delay in seconds.
pub const INITIAL_DELAY_SECS: u64 = 1;
/// Maximum restart delay in seconds.
pub const MAXIMUM_DELAY_SECS: u64 = 30;
/// Uptime required before previous crashes stop counting.
pub const HEALTHY_UPTIME_SECS: u64 = 60;
/// Maximum consecutive restart attempts before stopping and telling the user.
pub const MAXIMUM_ATTEMPTS: u32 = 5;
/// Maximum message length in characters (`SidecarHandshake.MaximumMessageChars`).
pub const MAXIMUM_MESSAGE_CHARS: usize = 1024 * 1024;

/// Backoff schedule matching `PCManager.Services.Downloads.SidecarRestartPolicy`.
#[derive(Debug, Clone, Default)]
pub struct SidecarRestartPolicy {
    attempt: u32,
}

impl SidecarRestartPolicy {
    /// Creates a fresh policy with zero recorded attempts.
    #[must_use]
    pub const fn new() -> Self {
        Self { attempt: 0 }
    }

    /// Number of restarts scheduled since the last healthy run or reset.
    #[must_use]
    pub const fn attempts(&self) -> u32 {
        self.attempt
    }

    /// Wait before 1-based `attempt`: 1 s, 2 s, 4 s, 8 s, 16 s, then capped at 30 s.
    #[must_use]
    pub fn delay_for(attempt: i32) -> Duration {
        let step = u32::try_from(attempt.max(1)).unwrap_or(1);
        let shift = step.saturating_sub(1).min(10);
        let seconds = INITIAL_DELAY_SECS.saturating_mul(1_u64 << shift);
        Duration::from_secs(seconds.min(MAXIMUM_DELAY_SECS))
    }

    /// True while another restart is allowed.
    #[must_use]
    pub const fn can_restart(&self) -> bool {
        self.attempt < MAXIMUM_ATTEMPTS
    }

    /// Records a crash and returns the next wait, or `None` after [`MAXIMUM_ATTEMPTS`].
    pub fn next_delay(&mut self) -> Option<Duration> {
        if !self.can_restart() {
            return None;
        }
        self.attempt += 1;
        let attempt_i32 = i32::try_from(self.attempt).unwrap_or(i32::MAX);
        Some(Self::delay_for(attempt_i32))
    }

    /// Clears crash history after a healthy run or manual stop.
    pub const fn reset(&mut self) {
        self.attempt = 0;
    }

    /// True when `uptime` meets or exceeds [`HEALTHY_UPTIME_SECS`].
    #[must_use]
    pub fn is_healthy(uptime: Duration) -> bool {
        uptime >= Duration::from_secs(HEALTHY_UPTIME_SECS)
    }

    /// Short human-readable summary of the active restart policy.
    #[must_use]
    pub fn summary_text() -> String {
        format!(
            "Restart policy: up to {MAXIMUM_ATTEMPTS} retries ({INITIAL_DELAY_SECS}s–{MAXIMUM_DELAY_SECS}s backoff; healthy after {HEALTHY_UPTIME_SECS}s)."
        )
    }
}

/// Outcome state of the three-line IPC handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandshakeState {
    /// Engine answered `ready` with matching protocol and accepted token.
    Ready,
    /// Protocol versions differ.
    ProtocolMismatch,
    /// Engine refused the token.
    Unauthorized,
    /// No answer or EOF before completion.
    NotRunning,
    /// Reply outside the contract.
    Unexpected,
}

impl HandshakeState {
    /// C# enum name matching `SidecarHandshakeState.ToString()`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::ProtocolMismatch => "ProtocolMismatch",
            Self::Unauthorized => "Unauthorized",
            Self::NotRunning => "NotRunning",
            Self::Unexpected => "Unexpected",
        }
    }
}

/// Handshake result and user-facing message (never contains the token).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandshakeResult {
    /// Outcome state.
    pub state: HandshakeState,
    /// Safe message suitable for logs and UI.
    pub message: String,
}

impl HandshakeResult {
    /// True only when [`HandshakeState::Ready`].
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.state == HandshakeState::Ready
    }

    /// Success result.
    #[must_use]
    pub fn ready() -> Self {
        Self {
            state: HandshakeState::Ready,
            message: "The download engine is running.".to_owned(),
        }
    }

    /// Protocol mismatch with both numbers named.
    #[must_use]
    pub fn mismatch(expected: i32, actual: i32) -> Self {
        Self {
            state: HandshakeState::ProtocolMismatch,
            message: format!(
                "FPM speaks protocol {expected} and the download engine speaks protocol {actual}. FPM and its download engine are different versions — update FPM."
            ),
        }
    }

    /// Unauthorized token refusal.
    #[must_use]
    pub fn unauthorized() -> Self {
        Self {
            state: HandshakeState::Unauthorized,
            message: "The download engine refused this session's token.".to_owned(),
        }
    }

    /// Engine did not answer.
    #[must_use]
    pub fn not_running() -> Self {
        Self {
            state: HandshakeState::NotRunning,
            message: "The download engine did not answer. It is not running.".to_owned(),
        }
    }

    /// Malformed or unexpected reply.
    #[must_use]
    pub fn unexpected() -> Self {
        Self {
            state: HandshakeState::Unexpected,
            message: "The download engine answered outside the protocol.".to_owned(),
        }
    }
}

/// Runs the client half of the three-line IPC handshake: `hello` -> `init` -> `ready`.
pub fn run_handshake(
    token: &str,
    expected_protocol: i32,
    incoming_lines: &[&str],
    outgoing_lines: &mut Vec<String>,
) -> HandshakeResult {
    if token.is_empty() {
        return HandshakeResult::unauthorized();
    }
    let Some(hello) = read_line(incoming_lines.first().copied()) else {
        return HandshakeResult::not_running();
    };
    let Some(greeting) = parse_object(hello) else {
        return HandshakeResult::unexpected();
    };
    if read_type(&greeting) != Some("hello") {
        return HandshakeResult::unexpected();
    }
    let engine_protocol = read_protocol(&greeting);
    if engine_protocol != expected_protocol {
        return HandshakeResult::mismatch(expected_protocol, engine_protocol);
    }

    let init = json!({
        "type": "init",
        "protocol": expected_protocol,
        "token": token,
    });
    outgoing_lines.push(init.to_string());

    let Some(answer) = read_line(incoming_lines.get(1).copied()) else {
        return HandshakeResult::not_running();
    };
    let Some(reply) = parse_object(answer) else {
        return HandshakeResult::unexpected();
    };
    match read_type(&reply) {
        Some("error") => match reply.get("code").and_then(Value::as_str) {
            Some("unauthorized") => HandshakeResult::unauthorized(),
            Some("protocol") => HandshakeResult {
                state: HandshakeState::ProtocolMismatch,
                message: "FPM and its download engine are different versions — update FPM."
                    .to_owned(),
            },
            _ => HandshakeResult::unexpected(),
        },
        Some("ready") => {
            let answer_protocol = read_protocol(&reply);
            if answer_protocol == expected_protocol {
                HandshakeResult::ready()
            } else {
                HandshakeResult::mismatch(expected_protocol, answer_protocol)
            }
        }
        _ => HandshakeResult::unexpected(),
    }
}

fn read_line(raw: Option<&str>) -> Option<&str> {
    let line = raw?;
    if line.trim().is_empty() || line.len() > MAXIMUM_MESSAGE_CHARS {
        None
    } else {
        Some(line)
    }
}

fn parse_object(line: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(line).ok()?;
    value.is_object().then_some(value)
}

fn read_type(value: &Value) -> Option<&str> {
    let text = value.get("type")?.as_str()?;
    (!text.is_empty()).then_some(text)
}

fn read_protocol(value: &Value) -> i32 {
    value
        .get("protocol")
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
        .unwrap_or(-1)
}

/// True for asynchronous event types that may appear while awaiting a command reply.
#[must_use]
pub fn is_async_event(msg_type: &str) -> bool {
    matches!(
        msg_type,
        "progress" | "state" | "completed" | "failed" | "added" | "items" | "limits" | "bye"
    )
}
