// SPDX-License-Identifier: GPL-3.0-or-later
//! Redacted crash report text and files (port of C# `CrashReportFormatter`).

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use fpm_core::{AppInfo, RedactionContext, redact_text};

use crate::error::DiagError;
use crate::timestamp::{file_stamp, now_utc};
use crate::{CRASH_FILE_PREFIX, MAX_CAUSES};

/// What happened, before redaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashReport<'a> {
    /// Where the failure was caught, for example `panic` or `watchdog`.
    pub source: &'a str,
    /// Panic or error message.
    pub message: &'a str,
    /// Code location, when the runtime gives one.
    pub location: Option<&'a str>,
    /// Backtrace text, when captured.
    pub backtrace: Option<&'a str>,
    /// Message of each cause, outermost first.
    pub causes: Vec<String>,
}

impl<'a> CrashReport<'a> {
    /// A report with no location, backtrace or causes.
    #[must_use]
    pub const fn new(source: &'a str, message: &'a str) -> Self {
        Self {
            source,
            message,
            location: None,
            backtrace: None,
            causes: Vec::new(),
        }
    }
}

/// Builds the redacted report text the crash dialog and the file both show.
#[must_use]
pub fn format_report(report: &CrashReport<'_>, context: &RedactionContext) -> String {
    let mut text = String::new();
    let _ = write!(
        text,
        "{} {} \u{2014} Local Crash Report",
        AppInfo::PRODUCT_NAME,
        env!("CARGO_PKG_VERSION")
    );
    text.push('\n');
    let _ = write!(text, "Timestamp (UTC): {}", now_utc());
    text.push('\n');
    let _ = write!(text, "Source: {}", redact_text(report.source, context));
    text.push('\n');
    let _ = write!(text, "OS: {}", os_description());
    text.push('\n');
    text.push_str("Runtime: Rust\n");
    text.push('\n');

    text.push_str("Message: ");
    text.push_str(&redact_text(report.message, context));
    text.push('\n');
    if let Some(location) = report.location {
        text.push_str("Location: ");
        text.push_str(&redact_text(location, context));
        text.push('\n');
    }

    for (index, cause) in report.causes.iter().take(MAX_CAUSES).enumerate() {
        let _ = write!(text, "--- Cause {} ---", index + 1);
        text.push('\n');
        text.push_str(&redact_text(cause, context));
        text.push('\n');
    }

    if let Some(backtrace) = report.backtrace.filter(|text| !text.trim().is_empty()) {
        text.push_str("Backtrace:\n");
        text.push_str(&redact_text(backtrace, context));
        text.push('\n');
    }

    text
}

/// Writes `report` into `folder` with the current process environment redacted.
///
/// # Errors
///
/// Returns [`DiagError::Io`] when the folder or file cannot be written.
pub fn write_report(folder: &Path, report: &CrashReport<'_>) -> Result<PathBuf, DiagError> {
    write_report_with_context(folder, report, &RedactionContext::from_environment())
}

/// Writes `report` into `folder`, redacting with `context`.
///
/// The file is `crash-YYYYMMDD-HHMMSS-mmm.txt`, the same name shape as the C# build. A second
/// crash in the same millisecond gets a numeric suffix instead of overwriting the first report.
///
/// # Errors
///
/// Returns [`DiagError::Io`] when the folder or file cannot be written.
pub fn write_report_with_context(
    folder: &Path,
    report: &CrashReport<'_>,
    context: &RedactionContext,
) -> Result<PathBuf, DiagError> {
    fs::create_dir_all(folder).map_err(|source| DiagError::Io {
        path: folder.to_path_buf(),
        source,
    })?;

    let stamp = file_stamp(SystemTime::now());
    let mut path = folder.join(format!("{CRASH_FILE_PREFIX}{stamp}.txt"));
    let mut suffix = 1_u32;
    while path.exists() {
        path = folder.join(format!("{CRASH_FILE_PREFIX}{stamp}-{suffix}.txt"));
        suffix += 1;
    }

    fs::write(&path, format_report(report, context)).map_err(|source| DiagError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Builds a watchdog [`CrashReport`] for a missed heartbeat.
#[must_use]
pub fn watchdog_report() -> CrashReport<'static> {
    CrashReport::new(
        "watchdog",
        "watchdog timeout: no heartbeat received before the deadline",
    )
}

fn os_description() -> String {
    // No Win32 call here: the report must stay usable on any machine, including CI.
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}
