// SPDX-License-Identifier: GPL-3.0-or-later
//! Health check runner ported from C# `HealthCheckRunner.cs` (card V10-R3-05): runs stages in
//! canonical order, isolates a failing probe as Unavailable with its reason, and returns a partial
//! report when cancelled.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::health_models::{
    HealthCheckOutcome, HealthCheckReport, HealthCheckStageResult, HealthStage,
};

/// What one probe returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeResult {
    /// The stage answered (Done or Unavailable with detail).
    Answered(HealthCheckStageResult),
    /// The stage noticed the cancellation request.
    Cancelled,
    /// The stage failed; the runner turns it into Unavailable `Could not check: {message}`.
    Failed(String),
}

/// One injected stage: a stage and the read-only work it performs.
pub struct HealthCheckProbe {
    /// Stage identity.
    pub stage: HealthStage,
    /// Work to run; gets the shared cancellation flag.
    pub run: Box<dyn FnMut(&AtomicBool) -> ProbeResult>,
}

impl HealthCheckProbe {
    /// Builds a probe for `stage` from a closure.
    #[must_use]
    pub fn new<F>(stage: HealthStage, run: F) -> Self
    where
        F: FnMut(&AtomicBool) -> ProbeResult + 'static,
    {
        Self {
            stage,
            run: Box::new(run),
        }
    }
}

/// The ordered list of probes (`HealthCheckRunner`).
pub struct HealthCheckRunner {
    probes: Vec<HealthCheckProbe>,
}

impl HealthCheckRunner {
    /// Orders probes by canonical stage order and refuses duplicate stages.
    ///
    /// # Errors
    ///
    /// Returns `"Each health stage may appear only once."` when a stage repeats.
    pub fn new(mut probes: Vec<HealthCheckProbe>) -> Result<Self, String> {
        probes.sort_by_key(|probe| probe.stage.order_of());
        for (index, probe) in probes.iter().enumerate() {
            if probes[..index]
                .iter()
                .any(|earlier| earlier.stage == probe.stage)
            {
                return Err("Each health stage may appear only once.".to_owned());
            }
        }
        Ok(Self { probes })
    }

    /// The ordered probes.
    #[must_use]
    pub fn probes(&self) -> &[HealthCheckProbe] {
        &self.probes
    }

    /// Runs every probe in order. `progress` receives the running row and each answer; a skipped
    /// stage after cancellation is not sent to `progress`, matching the oracle runner.
    pub fn run(
        &mut self,
        cancel: &AtomicBool,
        progress: &mut dyn FnMut(&HealthCheckStageResult),
    ) -> HealthCheckReport {
        let mut results: Vec<HealthCheckStageResult> = self
            .probes
            .iter()
            .map(|probe| {
                HealthCheckStageResult::new(
                    probe.stage,
                    HealthCheckOutcome::Pending,
                    "Not checked yet.",
                )
            })
            .collect();
        let mut cancelled = false;

        for index in 0..self.probes.len() {
            let stage = self.probes[index].stage;

            if cancelled || cancel.load(Ordering::Relaxed) {
                cancelled = true;
                let row = &mut results[index];
                row.outcome = HealthCheckOutcome::NotRun;
                "Not checked — the check was cancelled.".clone_into(&mut row.detail);
                continue;
            }

            let running = &mut results[index];
            running.outcome = HealthCheckOutcome::Running;
            "Scanning…".clone_into(&mut running.detail);
            progress(running);

            match (self.probes[index].run)(cancel) {
                ProbeResult::Answered(mut answer) => {
                    answer.stage = stage;
                    stage.title().clone_into(&mut answer.title);
                    results[index] = answer;
                }
                ProbeResult::Cancelled => {
                    cancelled = true;
                    let row = &mut results[index];
                    row.outcome = HealthCheckOutcome::Cancelled;
                    "Stopped — the check was cancelled.".clone_into(&mut row.detail);
                }
                ProbeResult::Failed(message) => {
                    let row = &mut results[index];
                    row.outcome = HealthCheckOutcome::Unavailable;
                    row.detail = format!("Could not check: {message}");
                    row.bytes = None;
                    row.items = None;
                }
            }

            progress(&results[index]);
        }

        let completed = !cancelled && results.iter().all(HealthCheckStageResult::is_answered);
        HealthCheckReport {
            stages: results,
            completed,
            cancelled,
        }
    }
}

/// What each stage reads, in one line (`HealthCheckViewModel` row `CheckText`).
pub const CHECK_TEXTS: [&str; 7] = [
    "OS build, uptime, RAM, drives and thermal",
    "Adapter, gateway, DNS and internet reachability",
    "Read-only scan of safe and caution cleanup items",
    "Installed apps, sizes and rarely used candidates",
    "Recent items, jump lists and Run dialog history",
    "Drift from FPM's recorded default settings",
    "Enabled startup entries and their measured impact",
];
