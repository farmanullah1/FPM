// SPDX-License-Identifier: GPL-3.0-or-later
//! ADB process result, runner/signature traits and disconnect detection
//! (C# `Services/Android/AdbRunner.cs`).

use crate::command::AdbCommand;

/// Result of one ADB process run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AdbProcessResult {
    /// Exit code, `-1` on failure to start.
    pub exit_code: i32,
    /// Standard output.
    pub standard_output: String,
    /// Standard error.
    pub standard_error: String,
    /// True when the run timed out.
    pub timed_out: bool,
    /// True when cancelled.
    pub cancelled: bool,
}

impl AdbProcessResult {
    /// True only for exit code 0 without timeout/cancel.
    #[must_use]
    pub fn success(&self) -> bool {
        !self.timed_out && !self.cancelled && self.exit_code == 0
    }

    /// Trimmed stdout and stderr joined by CRLF, matching the C# oracle on Windows.
    #[must_use]
    pub fn combined(&self) -> String {
        let mut parts = Vec::new();
        let stdout = self.standard_output.trim();
        let stderr = self.standard_error.trim();
        if !stdout.is_empty() {
            parts.push(stdout);
        }
        if !stderr.is_empty() {
            parts.push(stderr);
        }
        parts.join("\r\n")
    }
}

/// Runs one typed command against a chosen `adb.exe`. Platform process access stays behind this trait.
pub trait AdbRunner {
    /// Runs `command` with `executable`.
    fn run(&mut self, executable: &str, command: &AdbCommand) -> AdbProcessResult;
}

/// Checks the Google Authenticode signature of an `adb.exe`.
pub trait AdbSignatureVerifier {
    /// True only for a valid Google signature.
    fn is_google_signed(&self, path: &str) -> bool;
}

const DISCONNECT_MARKERS: &[&str] = &[
    "device offline",
    "no devices/emulators found",
    "device unauthorized",
    "device not found",
    "device still connecting",
    "failed to connect",
    "connection reset",
    "error: closed",
    "protocol fault",
    "no devices found",
];

/// True when a failed result indicates the device disconnected (or was cancelled).
#[must_use]
pub fn is_device_disconnect(result: &AdbProcessResult) -> bool {
    if result.cancelled {
        return true;
    }
    if result.success() {
        return false;
    }
    let combined = result.combined().to_ascii_lowercase();
    DISCONNECT_MARKERS
        .iter()
        .any(|marker| combined.contains(marker))
}
