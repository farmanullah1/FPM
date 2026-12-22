// SPDX-License-Identifier: GPL-3.0-or-later
//! One error type for `fpm-core` callers.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

/// Error returned by `fpm-core` helpers.
///
/// Messages are technical diagnostics only; user-facing text belongs to `fpm-i18n`.
#[derive(Debug)]
#[non_exhaustive]
pub enum CoreError {
    /// A folder, file or environment path could not be read or written.
    Io {
        /// Path involved in the failure.
        path: PathBuf,
        /// Underlying operating-system error.
        source: io::Error,
    },
    /// An environment variable needed to resolve a default path is missing or empty.
    EnvironmentMissing {
        /// Name of the missing variable, for example `LOCALAPPDATA`.
        name: &'static str,
    },
    /// A path text could not be normalised safely.
    InvalidPath {
        /// Input path text.
        path: String,
        /// Short reason the path was refused.
        reason: &'static str,
    },
}

impl fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "I/O error for {}: {source}", path.display())
            }
            Self::EnvironmentMissing { name } => {
                write!(formatter, "environment variable {name} is not set")
            }
            Self::InvalidPath { path, reason } => {
                write!(formatter, "invalid path '{path}': {reason}")
            }
        }
    }
}

impl Error for CoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::EnvironmentMissing { .. } | Self::InvalidPath { .. } => None,
        }
    }
}
