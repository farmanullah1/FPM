// SPDX-License-Identifier: GPL-3.0-or-later
//! One error type for `fpm-diag` callers.
//!
//! Messages are technical diagnostics only; user-facing text belongs to `fpm-i18n`.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

/// Error returned by `fpm-diag` helpers.
#[derive(Debug)]
#[non_exhaustive]
pub enum DiagError {
    /// A report file or directory could not be read or written.
    Io {
        /// Path involved in the failure.
        path: PathBuf,
        /// Underlying operating-system error.
        source: io::Error,
    },
    /// The watchdog thread has stopped and cannot accept heartbeats.
    WatchdogStopped,
}

impl fmt::Display for DiagError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(
                    formatter,
                    "diagnostics I/O error for {}: {source}",
                    path.display()
                )
            }
            Self::WatchdogStopped => write!(formatter, "watchdog is stopped"),
        }
    }
}

impl Error for DiagError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::WatchdogStopped => None,
        }
    }
}
