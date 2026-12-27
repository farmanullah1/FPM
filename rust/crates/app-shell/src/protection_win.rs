// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows data readers and fixed commands for the Protection page (card V10-R3-06).
//! Everything is read-only or a fixed user-triggered command: Defender state through a fixed
//! PowerShell query, Windows Update through `sc.exe` and registry keys, hosts file text, default
//! browser from the registry, popup windows from `fpm-win`, DNS flush, and Defenders scans.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fpm_system::{
    DefenderStatus, HostsFileState, UpdateStatus, extract_command_executable, friendly_browser_name,
};

struct CommandOutput {
    success: bool,
    stdout: String,
    message: String,
}

fn run_command(program: &str, args: &[&str], timeout_secs: u64) -> CommandOutput {
    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            return CommandOutput {
                success: false,
                stdout: String::new(),
                message: error.to_string(),
            };
        }
    };
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let name = std::path::Path::new(program)
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or(program);
                let message = format!("{name} timed out.");
                return CommandOutput {
                    success: false,
                    stdout: String::new(),
                    message,
                };
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(error) => {
                let message = error.to_string();
                return CommandOutput {
                    success: false,
                    stdout: String::new(),
                    message,
                };
            }
        }
    }
    let output = match child.wait_with_output() {
        Ok(output) => output,
        Err(error) => {
            let message = error.to_string();
            return CommandOutput {
                success: false,
                stdout: String::new(),
                message,
            };
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let message = if stderr.is_empty() {
        stdout.clone()
    } else {
        stderr.clone()
    };
    CommandOutput {
        success: output.status.success(),
        stdout,
        message,
    }
}

fn powershell(script: &str, timeout_secs: u64) -> CommandOutput {
    run_command(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
        timeout_secs,
    )
}

fn json_first(output: &CommandOutput) -> Option<serde_json::Value> {
    if !output.success || output.stdout.trim().is_empty() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(output.stdout.trim()).ok()?;
    match value {
        serde_json::Value::Array(mut items) => items.drain(..).next(),
        other => Some(other),
    }
}

fn bool_field(value: &serde_json::Value, name: &str) -> bool {
    value
        .get(name)
        .and_then(|field| match field {
            serde_json::Value::Bool(flag) => Some(*flag),
            serde_json::Value::Number(number) => number.as_i64().map(|n| n != 0),
            serde_json::Value::String(text) => Some(text.eq_ignore_ascii_case("true")),
            _ => None,
        })
        .unwrap_or(false)
}

/// Reads Defender state from `MSFT_MpComputerStatus`, falls back to `SecurityCenter2`.
pub fn read_defender() -> DefenderStatus {
    let script = "Get-CimInstance -Namespace root/Microsoft/Windows/Defender -ClassName MSFT_MpComputerStatus | Select-Object AntivirusEnabled,RealTimeProtectionEnabled,AntivirusSignatureVersion | ConvertTo-Json -Compress";
    if let Some(value) = json_first(&powershell(script, 15)) {
        let antivirus = bool_field(&value, "AntivirusEnabled");
        let realtime = bool_field(&value, "RealTimeProtectionEnabled");
        let signature = value
            .get("AntivirusSignatureVersion")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        return DefenderStatus::from_provider(antivirus, realtime, signature);
    }
    let fallback = "Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct | Select-Object displayName,productState | ConvertTo-Json -Compress";
    if let Some(value) = json_first(&powershell(fallback, 15)) {
        let name = value
            .get("displayName")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Antivirus");
        let state = value
            .get("productState")
            .and_then(|field| match field {
                serde_json::Value::Number(number) => number.as_i64(),
                serde_json::Value::String(text) => text.parse::<i64>().ok(),
                _ => None,
            })
            .and_then(|state| u32::try_from(state).ok())
            .unwrap_or(0);
        return DefenderStatus::from_security_center(name, state);
    }
    DefenderStatus::unavailable()
}

/// Reads `wuauserv` state and the three Windows pending-reboot locations.
pub fn read_update() -> UpdateStatus {
    let service = run_command("sc.exe", &["query", "wuauserv"], 5);
    let running = service.success && service.stdout.lines().any(|line| line.contains("RUNNING"));
    #[cfg(windows)]
    let pending = {
        use fpm_win::RegHive;
        let cbs = fpm_win::registry_key_exists(
            RegHive::LocalMachine,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Component Based Servicing\\RebootPending",
        )
        .unwrap_or(false);
        let wu = fpm_win::registry_key_exists(
            RegHive::LocalMachine,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WindowsUpdate\\Auto Update\\RebootRequired",
        )
        .unwrap_or(false);
        let rename = fpm_win::registry_multi_string_present(
            RegHive::LocalMachine,
            "SYSTEM\\CurrentControlSet\\Control\\Session Manager",
            "PendingFileRenameOperations",
        )
        .unwrap_or(false);
        cbs || wu || rename
    };
    #[cfg(not(windows))]
    let pending = false;
    UpdateStatus::new(running, pending)
}

/// Full path of the Windows hosts file.
#[must_use]
pub fn hosts_path() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_owned());
    format!("{root}\\System32\\drivers\\etc\\hosts")
}

/// Reads the hosts file and counts FPM-blocked domains.
pub fn read_hosts() -> HostsFileState {
    let path = hosts_path();
    if !std::path::Path::new(&path).exists() {
        return HostsFileState::Missing;
    }
    match std::fs::read_to_string(&path) {
        Ok(content) => {
            HostsFileState::Count(fpm_core::HostsFileContent::count_blocked_domains(&content))
        }
        Err(error) => HostsFileState::ReadError(error.to_string()),
    }
}

/// Default browser name from the `http` `UserChoice` `ProgId` and its open command.
pub fn read_browser_name() -> String {
    #[cfg(windows)]
    {
        use fpm_win::RegHive;
        let prog_id = match fpm_win::registry_string(
            RegHive::CurrentUser,
            "Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\http\\UserChoice",
            "ProgId",
        ) {
            Ok(Some(value)) if !value.trim().is_empty() => value,
            Ok(_) => return "Not configured".to_owned(),
            Err(_) => return "Not detected".to_owned(),
        };
        let command = fpm_win::registry_string(
            RegHive::ClassesRoot,
            &format!("{prog_id}\\shell\\open\\command"),
            "",
        )
        .ok()
        .flatten()
        .unwrap_or_default();
        let executable = extract_command_executable(&command);
        friendly_browser_name(&prog_id, &executable)
    }
    #[cfg(not(windows))]
    {
        "Not detected".to_owned()
    }
}

/// Opens a Windows Settings URI with Explorer.
pub fn open_uri(uri: &str) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(uri)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Starts a Defender quick scan with the fixed oracle script.
pub fn start_quick_scan() -> String {
    let output = powershell("Start-MpScan -ScanType QuickScan", 10);
    if output.success {
        fpm_system::QUICK_SCAN_STARTED.to_owned()
    } else {
        fpm_system::QUICK_SCAN_DISPATCHED.to_owned()
    }
}

/// Requests Defender scan cancellation with the fixed oracle script.
pub fn cancel_quick_scan() -> Result<String, String> {
    let output = powershell("Stop-MpScan", 30);
    if output.success {
        Ok(fpm_system::QUICK_SCAN_CANCELLED.to_owned())
    } else {
        Err(output.message)
    }
}

/// Flushes the DNS resolver cache with `ipconfig.exe`.
pub fn flush_dns() -> Result<String, String> {
    let output = run_command("ipconfig.exe", &["/flushdns"], 10);
    if output.success {
        Ok(fpm_system::DNS_FLUSH_OK.to_owned())
    } else {
        Err(fpm_system::dns_flush_failed(&output.message))
    }
}

/// Restarts Explorer with fixed `taskkill.exe` and `explorer.exe` commands (`RestartExplorer`).
pub fn restart_explorer() -> Result<String, String> {
    let kill = run_command("taskkill.exe", &["/f", "/im", "explorer.exe"], 10);
    if !kill.success && !kill.message.to_ascii_lowercase().contains("not found") {
        return Err(kill.message);
    }
    let _ = Command::new("explorer.exe")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    Ok("Explorer (taskbar and Start) restarted.".to_owned())
}

/// Reads visible popup windows from another process.
pub fn popup_windows() -> Result<Vec<fpm_system::PopupWindow>, String> {
    #[cfg(windows)]
    {
        let own_pid = std::process::id();
        let windows = fpm_win::popup_windows(own_pid).map_err(|error| error.to_string())?;
        Ok(windows
            .into_iter()
            .map(|window| fpm_system::PopupWindow {
                process_id: window.process_id,
                process_name: window.process_name,
                title: window.title,
            })
            .collect())
    }
    #[cfg(not(windows))]
    {
        Err("Popup window enumeration is only available on Windows.".to_owned())
    }
}
