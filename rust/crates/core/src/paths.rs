// SPDX-License-Identifier: GPL-3.0-or-later
//! Application data paths and one lexical path normaliser for the Rust port.

use std::path::{Path, PathBuf};

use crate::CoreError;
use crate::identity::AppInfo;

/// Per-user data root and the files below it (port of `AppInfo.DataFolder`, `SettingsFile` and
/// `LogFolder`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    root: PathBuf,
}

impl AppPaths {
    /// Creates the paths rooted at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The installed per-user data folder: `%LOCALAPPDATA%\FPM`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::EnvironmentMissing`] when `LOCALAPPDATA` is missing or empty.
    pub fn default_root() -> Result<PathBuf, CoreError> {
        let base = std::env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .ok_or(CoreError::EnvironmentMissing {
                name: "LOCALAPPDATA",
            })?;
        Ok(PathBuf::from(base).join(AppInfo::DATA_FOLDER_NAME))
    }

    /// The installed per-user paths.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::EnvironmentMissing`] when `LOCALAPPDATA` is missing or empty.
    pub fn default_paths() -> Result<Self, CoreError> {
        Ok(Self::new(Self::default_root()?))
    }

    /// Data root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `settings.json` below the data root.
    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    /// `logs` folder below the data root.
    #[must_use]
    pub fn log_folder(&self) -> PathBuf {
        self.root.join("logs")
    }
}

/// Normalises separators, long-path prefixes, `.` segments and trailing separators.
///
/// This is a purely lexical helper: it never touches the disk, never resolves junctions or
/// symlinks, and leaves 8.3 short names and trailing dots/spaces untouched. Non-UTF-8 paths are
/// returned unchanged. Windows paths use `\`; relative paths stay relative.
#[must_use]
pub fn normalize_path(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    if text.is_empty() {
        return PathBuf::new();
    }

    let unified = text.replace('/', "\\");
    let (prefix, rest) = split_prefix(&unified);
    let absolute = rest.starts_with('\\') || rest.as_bytes().get(1) == Some(&b':');
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('\\') {
        match part {
            "" | "." => {}
            ".." => {
                if let Some(last) = parts.last().copied()
                    && last != ".."
                {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }

    let joined = parts.join("\\");
    match prefix {
        Prefix::Drive => {
            if joined.is_empty() || joined.ends_with(':') {
                format!("{joined}\\")
            } else {
                joined
            }
        }
        Prefix::Unc => format!("\\\\{joined}"),
        Prefix::Extended => format!("\\\\?\\{joined}"),
        Prefix::ExtendedUnc => format!("\\\\?\\UNC\\{joined}"),
        Prefix::None => joined,
    }
    .into()
}

enum Prefix {
    None,
    Drive,
    Unc,
    Extended,
    ExtendedUnc,
}

fn split_prefix(unified: &str) -> (Prefix, String) {
    if let Some(rest) = strip_ascii_case_prefix(unified, "\\\\?\\UNC\\") {
        return (Prefix::ExtendedUnc, rest.to_owned());
    }
    if let Some(rest) = unified.strip_prefix("\\\\?\\") {
        return (Prefix::Extended, rest.to_owned());
    }
    if let Some(rest) = unified.strip_prefix("\\\\") {
        return (Prefix::Unc, rest.to_owned());
    }
    if unified.len() >= 2
        && unified.as_bytes()[0].is_ascii_alphabetic()
        && unified.as_bytes()[1] == b':'
    {
        return (Prefix::Drive, unified.to_owned());
    }
    (Prefix::None, unified.to_owned())
}

fn strip_ascii_case_prefix<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    if value.len() >= prefix.len()
        && value.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
    {
        Some(&value[prefix.len()..])
    } else {
        None
    }
}
