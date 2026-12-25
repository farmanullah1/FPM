// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM system pages (cards V10-R3-01, V10-R3-02): Process page logic ported from
//! `PCManager.Core.Processes`, `ProcessViewModel`, `ProcessRowViewModel` and `ProcessManager`;
//! Startup and boot-time logic ported from `StartupPageViewModel`, `StartupAppViewModel`,
//! `BootTimeViewModel` and `BootTimeModels`.
//!
//! The C# build remains the oracle (L31); pure behaviour is checked with the golden vectors in
//! `contracts/golden/fpm-system/`. The Win32 process wrapper lives in `fpm-win`; the manager here
//! holds the refusal rules, CPU sampling and the end/close flow so the shell can use a fake
//! backend in tests.

#![forbid(unsafe_code)]

mod boot_time;
mod list;
mod manager;
mod model;
mod startup;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_boot_time;
#[cfg(windows)]
mod windows_startup;

pub use boot_time::{
    BOOT_EVENT_LABEL, BootPerformanceSample, BootTimeAvailability, BootTimeReport, HISTORY_DEPTH,
    RawBootEvent, SOURCE_TEXT, build_report, parse_boot_events, parse_iso_utc_seconds,
};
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
pub use startup::{
    FILTERS, INITIAL_HEADER, READ_ONLY_NOTE, StartupApp, StartupSource, approved_enabled,
    baseline_ids, baseline_status, can_toggle, filter_apps, folder_entry_name, header_text,
    impact_text, publisher_text, refresh_error, signature_text, source_text, toggle_message,
    undo_done_status, undo_text,
};

#[cfg(windows)]
pub use windows::WindowsProcessBackend;
#[cfg(windows)]
pub use windows_boot_time::{BootTimeRead, read_boot_time};
#[cfg(windows)]
pub use windows_startup::read_startup_apps;
