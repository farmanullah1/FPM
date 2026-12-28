// SPDX-License-Identifier: GPL-3.0-or-later
//! App leftover scan and clean logic, ported from C# `AppLeftoverModels` and
//! `AppLeftoverScanner` (card V10-R3-10).

use fpm_core::format_bytes;

/// Names that are never scanned or cleaned as leftovers.
pub const PROTECTED_NAMES: [&str; 14] = [
    "Windows",
    "Microsoft",
    "System32",
    "SysWOW64",
    "Common Files",
    "Internet Explorer",
    "Windows NT",
    "WindowsApps",
    "FPM",
    "FPM.Helper",
    "Microsoft.MicrosoftPCManager",
    "DotNet",
    "dotnet",
    "PowerShell",
];

/// A name that is never treated as an app folder or registry key.
#[must_use]
pub fn is_protected(name: &str) -> bool {
    PROTECTED_NAMES
        .iter()
        .any(|protected| protected.eq_ignore_ascii_case(name))
}

/// Type of leftover remnant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLeftoverKind {
    /// A leftover folder.
    Directory,
    /// A leftover registry key.
    RegistryKey,
    /// A leftover file.
    File,
}

impl AppLeftoverKind {
    /// Row kind text.
    #[must_use]
    pub fn kind_text(self) -> &'static str {
        match self {
            Self::Directory => "Folder",
            Self::RegistryKey => "Registry",
            Self::File => "File",
        }
    }
}

/// One leftover folder or registry key found for an app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppLeftoverItem {
    /// Display name.
    pub name: String,
    /// Folder path or registry path (`Hive\SubKey`).
    pub target_path: String,
    /// Remnant kind.
    pub kind: AppLeftoverKind,
    /// Folder size in bytes (0 for registry keys).
    pub size_bytes: i64,
    /// Formatted size or value/subkey count text.
    pub formatted_size: String,
    /// True when the safety guard allows removal.
    pub is_safe_to_remove: bool,
    /// Why the item is allowed or refused.
    pub safety_reason: String,
    /// True when the user has the item selected; starts as [`Self::is_safe_to_remove`].
    pub is_selected: bool,
}

impl AppLeftoverItem {
    /// Row kind text.
    #[must_use]
    pub fn kind_text(&self) -> &'static str {
        self.kind.kind_text()
    }

    /// Creates an item with selection defaulting to safe-to-remove, like the C# constructor.
    #[must_use]
    pub fn new(
        name: &str,
        target_path: &str,
        kind: AppLeftoverKind,
        size_bytes: i64,
        formatted_size: &str,
        is_safe_to_remove: bool,
        safety_reason: &str,
    ) -> Self {
        Self {
            name: name.to_owned(),
            target_path: target_path.to_owned(),
            kind,
            size_bytes,
            formatted_size: formatted_size.to_owned(),
            is_safe_to_remove,
            safety_reason: safety_reason.to_owned(),
            is_selected: is_safe_to_remove,
        }
    }
}

/// Result of scanning leftovers for one app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppLeftoverScanResult {
    /// Scanned app name.
    pub app_name: String,
    /// Items found.
    pub items: Vec<AppLeftoverItem>,
    /// Sum of folder sizes in bytes.
    pub total_bytes: i64,
    /// Number of registry keys found.
    pub reg_key_count: usize,
    /// True when any item was found.
    pub found_any: bool,
}

/// Candidate leftover folders, in insertion order without case-insensitive duplicates.
#[must_use]
pub fn candidate_dirs(
    local_app_data: &str,
    app_data: &str,
    common_app_data: &str,
    app_name: &str,
    publisher: Option<&str>,
) -> Vec<String> {
    let clean = app_name.trim();
    let mut dirs: Vec<String> = Vec::new();
    let mut push = |dir: String| {
        if !dirs
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&dir))
        {
            dirs.push(dir);
        }
    };
    push(format!("{local_app_data}\\{clean}"));
    push(format!("{app_data}\\{clean}"));
    push(format!("{common_app_data}\\{clean}"));
    push(format!("{local_app_data}\\Programs\\{clean}"));
    if let Some(publisher) = publisher
        .map(str::trim)
        .filter(|p| !p.is_empty() && !is_protected(p))
    {
        push(format!("{local_app_data}\\{publisher}\\{clean}"));
        push(format!("{app_data}\\{publisher}\\{clean}"));
    }
    dirs
}

/// Candidate leftover registry keys as `(hive, subkey)` pairs.
#[must_use]
pub fn candidate_reg_keys(app_name: &str, publisher: Option<&str>) -> Vec<(&'static str, String)> {
    let clean = app_name.trim();
    let mut keys = vec![
        ("CurrentUser", format!("Software\\{clean}")),
        ("LocalMachine", format!("SOFTWARE\\{clean}")),
    ];
    if let Some(publisher) = publisher
        .map(str::trim)
        .filter(|p| !p.is_empty() && !is_protected(p))
    {
        keys.push(("CurrentUser", format!("Software\\{publisher}\\{clean}")));
        keys.push(("LocalMachine", format!("SOFTWARE\\{publisher}\\{clean}")));
    }
    keys
}

/// Full registry key path text, for example `CurrentUser\Software\Foo`.
#[must_use]
pub fn registry_path(hive: &str, subkey: &str) -> String {
    format!("{hive}\\{subkey}")
}

/// Splits a leftover registry path into `(is_local_machine, subkey)`.
#[must_use]
pub fn split_registry_path(path: &str) -> Option<(bool, String)> {
    let (hive, subkey) = path.split_once('\\')?;
    let machine = hive.eq_ignore_ascii_case("HKEY_LOCAL_MACHINE")
        || hive.eq_ignore_ascii_case("LocalMachine");
    Some((machine, subkey.to_owned()))
}

/// Registry value summary text.
#[must_use]
pub fn registry_size_text(values: usize, subkeys: usize) -> String {
    format!("{values} value(s), {subkeys} subkey(s)")
}

/// Safe folder item.
#[must_use]
pub fn folder_item(name: &str, path: &str, size_bytes: i64) -> AppLeftoverItem {
    let formatted = if size_bytes > 0 {
        format_bytes(size_bytes)
    } else {
        "-".to_owned()
    };
    AppLeftoverItem::new(
        name,
        path,
        AppLeftoverKind::Directory,
        size_bytes,
        &formatted,
        true,
        "Non-system application data folder",
    )
}

/// Refused folder item (safety guard said no).
#[must_use]
pub fn refused_folder_item(name: &str, path: &str, reason: &str) -> AppLeftoverItem {
    AppLeftoverItem::new(
        name,
        path,
        AppLeftoverKind::Directory,
        0,
        "-",
        false,
        reason,
    )
}

/// Safe registry item.
#[must_use]
pub fn registry_item(name: &str, path: &str, values: usize, subkeys: usize) -> AppLeftoverItem {
    let text = registry_size_text(values, subkeys);
    AppLeftoverItem::new(
        name,
        path,
        AppLeftoverKind::RegistryKey,
        0,
        &text,
        true,
        "Isolated application software key",
    )
}

/// Summary before the first scan.
pub const INITIAL_SUMMARY: &str =
    "Scan for orphaned folders and registry remnants of uninstalled applications.";
/// Scanner unavailable text.
pub const SCANNER_UNAVAILABLE: &str = "Leftovers scanner is not available.";
/// Empty app name text.
pub const EMPTY_NAME: &str = "Enter an application name to scan for leftovers.";
/// Status while scanning.
#[must_use]
pub fn scanning_summary(app_name: &str) -> String {
    format!("Scanning for orphaned files, folders, and registry keys for '{app_name}'…")
}
/// Summary when items were found.
#[must_use]
pub fn found_summary(app_name: &str, count: usize, total_bytes: i64, reg_keys: usize) -> String {
    format!(
        "Found {count} leftover remnants for '{app_name}': {} in folders and {reg_keys} registry key(s).",
        format_bytes(total_bytes)
    )
}
/// Summary when nothing was found.
#[must_use]
pub fn none_summary(app_name: &str) -> String {
    format!("No orphaned remnants or leftovers detected for '{app_name}'.")
}
/// Failure text when the scan threw.
#[must_use]
pub fn scan_failed(message: &str) -> String {
    format!("Leftovers scan failed: {message}")
}

/// Status before cleaning leftovers.
pub const CLEANING_STATUS: &str = "Cleaning app leftovers (Recycle Bin & registry backup)…";
/// Text when no item is selected.
pub const NO_SELECTION: &str = "No leftover items are selected.";
/// Text when no registry remnants are listed.
pub const NO_REGISTRY_REMNANTS: &str = "No registry remnants are in the leftovers list.";
/// Title of the clean confirmation.
pub const CLEAN_CONFIRM_TITLE: &str = "Clean App Leftovers";

/// Body of the clean confirmation.
#[must_use]
pub fn clean_confirm_body(count: usize) -> String {
    format!(
        "Clean {count} selected leftover item(s)?\n\nFolders will be moved to the Windows \
         Recycle Bin, and any registry keys will be backed up to a .reg file first."
    )
}

/// Failure text when cleaning threw.
#[must_use]
pub fn clean_failed(message: &str) -> String {
    format!("Clean leftovers failed: {message}")
}

/// Count of selected safe items.
#[must_use]
pub fn selected_for_cleanup(items: &[AppLeftoverItem]) -> Vec<&AppLeftoverItem> {
    items
        .iter()
        .filter(|item| item.is_selected && item.is_safe_to_remove)
        .collect()
}

/// Result text after cleaning folders and registry keys.
#[must_use]
pub fn clean_summary(folders: usize, reg_keys: usize, errors: &[String]) -> String {
    let mut summary = format!(
        "Cleaned {folders} folder(s) to Recycle Bin and removed {reg_keys} registry key(s)."
    );
    if !errors.is_empty() {
        summary.push_str(" Errors encountered: ");
        summary.push_str(&errors.join("; "));
    }
    summary
}

/// Makes one registry key safe for a file name: `\` and invalid characters become `_`, outer
/// underscores are trimmed, and at most the last 60 characters are kept.
#[must_use]
pub fn sanitize_key_name(key: &str) -> String {
    let mut result: String = key
        .chars()
        .map(|c| {
            if c == '\\'
                || c == '/'
                || c == ':'
                || c == '*'
                || c == '?'
                || c == '"'
                || c == '<'
                || c == '>'
                || c == '|'
                || c.is_control()
            {
                '_'
            } else {
                c
            }
        })
        .collect();
    result = result.trim_matches('_').to_owned();
    let count = result.chars().count();
    if count > 60 {
        result = result.chars().skip(count - 60).collect();
    }
    result
}

/// One backup file name per key: `reg.exe export` overwrites, so keys never share a name.
#[must_use]
pub fn backup_file_name(base_name: &str, index: usize, total: usize, key: &str) -> String {
    let base = if base_name.trim().is_empty() {
        "reg_leftovers"
    } else {
        base_name
    };
    if total == 1 {
        format!("{base}.reg")
    } else {
        format!("{base}_{:02}_{}.reg", index + 1, sanitize_key_name(key))
    }
}

/// Failure text when no key was supplied for the backup.
pub const NO_KEYS_SUPPLIED: &str = "No registry keys were supplied for the backup.";
/// Failure text when the backup path has no folder.
pub const NO_BACKUP_FOLDER: &str = "The registry backup path has no folder.";

/// Backup success text for one or many keys.
#[must_use]
pub fn export_success(written: &[String], directory: &str) -> String {
    if written.len() == 1 {
        format!("Exported registry backup to: {}", written[0])
    } else {
        format!(
            "Exported {} registry backups to: {directory}",
            written.len()
        )
    }
}

/// Backup partial failure text.
#[must_use]
pub fn export_partial(written: usize, total: usize, failures: &[String]) -> String {
    format!(
        "Exported {written} of {total} registry key(s); failed: {}",
        failures.join("; ")
    )
}

/// Backup failure text when the export threw.
#[must_use]
pub fn export_failed(message: &str) -> String {
    format!("Registry export failed: {message}")
}

/// Failure text when the registry backup fails before cleanup.
#[must_use]
pub fn cleanup_backup_failed(message: &str) -> String {
    format!("Leftover cleanup stopped because the registry backup failed. {message}")
}

/// Result when nothing selected was safe to clean.
pub const NOTHING_SELECTED: &str = "No items were selected for leftover cleanup.";
