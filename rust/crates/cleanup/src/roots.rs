// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows known-folder roots for the safety tables.

use std::env;

use crate::Error;

/// Resolved environment roots matching the C# `Environment.GetFolderPath` values used by
/// `SafetyGuard`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SystemRoots {
    user_profile: String,
    local_app_data: String,
    roaming_app_data: String,
    program_data: String,
    windows: String,
    program_files: String,
    program_files_x86: String,
    system_drive: String,
}

impl SystemRoots {
    /// Reads the process environment and resolves the roots used by the deny tables.
    pub(crate) fn from_environment() -> Result<Self, Error> {
        let user_profile = required_env("USERPROFILE")?;
        let local_app_data = required_env("LOCALAPPDATA")?;
        let roaming_app_data = required_env("APPDATA")?;
        let program_data = required_env("ProgramData")?;
        let windows = first_env(&["SystemRoot", "WINDIR"])?;
        let program_files = required_env("ProgramFiles")?;
        let program_files_x86 = required_env("ProgramFiles(x86)")?;
        let system_drive = system_drive(&windows);
        Ok(Self {
            user_profile,
            local_app_data,
            roaming_app_data,
            program_data,
            windows,
            program_files,
            program_files_x86,
            system_drive,
        })
    }

    /// Replaces the `{TOKEN}` placeholders shared with the C# vector exporter.
    #[must_use]
    pub(crate) fn resolve(&self, template: &str) -> String {
        let mut value = template.to_owned();
        for (token, replacement) in [
            ("{USER_PROFILE}", self.user_profile.as_str()),
            ("{LOCAL_APPDATA}", self.local_app_data.as_str()),
            ("{ROAMING_APPDATA}", self.roaming_app_data.as_str()),
            ("{PROGRAM_DATA}", self.program_data.as_str()),
            ("{WINDOWS}", self.windows.as_str()),
            ("{PROGRAM_FILES_X86}", self.program_files_x86.as_str()),
            ("{PROGRAM_FILES}", self.program_files.as_str()),
            ("{SYSTEM_DRIVE}", self.system_drive.as_str()),
        ] {
            value = value.replace(token, replacement);
        }
        value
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

fn system_drive(windows: &str) -> String {
    let bytes = windows.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return format!("{}\\", &windows[..2]);
    }
    if let Ok(value) = required_env("SystemDrive") {
        return format!("{}\\", value.trim_end_matches(['\\', '/']));
    }
    "C:\\".to_owned()
}

#[cfg(test)]
impl SystemRoots {
    /// Deterministic fixture roots for unit and property tests; never read from the machine.
    pub(crate) fn fixture() -> Self {
        Self {
            user_profile: r"C:\Users\tester".to_owned(),
            local_app_data: r"C:\Users\tester\AppData\Local".to_owned(),
            roaming_app_data: r"C:\Users\tester\AppData\Roaming".to_owned(),
            program_data: r"C:\ProgramData".to_owned(),
            windows: r"C:\Windows".to_owned(),
            program_files: r"C:\Program Files".to_owned(),
            program_files_x86: r"C:\Program Files (x86)".to_owned(),
            system_drive: "C:\\".to_owned(),
        }
    }
}
