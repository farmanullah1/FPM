// SPDX-License-Identifier: GPL-3.0-or-later
//! Per-user "Start with Windows" registration (port of C# `AppStartupService`).
//! Writes only `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\FPM`.

use fpm_core::AppInfo;

fn product_name() -> &'static str {
    let is_dev = std::env::args().any(|arg| arg.eq_ignore_ascii_case("--dev"));
    AppInfo::product_name(is_dev)
}

/// True when the FPM Run value holds non-blank text and portable mode is not active.
#[must_use]
pub fn is_registered() -> bool {
    if crate::audio_guard_actions::is_portable_mode() {
        return false;
    }
    #[cfg(windows)]
    {
        fpm_win::run_value_get(AppInfo::RUN_VALUE_NAME)
            .is_some_and(|value| !value.trim().is_empty())
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Writes or removes the FPM Run value.
///
/// # Errors
///
/// Returns the .NET oracle message when portable mode blocks the write or Windows refuses it.
pub fn set_enabled(enabled: bool, toolbar_only: bool) -> Result<String, String> {
    if crate::audio_guard_actions::is_portable_mode() {
        return Err(crate::audio_guard_actions::PORTABLE_BLOCKED_REASON.to_owned());
    }
    let name = AppInfo::RUN_VALUE_NAME;
    #[cfg(windows)]
    {
        let product = product_name();
        if !enabled {
            if !fpm_win::run_value_delete(name) {
                return Err("The FPM sign-in entry could not be removed.".to_owned());
            }
            return Ok(format!("{product} will no longer start with Windows."));
        }
        let executable = std::env::current_exe()
            .map_err(|_| "The executable path could not be resolved.".to_owned())?;
        let executable = executable.to_string_lossy();
        let command = if toolbar_only {
            format!("\"{executable}\" --toolbar-only")
        } else {
            format!("\"{executable}\"")
        };
        if !fpm_win::run_value_set(name, &command) {
            return Err("The FPM sign-in entry could not be written.".to_owned());
        }
        Ok(format!("{product} will now start with Windows."))
    }
    #[cfg(not(windows))]
    {
        let _ = (name, enabled, toolbar_only);
        Err("Start with Windows is only available on Windows.".to_owned())
    }
}
