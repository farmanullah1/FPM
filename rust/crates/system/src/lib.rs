// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM system pages (card V10-R3-01): the Process page logic ported from `PCManager.Core.Processes`,
//! `ProcessViewModel`, `ProcessRowViewModel` and `ProcessManager`.
//!
//! The C# build remains the oracle (L31); pure behaviour is checked with the golden vectors in
//! `contracts/golden/fpm-system/process.json`. The Win32 process wrapper lives in `fpm-win`; the
//! manager here holds the refusal rules, CPU sampling and the end/close flow so the shell can use
//! a fake backend in tests.

#![forbid(unsafe_code)]

mod list;
mod manager;
mod model;
#[cfg(windows)]
mod windows;

pub use list::{
    SUGGESTED_COUNT, background, filter_and_sort, footprint_text, foreground, is_background,
    is_user_app, suggested,
};
pub use manager::{
    CANCEL_STATUS, CloseOutcome, CpuSampler, EndOutcome, INITIAL_SUMMARY, ProcessBackend,
    ProcessManager, ProcessSample, REFUSAL_SESSION_ZERO, TerminateOutcome, close_result_message,
    end_prompt, end_result_message, refusal, sort_tie_key,
};
pub use model::{ICON_KEY, ProcessInfo, ROW_TEXT_SORT_OPTIONS, Tabs};

#[cfg(windows)]
pub use windows::WindowsProcessBackend;
