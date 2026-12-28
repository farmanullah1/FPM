// SPDX-License-Identifier: GPL-3.0-or-later
//! Uninstall command splitting, result texts, signature texts and details helpers, ported from
//! C# `InstalledAppService`, `AppxPackageService`, `AppSignatureService` and
//! `DeepUninstallViewModel.Details`/`FormatStartupMatches` (card V10-R3-10).

/// How long a started uninstaller may run before the result becomes "still running".
pub const UNINSTALLER_TIMEOUT_MINUTES: i64 = 10;

/// Title of the desktop uninstall confirmation.
pub const CONFIRM_TITLE: &str = "Uninstall application";
/// Title of the Store package confirmation.
pub const STORE_CONFIRM_TITLE: &str = "Uninstall Store app";
/// Refusal when a Store package is protected.
pub const STORE_PROTECTED: &str =
    "That package is protected or is not removable by this app. Use Windows Settings.";
/// Refusal when the package cannot be removed.
pub const PACKAGE_CANNOT_REMOVE: &str =
    "That package cannot be removed by this app. Use Windows Settings.";
/// Refusal when the package is stale after a fresh query.
pub const PACKAGE_STALE: &str =
    "The package is no longer installed, is protected, or the list changed. Refresh the list.";
/// Status when the install folder is missing.
pub const INSTALL_FOLDER_UNAVAILABLE: &str = "The install folder is unavailable for this app.";
/// Startup match line when nothing matches.
pub const NO_STARTUP_MATCHES: &str = "No matching startup entries.";

/// Body of the desktop uninstall confirmation.
#[must_use]
pub fn confirm_body(name: &str) -> String {
    format!(
        "Start the uninstaller for {name}?\n\nThe installer controls the rest of the process. \
         The app waits for it, then scans for leftovers without deleting them automatically."
    )
}

/// Status while the uninstaller runs.
#[must_use]
pub fn starting_status(name: &str) -> String {
    format!("The uninstaller for {name} is starting. Waiting for it to finish…")
}

/// Body of the Store package confirmation.
#[must_use]
pub fn store_confirm_body(name: &str, full_name: &str) -> String {
    format!(
        "Remove {name} for your current Windows account?\n\n{full_name}\n\nThe package must be \
         reinstalled from the Store or its installer."
    )
}

/// Result when Windows removed the package.
#[must_use]
pub fn store_removed(name: &str) -> String {
    format!("Removed {name} for the current user.")
}

/// Result when the removal command failed.
#[must_use]
pub fn store_remove_failed(message: &str) -> String {
    format!("Windows did not remove the package: {message}")
}

/// Result when the package is still listed after a reported success.
#[must_use]
pub fn store_still_listed(name: &str) -> String {
    format!(
        "Windows reported success, but {name} is still listed. Refresh and check Windows Settings."
    )
}

/// Result when the app has no uninstaller (Store app or blank command).
#[must_use]
pub fn open_settings_to_remove(name: &str) -> String {
    format!("Open Settings to remove {name}.")
}

/// Result when the uninstaller could not start.
#[must_use]
pub fn start_failed(name: &str, message: &str) -> String {
    format!("Could not start the uninstaller for {name}: {message}")
}

/// Result when Windows did not start the uninstaller at all.
#[must_use]
pub fn not_started(name: &str) -> String {
    format!("Windows did not start the uninstaller for {name}. Use Settings > Apps.")
}

/// Result when the uninstaller runs past the ten-minute limit.
#[must_use]
pub fn still_running(name: &str) -> String {
    format!(
        "The uninstaller for {name} is still running after {UNINSTALLER_TIMEOUT_MINUTES} minutes. \
         Refresh the list when it finishes."
    )
}

/// Result when the registry entry remains after the uninstaller closed.
#[must_use]
pub fn still_listed_after_close(name: &str) -> String {
    format!(
        "{name} is still listed after its uninstaller closed. It may have been cancelled; \
         refresh to re-check."
    )
}

/// Result when the registry entry remains until the timeout.
#[must_use]
pub fn still_listed_after_timeout(name: &str) -> String {
    format!(
        "{name} is still listed after {UNINSTALLER_TIMEOUT_MINUTES} minutes. It may still be \
         uninstalling; refresh later."
    )
}

/// Result text when the app left the installed list.
#[must_use]
pub fn removed(name: &str) -> String {
    format!("{name} was removed. It is no longer in the installed apps list.")
}

/// Reports a remaining install folder without touching it.
#[must_use]
pub fn removed_with_folder(name: &str, location: &str, bytes: i64, files: usize) -> String {
    let base = removed(name);
    if files == 0 {
        format!("{base} The folder {location} still exists and was left untouched.")
    } else {
        format!(
            "{base} {} in {files} file(s) remain in {location} and were left untouched.",
            fpm_core::format_bytes(bytes)
        )
    }
}

/// Splits a registry command line into executable and arguments, honouring quotes.
#[must_use]
pub fn split_command(command: &str) -> (String, String) {
    let trimmed = command.trim();
    if let Some(rest) = trimmed.strip_prefix('"')
        && let Some(closing) = rest.find('"')
    {
        return (
            rest[..closing].to_owned(),
            rest[closing + 1..].trim().to_owned(),
        );
    }
    match trimmed.find(' ') {
        Some(space) => (
            trimmed[..space].to_owned(),
            trimmed[space + 1..].trim().to_owned(),
        ),
        None => (trimmed.to_owned(), String::new()),
    }
}

/// MSI installers register `MsiExec.exe /I{GUID}`; the remove verb is `/X`.
#[must_use]
pub fn rewrite_uninstall_command(command: &str) -> (String, String) {
    let (file, arguments) = split_command(command);
    let lower_file = file.to_lowercase();
    let lower_args = arguments.to_lowercase();
    if lower_file.contains("msiexec") && lower_args.starts_with("/i") {
        let rest = &arguments[2..];
        return (file, format!("/X{rest}"));
    }
    (file, arguments)
}

/// Signature texts from `AppSignatureService`.
pub const SIGNATURE_NO_PATH: &str = "Signature unavailable — no executable path was reported.";
/// Signature text when the file is missing.
pub const SIGNATURE_NOT_FOUND: &str = "Signature unavailable — the executable was not found.";
/// Signature text when no certificate is present.
pub const SIGNATURE_UNSIGNED: &str = "Unsigned";
/// Signature text when the publisher name is empty.
pub const SIGNATURE_NO_PUBLISHER: &str = "Signed (publisher name unavailable)";
/// Signature text when the certificate cannot be read.
pub const SIGNATURE_UNREADABLE: &str = "Signature unavailable — the certificate could not be read.";

/// Signature line for a resolved publisher (or the honest fallback).
#[must_use]
pub fn signature_signed(publisher: Option<&str>) -> String {
    match publisher.map(str::trim) {
        Some(name) if !name.is_empty() => format!("Signed by {name}"),
        _ => SIGNATURE_NO_PUBLISHER.to_owned(),
    }
}

/// Strips a registry resource index such as `,0` and surrounding quotes from a `DisplayIcon` path.
#[must_use]
pub fn normalize_display_icon(display_icon: &str) -> String {
    let path = display_icon.trim().trim_matches('"');
    if let Some(comma) = path.rfind(',') {
        let tail = path[comma + 1..].trim();
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            return path[..comma].trim().trim_matches('"').to_owned();
        }
    }
    path.to_owned()
}

/// One startup entry match for the details sheet.
#[must_use]
pub fn format_startup_matches(matches: &[(String, bool)]) -> String {
    if matches.is_empty() {
        return NO_STARTUP_MATCHES.to_owned();
    }
    matches
        .iter()
        .map(|(name, enabled)| {
            format!("{name} ({})", if *enabled { "enabled" } else { "disabled" })
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// True when a startup entry command or name matches the app (C# `FormatStartupMatches`).
#[must_use]
pub fn startup_matches(
    command: &str,
    name: &str,
    app_name: &str,
    app_token: &str,
    install_path: &str,
) -> bool {
    let command_lower = command.to_lowercase();
    let app_name_lower = app_name.to_lowercase();
    (!app_token.is_empty() && command_lower.contains(&app_token.to_lowercase()))
        || (!install_path.is_empty() && command_lower.contains(&install_path.to_lowercase()))
        || (!app_name_lower.is_empty() && name.to_lowercase().contains(&app_name_lower))
}
