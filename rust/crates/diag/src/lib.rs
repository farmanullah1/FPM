// SPDX-License-Identifier: GPL-3.0-or-later
//! Local diagnostics for the Rust port (card V10-R1-05).
//!
//! Two pieces, both local only: nothing here uploads anything or uses the network.
//!
//! * A panic hook writes a **redacted** crash report into the log folder (port of C#
//!   `CrashReportFormatter` plus the `AppDomain.UnhandledException` / dispatcher handlers).
//! * A heartbeat watchdog reports when the UI thread stopped answering for longer than the
//!   threshold (port of C# `UiThreadWatchdog`).
//!
//! Paths and user names are removed with [`fpm_core::redact_text`] before anything is written.

#![forbid(unsafe_code)]

mod error;
mod panic_hook;
mod report;
mod timestamp;
mod watchdog;

pub use error::DiagError;
pub use panic_hook::{install_panic_hook, report_folder, set_report_folder};
pub use report::{
    CrashReport, format_report, watchdog_report, write_report, write_report_with_context,
};
pub use watchdog::{Stall, Watchdog};

/// Longest panic-message chain written to a report (C# writes at most six).
pub const MAX_CAUSES: usize = 6;

/// Prefix of every crash report file name, matching the C# build.
pub const CRASH_FILE_PREFIX: &str = "crash-";
