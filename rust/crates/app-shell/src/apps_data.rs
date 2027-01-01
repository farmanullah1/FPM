// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::assigning_clones)]
//! Windows data readers and typed commands for the Apps pages (card V10-R3-10).
//! All destructive actions are typed argument lists; nothing builds a shell command string.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fpm_system::{
    AppUpdateInfo, AppUpdateScanResult, InstalledApp, LIST_UPGRADES, WINGET_NOT_FOUND,
    list_failed_reason, parse_appx_packages, parse_install_date, parse_upgrade_output,
    upgrade_args,
};

use fpm_win::{RegHive, RegView, registry_dword_in, registry_string_in, registry_subkeys_in};

const UNINSTALL_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall";

const APPX_SCRIPT: &str = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
Get-AppxPackage | Where-Object { -not $_.IsFramework -and -not $_.IsResourcePackage -and $_.SignatureKind -ne 'System' } | \
ForEach-Object { [pscustomobject]@{ Name = $_.Name; PackageFullName = $_.PackageFullName; Version = $_.Version.ToString(); \
Publisher = ($_.Publisher -replace '^CN=([^,]+).*$', '$1'); InstallLocation = $_.InstallLocation; \
SignatureKind = $_.SignatureKind.ToString(); IsFramework = [bool]$_.IsFramework; IsResourcePackage = [bool]$_.IsResourcePackage } } | \
ConvertTo-Json -Compress -Depth 3";

fn run_capture(mut command: Command, timeout: Duration) -> Result<(bool, String, String), String> {
    command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut stdout = String::new();
                let mut stderr = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = out.read_to_string(&mut stdout);
                }
                if let Some(mut err) = child.stderr.take() {
                    let _ = err.read_to_string(&mut stderr);
                }
                return Ok((status.success(), stdout, stderr));
            }
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("timed out".to_owned());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(error.to_string()),
        }
    }
}

fn registry_text(hive: RegHive, view: RegView, subkey: &str, name: &str) -> Option<String> {
    registry_string_in(hive, view, subkey, name)
        .ok()
        .flatten()
        .filter(|text| !text.trim().is_empty())
}

fn registry_number(hive: RegHive, view: RegView, subkey: &str, name: &str) -> Option<u32> {
    registry_dword_in(hive, view, subkey, name).ok().flatten()
}

/// Reads installed desktop apps from the three Uninstall registry locations.
#[must_use]
pub fn read_installed_apps() -> Vec<InstalledApp> {
    let views = [
        (RegHive::LocalMachine, RegView::Default),
        (RegHive::LocalMachine, RegView::Wow6432),
        (RegHive::CurrentUser, RegView::Default),
    ];
    let mut apps: Vec<InstalledApp> = Vec::new();
    for (hive, view) in views {
        let Ok(keys) = registry_subkeys_in(hive, view, UNINSTALL_KEY) else {
            continue;
        };
        for sub in keys {
            let path = format!("{UNINSTALL_KEY}\\{sub}");
            let Some(name) = registry_text(hive, view, &path, "DisplayName") else {
                continue;
            };
            if registry_number(hive, view, &path, "SystemComponent") == Some(1) {
                continue;
            }
            if registry_text(hive, view, &path, "ParentKeyName").is_some() {
                continue;
            }
            if let Some(release) = registry_text(hive, view, &path, "ReleaseType") {
                let lower = release.to_lowercase();
                if lower.contains("update") || lower.contains("hotfix") {
                    continue;
                }
            }
            let version = registry_text(hive, view, &path, "DisplayVersion").unwrap_or_default();
            let dedupe = format!("{name}|{version}").to_lowercase();
            if apps
                .iter()
                .any(|app| format!("{}|{}", app.name, app.version).to_lowercase() == dedupe)
            {
                continue;
            }
            let uninstall = registry_text(hive, view, &path, "UninstallString")
                .or_else(|| registry_text(hive, view, &path, "QuietUninstallString"))
                .unwrap_or_default();
            let size_bytes = registry_number(hive, view, &path, "EstimatedSize")
                .map_or(0, |kb| i64::from(kb) * 1024);
            apps.push(InstalledApp {
                name,
                version,
                publisher: registry_text(hive, view, &path, "Publisher").unwrap_or_default(),
                install_location: registry_text(hive, view, &path, "InstallLocation")
                    .unwrap_or_default(),
                uninstall_command: uninstall,
                is_store_app: false,
                size_bytes,
                install_date: parse_install_date(
                    registry_text(hive, view, &path, "InstallDate").as_deref(),
                ),
                display_icon: registry_text(hive, view, &path, "DisplayIcon").unwrap_or_default(),
            });
        }
    }
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps
}

/// Reads Store/MSIX packages through the fixed `Get-AppxPackage` script.
///
/// # Errors
///
/// Returns a message when PowerShell fails or times out.
pub fn read_appx_packages() -> Result<Vec<fpm_system::AppxPackage>, String> {
    let mut command = Command::new("powershell.exe");
    command.args(["-NoProfile", "-NonInteractive", "-Command", APPX_SCRIPT]);
    let (success, stdout, stderr) = run_capture(command, Duration::from_secs(90))?;
    if !success {
        return Err(stderr.trim().to_owned());
    }
    Ok(parse_appx_packages(Some(&stdout)))
}

/// Asks winget for upgradable packages (read-only).
#[must_use]
pub fn read_winget_updates() -> AppUpdateScanResult {
    let mut command = Command::new("winget");
    command.args(LIST_UPGRADES);
    match run_capture(command, Duration::from_secs(90)) {
        Ok((true, stdout, _)) => match parse_upgrade_output(Some(&stdout)) {
            Some(updates) => AppUpdateScanResult::available(updates),
            None => AppUpdateScanResult::unavailable(fpm_system::UNPARSED_REASON),
        },
        Ok((false, stdout, stderr)) => {
            let combined = format!("{stdout}\n{stderr}").to_lowercase();
            if combined.contains("no installed package found matching input criteria")
                || combined.contains("no applicable upgrade found")
            {
                return AppUpdateScanResult::available(Vec::new());
            }
            AppUpdateScanResult::unavailable(&list_failed_reason(
                stderr.trim().lines().next().unwrap_or("winget failed"),
            ))
        }
        Err(message) if message.contains("not found") || message.contains("program") => {
            AppUpdateScanResult::unavailable(WINGET_NOT_FOUND)
        }
        Err(message) => AppUpdateScanResult::unavailable(&list_failed_reason(&message)),
    }
}

/// Updates exactly one package id with typed winget arguments.
///
/// # Errors
///
/// Returns `(message)` on failure; the caller prefixes the package name.
pub fn upgrade_package(info: &AppUpdateInfo) -> Result<String, String> {
    if info.id.trim().is_empty() {
        return Err(fpm_system::NO_PACKAGE_ID.to_owned());
    }
    let mut command = Command::new("winget");
    command.args(upgrade_args(&info.id));
    match run_capture(command, Duration::from_secs(600)) {
        Ok((true, _, _)) => Ok(fpm_system::updated_message(&info.name)),
        Ok((false, _, stderr)) => Err(stderr
            .trim()
            .lines()
            .next()
            .unwrap_or("winget failed")
            .to_owned()),
        Err(message) => Err(message),
    }
}

/// Runs `reg.exe export` for one registry key into one file.
fn export_one_key(key: &str, target: &Path) -> Result<(), String> {
    let mut command = Command::new("reg.exe");
    command.arg("export").arg(key).arg(target).arg("/y");
    match run_capture(command, Duration::from_secs(10)) {
        Ok((true, _, _)) if target.exists() => Ok(()),
        Ok((_, _, stderr)) => Err(if stderr.trim().is_empty() {
            key.to_owned()
        } else {
            format!("{key} ({})", stderr.trim())
        }),
        Err(message) => Err(format!("{key} ({message})")),
    }
}

/// Exports registry keys into one file per key inside `directory`; returns written files or fail.
///
/// # Errors
///
/// Returns the oracle failure text when no key was given, the folder is missing, or an export fails.
pub fn export_reg_backup(
    keys: &[String],
    base_name: &str,
    directory: &Path,
) -> Result<String, String> {
    let mut unique: Vec<String> = Vec::new();
    for key in keys {
        if !key.trim().is_empty() && !unique.iter().any(|known| known.eq_ignore_ascii_case(key)) {
            unique.push(key.clone());
        }
    }
    if unique.is_empty() {
        return Err(fpm_system::NO_KEYS_SUPPLIED.to_owned());
    }
    std::fs::create_dir_all(directory)
        .map_err(|error| fpm_system::export_failed(&error.to_string()))?;
    let mut written = Vec::new();
    let mut failures = Vec::new();
    for (index, key) in unique.iter().enumerate() {
        let name = fpm_system::backup_file_name(base_name, index, unique.len(), key);
        let target = directory.join(name);
        match export_one_key(key, &target) {
            Ok(()) => written.push(target.to_string_lossy().into_owned()),
            Err(reason) => failures.push(reason),
        }
    }
    if !failures.is_empty() {
        return Err(fpm_system::export_partial(
            written.len(),
            unique.len(),
            &failures,
        ));
    }
    Ok(fpm_system::export_success(
        &written,
        &directory.to_string_lossy(),
    ))
}

/// Deletes one leftover registry key tree with typed `reg.exe` arguments.
///
/// # Errors
///
/// Returns a message when Windows refuses the delete or `reg.exe` cannot start.
pub fn delete_reg_key(key: &str) -> Result<(), String> {
    if key.trim().is_empty() {
        return Err("No registry key was given.".to_owned());
    }
    let mut command = Command::new("reg.exe");
    command.arg("delete").arg(key).arg("/f");
    match run_capture(command, Duration::from_secs(30)) {
        Ok((true, _, _)) => Ok(()),
        Ok((_, _, stderr)) if stderr.trim().is_empty() => {
            Err(format!("{key} could not be removed."))
        }
        Ok((_, _, stderr)) => Err(format!("{key}: {}", stderr.trim())),
        Err(message) => Err(format!("{key} ({message})")),
    }
}

/// Starts an app uninstaller without waiting (the user controls the wizard).
///
/// # Errors
///
/// Returns the failure text when the process cannot start.
pub fn launch_uninstaller(file: &str, arguments: &str) -> Result<(), String> {
    let mut command = Command::new(file);
    if !arguments.trim().is_empty() {
        command.arg(arguments);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Removes one Store package for the current user through a fixed script and re-checks the list.
///
/// # Errors
///
/// Returns the oracle failure text when the removal fails or the package is still listed.
pub fn remove_appx_package(full_name: &str) -> Result<String, String> {
    let current = read_appx_packages()?;
    let Some(target) = current
        .iter()
        .find(|package| package.package_full_name.eq_ignore_ascii_case(full_name))
    else {
        return Err(fpm_system::PACKAGE_STALE.to_owned());
    };
    if !target.can_uninstall() {
        return Err(fpm_system::PACKAGE_STALE.to_owned());
    }
    let script =
        "$ErrorActionPreference = 'Stop'; Remove-AppxPackage -Package $args[0]; Write-Output 'OK'";
    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        script,
        "-Args",
        &target.package_full_name,
    ]);
    let (success, _, stderr) = run_capture(command, Duration::from_secs(180))?;
    if !success {
        return Err(fpm_system::store_remove_failed(stderr.trim()));
    }
    let remaining = read_appx_packages()?;
    if remaining.iter().any(|package| {
        package
            .package_full_name
            .eq_ignore_ascii_case(&target.package_full_name)
    }) {
        return Err(fpm_system::store_still_listed(&target.name));
    }
    Ok(fpm_system::store_removed(&target.name))
}
