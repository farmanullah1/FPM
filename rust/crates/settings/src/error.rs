// SPDX-License-Identifier: GPL-3.0-or-later
//! Error type for `fpm-settings`.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

/// Errors returned by [`crate::SettingsStore`] and schema upgrade helpers.
#[derive(Debug)]
#[non_exhaustive]
pub enum SettingsError {
    /// Refused to write because the file on disk has a newer schema version.
    NewerSchemaOnDisk {
        /// Schema version read from disk.
        found: i32,
        /// Maximum schema version understood by this build.
        supported: i32,
        /// Path that was left untouched.
        path: PathBuf,
    },
    /// Backing up a legacy file failed, so the migration did not run.
    BackupFailed {
        /// Source file path.
        path: PathBuf,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// Running the schema upgrade failed; original bytes were restored.
    UpgradeFailed {
        /// Source file path.
        path: PathBuf,
        /// Reason reported by the upgrade callback.
        message: String,
    },
    /// Reading or writing settings failed.
    Io {
        /// Path involved in the failed operation.
        path: PathBuf,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// Serializing or deserializing settings JSON failed.
    Json {
        /// Underlying `serde_json` error.
        source: serde_json::Error,
    },
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NewerSchemaOnDisk {
                found,
                supported,
                path,
            } => write!(
                f,
                "settings file {} uses newer schema version {found} (supported: {supported})",
                path.display()
            ),
            Self::BackupFailed { path, source } => {
                write!(f, "failed to back up {}: {source}", path.display())
            }
            Self::UpgradeFailed { path, message } => {
                write!(f, "failed to upgrade {}: {message}", path.display())
            }
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Json { source } => write!(f, "settings JSON error: {source}"),
        }
    }
}

impl Error for SettingsError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::BackupFailed { source, .. } | Self::Io { source, .. } => Some(source),
            Self::Json { source } => Some(source),
            Self::NewerSchemaOnDisk { .. } | Self::UpgradeFailed { .. } => None,
        }
    }
}
