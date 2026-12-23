// SPDX-License-Identifier: GPL-3.0-or-later
//! `SafetyGuard`: the hard runtime veto for every cleanup action (card V10-R2-01).
//!
//! Pure function over a canonical Windows path plus the embedded deny tables. The C# oracle is
//! `app/src/Services/Cleanup/SafetyGuard.cs`; every verdict reason below is copied verbatim and
//! the shared golden vectors in `contracts/golden/fpm-cleanup/safety-guard.json` prove parity.

use crate::Error;
use crate::roots::SystemRoots;
use crate::tables::SafetyTables;
use crate::windows_path::canonicalize;

const REASON_EMPTY: &str = "The path is empty.";
const REASON_INVALID: &str = "The path is not a valid file-system path.";
const REASON_TOO_LONG: &str = "The path is too long.";
const REASON_WHITELIST: &str = "This path is on your whitelist.";
const REASON_DENIED_NAME: &str = "The name looks like settings, credentials or a database.";
const REASON_OUTSIDE_ROOT: &str = "The path is outside the folder this rule is allowed to touch.";
const REASON_REPARSE: &str =
    "The path or a parent is a junction or symlink; it will not be followed.";
const REASON_PROTECTED: &str = "The folder is protected by the hard deny-list.";
const REASON_ROOT_ITSELF: &str = "A rule root itself is never deleted, only its contents.";

/// Maximum accepted full-path length in UTF-16 code units, matching C# `string.Length`.
const MAX_PATH_LENGTH: usize = 32_000;

/// Windows reparse-point attribute (`FILE_ATTRIBUTE_REPARSE_POINT`).
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

/// User-controlled whitelist queried before any allow decision.
///
/// Mirrors C# `IWhitelistService.IsWhitelisted`; it receives the canonical full path.
pub trait Whitelist {
    /// Returns true when the path is covered by the user's whitelist and must be refused.
    fn is_whitelisted(&self, full_path: &str) -> bool;
}

/// Whitelist that never matches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoWhitelist;

impl Whitelist for NoWhitelist {
    fn is_whitelisted(&self, _full_path: &str) -> bool {
        false
    }
}

/// Why a path was refused, or that it is allowed.
///
/// Mirrors C# `SafetyVerdict`; reason strings are the exact oracle text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafetyVerdict {
    allowed: bool,
    reason: String,
}

impl SafetyVerdict {
    /// True when the path may be acted on.
    #[must_use]
    pub fn is_allowed(&self) -> bool {
        self.allowed
    }

    /// Empty when allowed; otherwise the oracle denial reason.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    fn allow() -> Self {
        Self {
            allowed: true,
            reason: String::new(),
        }
    }

    fn deny(reason: &str) -> Self {
        Self {
            allowed: false,
            reason: reason.to_owned(),
        }
    }
}

/// Hard runtime guard for cleanup paths.
///
/// A cleanup rule's own roots are the only folders it may touch; on top of that this refuses
/// system and user document trees, credential-like names, reparse points and anything the user
/// whitelisted. Construction fails closed when the Windows folder variables or embedded table
/// are unavailable.
#[derive(Debug)]
pub struct SafetyGuard<W: Whitelist = NoWhitelist> {
    tables: SafetyTables,
    whitelist: W,
}

impl<W: Whitelist> SafetyGuard<W> {
    /// Builds a guard from the process environment and the embedded safety table.
    ///
    /// # Errors
    ///
    /// Returns [`Error::EnvironmentMissing`] or [`Error::InvalidEnvironment`] when a Windows
    /// folder variable is absent or not UTF-8, and [`Error::InvalidJson`] or
    /// [`Error::InvalidSafetyData`] when the embedded table cannot be used.
    pub fn new(whitelist: W) -> Result<Self, Error> {
        let roots = SystemRoots::from_environment()?;
        Self::from_roots(&roots, whitelist)
    }

    /// Builds a guard from explicit roots for tests and deterministic callers.
    pub(crate) fn from_roots(roots: &SystemRoots, whitelist: W) -> Result<Self, Error> {
        Ok(Self {
            tables: SafetyTables::from_roots(roots)?,
            whitelist,
        })
    }

    /// Decides whether `path` (a file or folder) may be removed by a rule rooted at one of
    /// `allowed_roots`. The rule root itself is never a valid deletion target.
    pub fn evaluate<S: AsRef<str>>(&self, path: &str, allowed_roots: &[S]) -> SafetyVerdict {
        self.evaluate_core(path, allowed_roots, false)
    }

    /// Validates a rule's own root before its contents are enumerated. Same checks as
    /// [`Self::evaluate`], except the root itself is accepted.
    pub fn evaluate_root<S: AsRef<str>>(&self, path: &str, allowed_roots: &[S]) -> SafetyVerdict {
        self.evaluate_core(path, allowed_roots, true)
    }

    /// Returns whether the path is whitelisted by the underlying whitelist.
    pub fn is_whitelisted(&self, path: &str) -> bool {
        self.whitelist.is_whitelisted(path)
    }

    fn evaluate_core<S: AsRef<str>>(
        &self,
        path: &str,
        allowed_roots: &[S],
        allow_root_itself: bool,
    ) -> SafetyVerdict {
        if path.trim().is_empty() {
            return SafetyVerdict::deny(REASON_EMPTY);
        }
        let Ok(full) = canonicalize(path) else {
            return SafetyVerdict::deny(REASON_INVALID);
        };
        if full.encode_utf16().count() > MAX_PATH_LENGTH {
            return SafetyVerdict::deny(REASON_TOO_LONG);
        }
        if self.whitelist.is_whitelisted(&full) {
            return SafetyVerdict::deny(REASON_WHITELIST);
        }
        if self.tables.has_denied_name(&full) {
            return SafetyVerdict::deny(REASON_DENIED_NAME);
        }

        let Some(matched_root) = Self::match_allowed_root(&full, allowed_roots) else {
            return SafetyVerdict::deny(REASON_OUTSIDE_ROOT);
        };
        if has_reparse_point(&full, &matched_root) {
            return SafetyVerdict::deny(REASON_REPARSE);
        }
        if self.is_denied_path(&full) && !self.is_named_allowed_target(&full) {
            return SafetyVerdict::deny(REASON_PROTECTED);
        }
        if !allow_root_itself && paths_equal(&full, &matched_root) {
            return SafetyVerdict::deny(REASON_ROOT_ITSELF);
        }
        SafetyVerdict::allow()
    }

    fn match_allowed_root<S: AsRef<str>>(full: &str, allowed_roots: &[S]) -> Option<String> {
        for root in allowed_roots {
            let root = root.as_ref();
            if root.trim().is_empty() {
                continue;
            }
            let Ok(root_full) = canonicalize(root) else {
                continue;
            };
            if is_same_or_under(full, &root_full) {
                return Some(root_full);
            }
        }
        None
    }

    fn is_denied_path(&self, full: &str) -> bool {
        if self
            .tables
            .denied_exact_paths
            .iter()
            .any(|root| paths_equal(full, root))
        {
            return true;
        }
        self.tables
            .denied_subtrees
            .iter()
            .any(|root| is_same_or_under(full, root))
    }

    fn is_named_allowed_target(&self, full: &str) -> bool {
        self.tables
            .named_allowed_targets
            .iter()
            .any(|target| is_same_or_under(full, target))
    }
}

fn has_reparse_point(path: &str, allowed_root: &str) -> bool {
    let mut current = Some(path.to_owned());
    while let Some(candidate) = current {
        if candidate.trim().is_empty() {
            break;
        }
        let Ok(metadata) = std::fs::symlink_metadata(&candidate) else {
            // Mirrors C# `File.GetAttributes`: a vanished or inaccessible item is not refused
            // here; deletion skips it. Fails closed higher in the chain when an ancestor is a
            // reparse point.
            return false;
        };
        if is_reparse_point(&metadata) {
            return true;
        }
        if paths_equal(&candidate, allowed_root) {
            break;
        }
        current = parent_directory(&candidate);
    }
    false
}

#[cfg(windows)]
fn is_reparse_point(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
fn is_reparse_point(metadata: &std::fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn parent_directory(path: &str) -> Option<String> {
    if is_drive_root(path) {
        return None;
    }
    let index = path.rfind('\\')?;
    if index == 0 {
        return None;
    }
    let parent = &path[..index];
    if parent.len() == 2 && is_drive_letter_prefix(parent) {
        Some(format!("{parent}\\"))
    } else {
        Some(parent.to_owned())
    }
}

fn is_drive_root(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() == 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\'
}

fn is_drive_letter_prefix(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn paths_equal(left: &str, right: &str) -> bool {
    trim_ending_separator(left).to_lowercase() == trim_ending_separator(right).to_lowercase()
}

fn is_same_or_under(path: &str, root: &str) -> bool {
    let candidate = trim_ending_separator(path).to_lowercase();
    let parent = trim_ending_separator(root).to_lowercase();
    if candidate == parent {
        return true;
    }
    let prefix = if parent.ends_with('\\') {
        parent
    } else {
        format!("{parent}\\")
    };
    candidate.starts_with(&prefix)
}

fn trim_ending_separator(path: &str) -> &str {
    if is_drive_root(path) {
        path
    } else {
        path.trim_end_matches('\\')
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod props;
