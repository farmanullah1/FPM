// SPDX-License-Identifier: GPL-3.0-or-later
//! One Boost run state machine ported from C# `BoostCoordinator` (card V10-R3-03). The backend
//! trait lets the shell use the real `fpm-win` trim and safe temp cleaner while tests replay the
//! golden runs with a fake backend.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fpm_core::format_bytes;

use crate::boost::{BoostPhase, BoostPolicy, BoostTrigger};
use crate::memory::{MemorySnapshot, MemoryTrimResult};

/// Error returned by a Boost backend run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoostRunError {
    /// The run was cancelled on request.
    Cancelled,
    /// The run failed with a message shown after `Boost failed: `.
    Failed(String),
}

/// Backend operations one Boost run needs.
pub trait BoostBackend {
    /// Reads the current physical memory snapshot.
    fn memory_snapshot(&mut self) -> MemorySnapshot;
    /// Trims eligible process working sets, checking `cancelled` between processes.
    ///
    /// # Errors
    ///
    /// Returns [`BoostRunError::Cancelled`] when cancelled or a failure message otherwise.
    fn optimize(&mut self, cancelled: &dyn Fn() -> bool)
    -> Result<MemoryTrimResult, BoostRunError>;
    /// Releases safe-tier user temporary files older than 48 hours.
    ///
    /// # Errors
    ///
    /// Returns [`BoostRunError::Cancelled`] when cancelled or a failure message otherwise.
    fn clean_safe_temp_files(&mut self, cancelled: &dyn Fn() -> bool)
    -> Result<i64, BoostRunError>;
}

/// Shared Boost coordinator, matching C# `BoostCoordinator`.
#[derive(Debug, Clone)]
pub struct BoostCoordinator {
    phase: BoostPhase,
    headline: String,
    result_text: String,
    temp_freed_bytes: i64,
    last_result: Option<MemoryTrimResult>,
    was_cancelled: bool,
    cancel: Arc<AtomicBool>,
}

impl Default for BoostCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl BoostCoordinator {
    /// Creates the idle coordinator with the oracle initial texts.
    #[must_use]
    pub fn new() -> Self {
        Self {
            phase: BoostPhase::Idle,
            headline: "Ready".to_owned(),
            result_text: String::new(),
            temp_freed_bytes: 0,
            last_result: None,
            was_cancelled: false,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Current phase.
    #[must_use]
    pub const fn phase(&self) -> BoostPhase {
        self.phase
    }

    /// Current status headline.
    #[must_use]
    pub fn headline(&self) -> &str {
        &self.headline
    }

    /// Result text of the last successful run.
    #[must_use]
    pub fn result_text(&self) -> &str {
        &self.result_text
    }

    /// Temporary bytes released by the last successful run.
    #[must_use]
    pub const fn temp_freed_bytes(&self) -> i64 {
        self.temp_freed_bytes
    }

    /// Trim result of the last successful run.
    #[must_use]
    pub const fn last_result(&self) -> Option<&MemoryTrimResult> {
        self.last_result.as_ref()
    }

    /// True when the last run stopped on request.
    #[must_use]
    pub const fn was_cancelled(&self) -> bool {
        self.was_cancelled
    }

    /// True while measuring or working.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        BoostPolicy::is_busy(self.phase)
    }

    /// Shared flag a shell worker can check and set; `cancel` only sets it while busy.
    #[must_use]
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel)
    }

    /// Requests cancellation while a run is busy.
    pub fn cancel(&self) {
        if self.is_busy() {
            self.cancel.store(true, Ordering::SeqCst);
        }
    }

    /// Runs one Boost. A second call while busy is ignored.
    pub fn run(
        &mut self,
        backend: &mut dyn BoostBackend,
        trigger: BoostTrigger,
        allow_temp_cleanup: bool,
    ) {
        if self.is_busy() {
            return;
        }
        self.was_cancelled = false;
        self.cancel.store(false, Ordering::SeqCst);
        self.set_phase(BoostPhase::Measuring, "Measuring memory…");

        let cancel = Arc::clone(&self.cancel);
        let cancelled = move || cancel.load(Ordering::SeqCst);

        let _before = backend.memory_snapshot();
        self.set_phase(BoostPhase::Working, "Trimming process working sets…");

        let trim = match backend.optimize(&cancelled) {
            Ok(trim) => trim,
            Err(BoostRunError::Cancelled) => {
                self.cancelled();
                return;
            }
            Err(BoostRunError::Failed(message)) => {
                self.failed(&message);
                return;
            }
        };

        let mut freed = 0_i64;
        if BoostPolicy::allows_temp_cleanup(trigger, allow_temp_cleanup) {
            self.set_phase(BoostPhase::Working, "Releasing temporary files…");
            match backend.clean_safe_temp_files(&cancelled) {
                Ok(bytes) => freed = bytes,
                Err(BoostRunError::Cancelled) => {
                    self.cancelled();
                    return;
                }
                Err(BoostRunError::Failed(message)) => {
                    self.failed(&message);
                    return;
                }
            }
        }

        self.temp_freed_bytes = freed;
        self.result_text = format!(
            "{} of temporary files were released · memory {}% → {}%",
            format_bytes(freed),
            trim.before.load_percent,
            trim.after.load_percent
        );
        let headline = describe(&trim, freed);
        self.last_result = Some(trim);
        self.set_phase(BoostPhase::Completed, &headline);
    }

    /// Settles a completed run back to idle, matching `ReturnToIdleAfterResultAsync`.
    pub fn settle(&mut self) {
        if self.phase == BoostPhase::Completed {
            self.set_phase(BoostPhase::Idle, "Ready");
        }
    }

    fn cancelled(&mut self) {
        self.was_cancelled = true;
        self.set_phase(BoostPhase::Idle, "Boost cancelled.");
    }

    fn failed(&mut self, message: &str) {
        self.set_phase(BoostPhase::Failed, &format!("Boost failed: {message}"));
    }

    fn set_phase(&mut self, phase: BoostPhase, headline: &str) {
        self.phase = phase;
        headline.clone_into(&mut self.headline);
    }
}

fn describe(trim: &MemoryTrimResult, freed: i64) -> String {
    let files = if freed > 0 {
        format!("{} of temporary files were released", format_bytes(freed))
    } else {
        "No temporary files were released".to_owned()
    };
    format!(
        "{files} · memory {}% → {}%",
        trim.before.load_percent, trim.after.load_percent
    )
}
