// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows process backend built on the audited wrappers in `fpm-win` (card V10-R3-01).

use crate::manager::{CloseOutcome, ProcessBackend, ProcessSample, TerminateOutcome};

/// Windows process backend built on the audited wrappers in `fpm-win`.
pub struct WindowsProcessBackend;

impl ProcessBackend for WindowsProcessBackend {
    fn snapshot(&mut self) -> Result<Vec<ProcessSample>, String> {
        let entries = fpm_win::process_snapshot().map_err(|error| error.to_string())?;
        Ok(entries
            .into_iter()
            .map(|entry| ProcessSample {
                process_id: entry.process_id,
                name: entry.name,
                cpu_ticks: entry.cpu_ticks,
                memory_bytes: i64::try_from(entry.memory_bytes).unwrap_or(i64::MAX),
                session_id: entry.session_id,
                has_main_window: entry.has_main_window,
            })
            .collect())
    }

    fn request_close(&mut self, process_id: u32, wait_ms: u32) -> Result<CloseOutcome, String> {
        let outcome = fpm_win::request_close_process(process_id, wait_ms)
            .map_err(|error| error.to_string())?;
        Ok(match outcome {
            fpm_win::CloseResult::Closed => CloseOutcome::Closed,
            fpm_win::CloseResult::StillRunning => CloseOutcome::StillRunning,
            fpm_win::CloseResult::NoWindow => CloseOutcome::NoWindow,
            fpm_win::CloseResult::Gone => CloseOutcome::Gone,
        })
    }

    fn terminate(&mut self, process_id: u32) -> TerminateOutcome {
        match fpm_win::terminate_process(process_id) {
            Ok(()) => TerminateOutcome::Ended,
            Err(error) if error.is_access_denied() => {
                TerminateOutcome::AccessDenied(error.to_string())
            }
            Err(error) if error.os_code() == Some(87) || error.os_code() == Some(3) => {
                TerminateOutcome::Missing(format!("Process {process_id} is no longer running."))
            }
            Err(error) => TerminateOutcome::Other(error.to_string()),
        }
    }
}
