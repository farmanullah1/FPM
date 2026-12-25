// SPDX-License-Identifier: GPL-3.0-or-later
//! Quarantine record models (card V10-R2-04), mirroring C# `QuarantineEntry`,
//! `QuarantineRefusalKind`, `QuarantineFileResult` and `QuarantinePurgeResult`.

use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::datetime::format_local_minute;
use crate::format::format_bytes;

/// One file moved out of a cleanup target into FPM's quarantine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct QuarantineEntry {
    /// Unique entry id (32 hex characters).
    pub id: String,
    /// Absolute path the file came from.
    pub original_path: String,
    /// Path relative to the quarantine root, below `files`.
    pub stored_path: String,
    /// Time the file was quarantined (UTC).
    #[serde(with = "crate::datetime::iso_utc")]
    pub quarantined_utc: SystemTime,
    /// Upper-case SHA-256 of the stored copy, or empty when it was too large to hash.
    #[serde(default)]
    pub sha256: String,
    /// Size of the file in bytes.
    pub bytes: u64,
    /// Rule id that produced the row.
    #[serde(default)]
    pub rule_id: String,
    /// Row name or reason shown in the restore list.
    #[serde(default)]
    pub reason: String,
}

impl QuarantineEntry {
    /// File name of the original path.
    #[must_use]
    pub fn name(&self) -> String {
        let trimmed = self.original_path.trim_end_matches(['\\', '/']);
        trimmed
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(trimmed)
            .to_owned()
    }

    /// Formatted size, e.g. `"7 B"`.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(i64::try_from(self.bytes).unwrap_or(i64::MAX))
    }

    /// Local `yyyy-MM-dd HH:mm` of the quarantine time.
    #[must_use]
    pub fn quarantined_text(&self) -> String {
        format_local_minute(self.quarantined_utc)
    }

    /// SHA-256 text, or `"not hashed"` when the copy was not hashed.
    #[must_use]
    pub fn hash_text(&self) -> String {
        if self.sha256.is_empty() {
            "not hashed".to_owned()
        } else {
            self.sha256.clone()
        }
    }

    /// `"{size} · {time} · {reason}"`.
    #[must_use]
    pub fn detail_text(&self) -> String {
        format!(
            "{} · {} · {}",
            self.size_text(),
            self.quarantined_text(),
            self.reason
        )
    }
}

/// Why one file in a quarantine batch was not moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuarantineRefusalKind {
    /// The file was moved.
    None,
    /// Locked, in use or gone by the time the move was attempted.
    Locked,
    /// The path or file type is never quarantined.
    Refused,
    /// The manifest could not be written or another unexpected error occurred.
    Failed,
}

/// Outcome for one file in a quarantine batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuarantineFileResult {
    /// Path that was requested.
    pub path: String,
    /// Entry when the file moved into quarantine.
    pub entry: Option<QuarantineEntry>,
    /// Why the file was not moved.
    pub refusal: QuarantineRefusalKind,
    /// Error text for refusals.
    pub error: Option<String>,
}

/// What one retention pass actually removed from the quarantine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuarantinePurgeResult {
    /// Entries and files removed.
    pub entries_removed: u32,
    /// Bytes of removed files.
    pub bytes_removed: u64,
}

impl QuarantinePurgeResult {
    /// Human-readable summary of the purge.
    #[must_use]
    pub fn message(&self) -> String {
        if self.entries_removed == 0 {
            "Nothing in the quarantine passed the retention or size limit.".to_owned()
        } else {
            format!(
                "Removed {} quarantined file(s), {}.",
                self.entries_removed,
                format_bytes(i64::try_from(self.bytes_removed).unwrap_or(i64::MAX))
            )
        }
    }
}

/// Result of a restore or similar action; mirrors C# `OperationResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationResult {
    /// True when the action completed.
    pub success: bool,
    /// Message shown to the user.
    pub message: String,
}

impl OperationResult {
    /// Successful result.
    #[must_use]
    pub fn ok(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
        }
    }

    /// Failed result.
    #[must_use]
    pub fn fail(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
        }
    }
}
