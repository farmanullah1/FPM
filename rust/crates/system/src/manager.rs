// SPDX-License-Identifier: GPL-3.0-or-later
//! Process manager logic ported from C# `ProcessManager` (card V10-R3-01): protected-process
//! refusals, CPU delta sampling, End Task result texts and the graceful-close-then-confirm flow.
//! The real Win32 calls live in `fpm-win`; the flow here works with a fake backend in tests.

use std::collections::HashMap;

use fpm_core::AppInfo;

use crate::model::ProcessInfo;

/// Initial page summary before the first refresh, matching `ProcessViewModel`.
pub const INITIAL_SUMMARY: &str = "Reading running applications…";
/// Status text after the user keeps an app running, matching `ProcessViewModel`.
pub const CANCEL_STATUS: &str = "The app was left running.";

/// Prompt for the second End step, matching `ProcessViewModel.EndPrompt`.
#[must_use]
pub fn end_prompt(name: &str) -> String {
    format!("{name} is still running. Ending the task closes it without saving.")
}

/// Refusal text for a session-0 process, matching C# `ProcessManager.Refuse`.
pub const REFUSAL_SESSION_ZERO: &str =
    "This process runs in session 0 (services) and cannot be ended from here.";

/// Names that must never be ended from the UI, matching the C# hard-coded list.
const PROTECTED_NAMES: [&str; 9] = [
    "system", "idle", "smss", "csrss", "wininit", "winlogon", "services", "lsass", "svchost",
];

fn name_matches(list: &[&str], name: &str) -> bool {
    list.iter().any(|item| item.eq_ignore_ascii_case(name))
}

/// Refusal text for ending or closing a process, or `None` when the action is allowed.
///
/// The checks and their order match C# `ProcessManager.Refuse`: pid 4 or lower or a hard-coded
/// critical name, then FPM's own process, then the `AppInfo` protected list (FPM, Microsoft PC
/// Manager and Windows critical processes), then session 0.
#[must_use]
pub fn refusal(
    process_id: u32,
    name: &str,
    session_id: u32,
    own_process_id: u32,
    product_name: &str,
) -> Option<String> {
    if process_id <= 4 || name_matches(&PROTECTED_NAMES, name) {
        return Some(format!(
            "{name} is a critical system process and cannot be ended."
        ));
    }
    if process_id == own_process_id {
        return Some(format!("{product_name} cannot end its own process."));
    }
    if AppInfo::is_protected_process_name(Some(name)) {
        return Some(format!(
            "{name} is protected. Microsoft PC Manager and {product_name} are never terminated from here."
        ));
    }
    if session_id == 0 {
        return Some(REFUSAL_SESSION_ZERO.to_owned());
    }
    None
}

/// Lower-case tie key used when two processes have the same memory or CPU value.
#[must_use]
pub fn sort_tie_key(name: &str) -> String {
    name.to_lowercase()
}

/// Raw process sample read by a backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessSample {
    /// Operating-system process id.
    pub process_id: u32,
    /// Image name without `.exe`.
    pub name: String,
    /// Cumulative CPU time in 100-nanosecond ticks.
    pub cpu_ticks: u64,
    /// Working set in bytes.
    pub memory_bytes: i64,
    /// Session id.
    pub session_id: u32,
    /// True when the process owns a visible top-level window.
    pub has_main_window: bool,
}

/// What happened when the window was asked to close.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseOutcome {
    /// The window was asked to close and the process exited within the wait.
    Closed,
    /// The window was asked to close and the process is still running.
    StillRunning,
    /// The process has no window to close.
    NoWindow,
    /// The process had already exited before the request.
    Gone,
}

/// What happened when the process was terminated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminateOutcome {
    /// The process was terminated.
    Ended,
    /// The operating system refused with access denied.
    AccessDenied(String),
    /// The process was not found.
    Missing(String),
    /// The call failed with another message.
    Other(String),
}

/// Safe process operations the manager needs; implemented for Windows in [`WindowsProcessBackend`]
/// and with a fake in tests.
pub trait ProcessBackend {
    /// Reads all readable processes.
    ///
    /// # Errors
    ///
    /// Returns a message when the process snapshot cannot be taken.
    fn snapshot(&mut self) -> Result<Vec<ProcessSample>, String>;

    /// Asks the process's main window to close and waits up to `wait_ms`.
    ///
    /// # Errors
    ///
    /// Returns a message when the process cannot be opened for the request.
    fn request_close(&mut self, process_id: u32, wait_ms: u32) -> Result<CloseOutcome, String>;

    /// Terminates one process.
    fn terminate(&mut self, process_id: u32) -> TerminateOutcome;
}

/// Message for a close result, mirroring C# `ProcessManager.RequestClose`.
#[must_use]
pub fn close_result_message(name: &str, outcome: &CloseOutcome) -> String {
    match outcome {
        CloseOutcome::Closed => format!("{name} closed itself."),
        CloseOutcome::StillRunning => {
            format!("{name} is still running after the close request.")
        }
        CloseOutcome::NoWindow => format!("{name} has no window to close."),
        CloseOutcome::Gone => format!("{name} is no longer running."),
    }
}

/// Message for a terminate result, mirroring C# `ProcessManager.EndProcess`.
#[must_use]
pub fn end_result_message(name: &str, process_id: u32, outcome: &TerminateOutcome) -> String {
    match outcome {
        TerminateOutcome::Ended => format!("{name} (PID {process_id}) was ended."),
        TerminateOutcome::AccessDenied(detail) => {
            format!(
                "Access denied: {detail} Run PC Manager as administrator for elevated processes."
            )
        }
        TerminateOutcome::Missing(detail) | TerminateOutcome::Other(detail) => detail.clone(),
    }
}

/// Tracks previous CPU samples per PID and computes percent use since the previous sample.
#[derive(Debug, Default)]
pub struct CpuSampler {
    samples: HashMap<u32, (u64, u64)>,
}

impl CpuSampler {
    /// Creates an empty sampler.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records one sample and returns CPU percent clamped to `0..=100` and rounded to one
    /// decimal, or 0 for the first sample of a process.
    #[allow(clippy::cast_precision_loss)]
    pub fn record(
        &mut self,
        process_id: u32,
        cpu_ticks: u64,
        now_ms: u64,
        processor_count: u32,
    ) -> f64 {
        match self.samples.insert(process_id, (cpu_ticks, now_ms)) {
            Some((previous_ticks, previous_ms)) if now_ms > previous_ms => {
                let elapsed_ms = (now_ms - previous_ms) as f64;
                let used_ms = cpu_ticks.saturating_sub(previous_ticks) as f64 / 10_000.0;
                let cores = f64::from(processor_count.max(1));
                ((used_ms / (elapsed_ms * cores) * 100.0).clamp(0.0, 100.0) * 10.0).round() / 10.0
            }
            _ => 0.0,
        }
    }

    /// Drops samples of processes that are gone so the map cannot grow forever.
    pub fn retain(&mut self, alive: &[u32]) {
        self.samples.retain(|pid, _| alive.contains(pid));
    }

    /// Number of tracked process ids.
    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// True when no process is tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}

/// Result of one End request: message shown in the status line and whether the second confirm
/// step is needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndOutcome {
    /// True when the action succeeded (closed or ended).
    pub success: bool,
    /// Status text shown on the page.
    pub message: String,
    /// True when the app ignored the close request and the page must offer the second confirm.
    pub needs_confirm: bool,
}

/// Process manager: snapshot with CPU deltas, graceful close, and the confirmed End Task.
pub struct ProcessManager<B> {
    backend: B,
    sampler: CpuSampler,
    own_process_id: u32,
    product_name: String,
    known: HashMap<u32, (String, u32)>,
}

impl<B: ProcessBackend> ProcessManager<B> {
    /// Creates a manager for the given backend and own process id.
    #[must_use]
    pub fn new(backend: B, own_process_id: u32, product_name: String) -> Self {
        Self {
            backend,
            sampler: CpuSampler::new(),
            own_process_id,
            product_name,
            known: HashMap::new(),
        }
    }

    /// Reads all processes, computes CPU deltas against the previous call and returns rows in
    /// the oracle order (CPU descending, then memory descending).
    ///
    /// # Errors
    ///
    /// Returns the backend snapshot error as text.
    pub fn refresh(
        &mut self,
        now_ms: u64,
        processor_count: u32,
    ) -> Result<Vec<ProcessInfo>, String> {
        let samples = self.backend.snapshot()?;
        let alive: Vec<u32> = samples.iter().map(|sample| sample.process_id).collect();
        self.sampler.retain(&alive);
        self.known.clear();
        let mut rows: Vec<ProcessInfo> = samples
            .into_iter()
            .map(|sample| {
                let cpu = self.sampler.record(
                    sample.process_id,
                    sample.cpu_ticks,
                    now_ms,
                    processor_count,
                );
                let is_system = sample.session_id == 0
                    || name_matches(&PROTECTED_NAMES, &sample.name)
                    || AppInfo::is_protected_process_name(Some(&sample.name));
                self.known
                    .insert(sample.process_id, (sample.name.clone(), sample.session_id));
                ProcessInfo::new(
                    sample.process_id,
                    sample.name,
                    cpu,
                    sample.memory_bytes,
                    is_system,
                    sample.has_main_window,
                )
            })
            .collect();
        rows.sort_by(|left, right| {
            right
                .cpu_percent
                .total_cmp(&left.cpu_percent)
                .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
        });
        Ok(rows)
    }

    fn refuse(&self, process_id: u32) -> Result<(String, u32), String> {
        let Some((name, session_id)) = self.known.get(&process_id).cloned() else {
            return Err(format!("Process {process_id} is no longer running."));
        };
        if let Some(message) = refusal(
            process_id,
            &name,
            session_id,
            self.own_process_id,
            &self.product_name,
        ) {
            return Err(message);
        }
        Ok((name, session_id))
    }

    /// First End step: asks the window to close and waits. Never terminates; a still-running
    /// result asks the page for the explicit second confirm.
    ///
    /// # Errors
    ///
    /// Returns the refusal or backend error as the status message.
    pub fn request_close(&mut self, process_id: u32, wait_ms: u32) -> Result<EndOutcome, String> {
        let (name, _) = self.refuse(process_id)?;
        match self.backend.request_close(process_id, wait_ms) {
            Ok(outcome) => {
                let success = matches!(outcome, CloseOutcome::Closed | CloseOutcome::Gone);
                let needs_confirm = !success;
                if !matches!(outcome, CloseOutcome::StillRunning) {
                    self.sampler.retain(
                        &self
                            .known
                            .keys()
                            .copied()
                            .filter(|pid| *pid != process_id)
                            .collect::<Vec<_>>(),
                    );
                }
                Ok(EndOutcome {
                    success,
                    message: close_result_message(&name, &outcome),
                    needs_confirm,
                })
            }
            Err(message) => Ok(EndOutcome {
                success: false,
                message,
                needs_confirm: false,
            }),
        }
    }

    /// Second End step, only after the explicit confirm: terminates the process.
    ///
    /// # Errors
    ///
    /// Returns the refusal when the process is protected, missing or the manager never saw it.
    pub fn confirm_end(&mut self, process_id: u32) -> Result<EndOutcome, String> {
        let (name, _) = self.refuse(process_id)?;
        let outcome = self.backend.terminate(process_id);
        let success = matches!(outcome, TerminateOutcome::Ended);
        if success {
            self.known.remove(&process_id);
        }
        Ok(EndOutcome {
            success,
            message: end_result_message(&name, process_id, &outcome),
            needs_confirm: false,
        })
    }
}
