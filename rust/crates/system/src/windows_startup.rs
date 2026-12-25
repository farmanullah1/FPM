// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only Windows startup reader (card V10-R3-02): `Run` / `RunOnce` keys (HKCU and HKLM,
//! including `WOW6432Node`) with their `StartupApproved` state, plus the per-user and all-users
//! `Startup` folders. Scheduled tasks are not read in this card (listed in
//! `PORT_DIFFERENCES`). No function
//! here writes registry values, renames shortcuts or changes task state.

use std::env;
use std::fs;
use std::path::PathBuf;

use fpm_win::RegHive;

use crate::startup::{StartupApp, StartupSource, approved_enabled, folder_entry_name};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_ONCE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
const RUN_WOW_KEY: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_RUN_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const APPROVED_RUN32_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";

/// Reads startup entries from the Run keys and Startup folders, sorted by name like the oracle.
/// Unreadable keys or folders are skipped silently, matching the C# per-source catch blocks.
#[must_use]
pub fn read_startup_apps() -> Vec<StartupApp> {
    let mut apps = Vec::new();
    add_registry(
        &mut apps,
        RegHive::CurrentUser,
        "HKCU",
        RUN_KEY,
        StartupSource::RegistryCurrentUser,
        APPROVED_RUN_KEY,
    );
    add_registry(
        &mut apps,
        RegHive::CurrentUser,
        "HKCU",
        RUN_ONCE_KEY,
        StartupSource::RegistryCurrentUser,
        APPROVED_RUN_KEY,
    );
    add_registry(
        &mut apps,
        RegHive::LocalMachine,
        "HKLM",
        RUN_KEY,
        StartupSource::RegistryLocalMachine,
        APPROVED_RUN_KEY,
    );
    add_registry(
        &mut apps,
        RegHive::LocalMachine,
        "HKLM",
        RUN_WOW_KEY,
        StartupSource::RegistryLocalMachine,
        APPROVED_RUN32_KEY,
    );
    add_folder(&mut apps, "APPDATA", "HKCU");
    add_folder(&mut apps, "PROGRAMDATA", "HKLM");
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps
}

fn add_registry(
    apps: &mut Vec<StartupApp>,
    hive: RegHive,
    scope: &str,
    key_path: &str,
    source: StartupSource,
    approved_path: &str,
) {
    let Ok(values) = fpm_win::registry_string_values(hive, key_path) else {
        return;
    };
    for (value_name, command) in values {
        if value_name.trim().is_empty() || command.trim().is_empty() {
            continue;
        }
        let first_byte = fpm_win::registry_binary_first_byte(hive, approved_path, &value_name)
            .ok()
            .flatten();
        apps.push(StartupApp::new(
            format!("run:{scope}:{key_path}:{value_name}"),
            value_name.clone(),
            command,
            approved_enabled(first_byte),
            source,
            scope.to_owned(),
            key_path.to_owned(),
            value_name,
        ));
    }
}

fn add_folder(apps: &mut Vec<StartupApp>, env_var: &str, scope: &str) {
    let Some(base) = env::var_os(env_var).filter(|value| !value.is_empty()) else {
        return;
    };
    let folder: PathBuf =
        PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
    let Ok(entries) = fs::read_dir(&folder) else {
        return;
    };
    let folder_text = folder.to_string_lossy().into_owned();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            continue;
        };
        let Some((name, is_enabled)) = folder_entry_name(&file_name) else {
            continue;
        };
        let file_text = path.to_string_lossy().into_owned();
        apps.push(StartupApp::new(
            format!("folder:{scope}:{file_text}"),
            name,
            file_text,
            is_enabled,
            StartupSource::StartupFolder,
            scope.to_owned(),
            folder_text.clone(),
            file_name,
        ));
    }
}
