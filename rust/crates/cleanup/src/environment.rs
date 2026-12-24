// SPDX-License-Identifier: GPL-3.0-or-later
//! Cleanup catalog roots and file-system probes (card V10-R2-02).
//!
//! `CatalogRoots` holds the resolved Windows known folders that expand the `{TOKEN}` path
//! templates in `data/cleanup/rules.json`. `FsProbe` is the read-only existence and directory
//! listing interface used by discovery; production uses the real disk, tests use a synthetic
//! set so golden vectors never depend on the machine.

use std::env;
use std::path::Path;

use crate::Error;

/// Resolved known-folder roots used to expand catalog path templates.
///
/// Mirrors the values the C# `CleanupCatalogEnvironment` reads from
/// `Environment.GetFolderPath` and `Path.GetTempPath`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogRoots {
    /// `%LOCALAPPDATA%`
    pub local_app_data: String,
    /// `%APPDATA%`
    pub roaming_app_data: String,
    /// `%USERPROFILE%`
    pub user_profile: String,
    /// `%ProgramData%`
    pub program_data: String,
    /// `%SystemRoot%` / `%WINDIR%`
    pub windows: String,
    /// Temp folder, always with a trailing backslash like `Path.GetTempPath()`.
    pub temp_path: String,
}

impl CatalogRoots {
    /// Reads the process environment. Fails when a needed Windows folder variable is absent.
    ///
    /// # Errors
    ///
    /// Returns [`Error::EnvironmentMissing`] or [`Error::InvalidEnvironment`] when a folder
    /// variable is absent, empty or not valid UTF-8.
    pub fn from_environment() -> Result<Self, Error> {
        let local_app_data = required_env("LOCALAPPDATA")?;
        let roaming_app_data = required_env("APPDATA")?;
        let user_profile = required_env("USERPROFILE")?;
        let program_data = required_env("ProgramData")?;
        let windows = first_env(&["SystemRoot", "WINDIR"])?;
        let mut temp_path = required_env("TEMP")?;
        if !temp_path.ends_with('\\') {
            temp_path.push('\\');
        }
        Ok(Self {
            local_app_data,
            roaming_app_data,
            user_profile,
            program_data,
            windows,
            temp_path,
        })
    }

    /// Replaces every supported `{TOKEN}` placeholder in `template` with its resolved folder.
    #[must_use]
    pub fn resolve(&self, template: &str) -> String {
        let mut value = template.to_owned();
        for (token, replacement) in [
            ("{USER_PROFILE}", self.user_profile.as_str()),
            ("{LOCAL_APPDATA}", self.local_app_data.as_str()),
            ("{ROAMING_APPDATA}", self.roaming_app_data.as_str()),
            ("{PROGRAM_DATA}", self.program_data.as_str()),
            ("{WINDOWS}", self.windows.as_str()),
            ("{TEMP}", self.temp_path.as_str()),
        ] {
            value = value.replace(token, replacement);
        }
        value
    }
}

/// Joins a Windows folder and a child path with a single backslash.
///
/// Mirrors `Path.Combine` for the non-empty paths the rule document contains; a parent that
/// already ends with a backslash (the temp folder token) is not doubled.
#[must_use]
pub(crate) fn join(parent: &str, child: &str) -> String {
    if parent.ends_with('\\') {
        format!("{parent}{child}")
    } else {
        format!("{parent}\\{child}")
    }
}

/// Read-only file-system probes used by rule discovery.
pub trait FsProbe {
    /// True when the folder exists on disk (or in the synthetic test set).
    fn directory_exists(&self, path: &str) -> bool;

    /// True when the file exists on disk (or in the synthetic test set).
    fn file_exists(&self, path: &str) -> bool;

    /// Returns the immediate child folder paths of `parent`, sorted case-insensitively for a
    /// stable discovery order.
    fn directories(&self, parent: &str) -> Vec<String>;
}

/// Real-disk probe used by the running application.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcessFs;

impl FsProbe for ProcessFs {
    fn directory_exists(&self, path: &str) -> bool {
        !path.trim().is_empty() && Path::new(path).is_dir()
    }

    fn file_exists(&self, path: &str) -> bool {
        !path.trim().is_empty() && Path::new(path).is_file()
    }

    fn directories(&self, parent: &str) -> Vec<String> {
        let Ok(read) = std::fs::read_dir(parent) else {
            return Vec::new();
        };
        let mut children: Vec<String> = read
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.path().to_string_lossy().into_owned())
            .collect();
        children.sort_by_key(|path| path.to_lowercase());
        children
    }
}

fn required_env(name: &'static str) -> Result<String, Error> {
    let value = env::var_os(name).ok_or(Error::EnvironmentMissing { name })?;
    let text = value
        .into_string()
        .map_err(|_| Error::InvalidEnvironment { name })?;
    if text.trim().is_empty() {
        return Err(Error::EnvironmentMissing { name });
    }
    Ok(text)
}

fn first_env(names: &[&'static str]) -> Result<String, Error> {
    for &name in names {
        if let Some(value) = env::var_os(name) {
            let text = value
                .into_string()
                .map_err(|_| Error::InvalidEnvironment { name })?;
            if !text.trim().is_empty() {
                return Ok(text);
            }
        }
    }
    Err(Error::EnvironmentMissing { name: names[0] })
}

#[cfg(test)]
mod tests {
    use super::{CatalogRoots, join};

    #[test]
    fn resolve_replaces_every_supported_token() {
        let roots = CatalogRoots {
            local_app_data: "C:\\Local".to_owned(),
            roaming_app_data: "C:\\Roaming".to_owned(),
            user_profile: "C:\\User".to_owned(),
            program_data: "C:\\ProgramData".to_owned(),
            windows: "C:\\Windows".to_owned(),
            temp_path: "C:\\Temp\\".to_owned(),
        };
        assert_eq!(
            roots.resolve("{TEMP}NuGetScratch"),
            "C:\\Temp\\NuGetScratch"
        );
        assert_eq!(roots.resolve("{TEMP}"), "C:\\Temp\\");
        assert_eq!(
            roots.resolve("{LOCAL_APPDATA}\\Microsoft\\Edge"),
            "C:\\Local\\Microsoft\\Edge"
        );
        assert_eq!(
            roots.resolve("{ROAMING_APPDATA}\\Cursor"),
            "C:\\Roaming\\Cursor"
        );
        assert_eq!(
            roots.resolve("{USER_PROFILE}\\.cursor"),
            "C:\\User\\.cursor"
        );
        assert_eq!(
            roots.resolve("{PROGRAM_DATA}\\Microsoft\\WER"),
            "C:\\ProgramData\\Microsoft\\WER"
        );
        assert_eq!(roots.resolve("{WINDOWS}\\Logs"), "C:\\Windows\\Logs");
        assert_eq!(roots.resolve("plain"), "plain");
    }

    #[test]
    fn join_keeps_a_single_separator() {
        assert_eq!(join("C:\\Windows", "Temp"), "C:\\Windows\\Temp");
        assert_eq!(join("C:\\Temp\\", "NuGetScratch"), "C:\\Temp\\NuGetScratch");
    }
}
