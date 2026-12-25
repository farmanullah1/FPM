// SPDX-License-Identifier: GPL-3.0-or-later
//! System Restore point models (card V10-R2-04), ported from C# `RestorePointInfo` and
//! `IRestorePointService`.
//!
//! Creating a restore point needs the elevated helper (`Checkpoint-Computer` from a fixed
//! command). The typed Rust helper is not built yet, so the production client reports the
//! helper as unavailable instead of claiming a restore point exists.

use crate::datetime::local_minute_from_text;

/// One read-only System Restore point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePointInfo {
    /// Windows restore sequence number.
    pub sequence_number: u32,
    /// Description shown by Windows.
    pub description: String,
    /// Local `yyyy-MM-dd HH:mm` creation time.
    pub created_local: String,
}

impl RestorePointInfo {
    /// Builds a restore point from an ISO local timestamp such as `2026-12-24T08:30:00`.
    #[must_use]
    pub fn new(sequence_number: u32, description: &str, created_local_iso: &str) -> Self {
        Self {
            sequence_number,
            description: description.to_owned(),
            created_local: local_minute_from_text(created_local_iso),
        }
    }

    /// `"{created} · {description}"`, matching C# `RestorePointInfo.DisplayText`.
    #[must_use]
    pub fn display_text(&self) -> String {
        format!("{} · {}", self.created_local, self.description)
    }
}

/// Service that asks Windows for a restore point; mirrors C# `IRestorePointService`.
pub trait RestorePointService {
    /// True when the elevated helper that runs `Checkpoint-Computer` is present.
    fn is_available(&self) -> bool;

    /// Requests one restore point and returns the message Windows reported.
    ///
    /// # Errors
    ///
    /// Returns a message when the helper is missing or the request failed.
    fn create(&self) -> Result<String, String>;
}

/// Honest client used until the typed helper exists: no helper, so no request is made.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MissingRestorePointHelper;

impl RestorePointService for MissingRestorePointHelper {
    fn is_available(&self) -> bool {
        false
    }

    fn create(&self) -> Result<String, String> {
        Err("The elevated helper is not available.".to_owned())
    }
}
