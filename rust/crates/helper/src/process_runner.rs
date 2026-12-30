// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixed-process and service commands for the elevated helper.

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::clean::ServiceControl;
use crate::protocol::{HelperRequest, HelperResponse};

const OUTPUT_CAP_BYTES: u64 = 1_048_576;

/// Outcome of one fixed process run.
pub struct FixedOutcome {
    /// True when the exit code was accepted.
    pub success: bool,
    /// Combined failure/success output (stderr when present, else stdout).
    pub detail: String,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
    /// Process exit code when the process exited normally.
    pub exit_code: Option<i32>,
    /// True when the process had to be killed after the timeout.
    pub timed_out: bool,
    /// True when the process started at all.
    pub started: bool,
}

/// Production service control backed by the audited `fpm-win` wrappers.
#[derive(Debug, Default)]
pub struct WindowsServiceControl;

#[cfg(windows)]
impl ServiceControl for WindowsServiceControl {
    fn stop_if_running(&mut self, service_name: &str) -> Result<bool, String> {
        fpm_win::stop_service_if_running(service_name, 30_000).map_err(|error| error.to_string())
    }

    fn start(&mut self, service_name: &str) -> Result<(), String> {
        fpm_win::start_service(service_name, 30_000).map_err(|error| error.to_string())
    }
}

#[cfg(not(windows))]
impl ServiceControl for WindowsServiceControl {
    fn stop_if_running(&mut self, _service_name: &str) -> Result<bool, String> {
        Err("Windows services are unavailable on this platform.".to_owned())
    }

    fn start(&mut self, _service_name: &str) -> Result<(), String> {
        Err("Windows services are unavailable on this platform.".to_owned())
    }
}

/// Creates a restore point with the fixed PowerShell command (3 minute timeout).
#[must_use]
pub fn handle_restore_point(request: &HelperRequest) -> HelperResponse {
    let outcome = run_fixed(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            "Checkpoint-Computer -RestorePointType 'MODIFY_SETTINGS' -Description 'Farmanullah PC Manager cleanup'",
        ],
        Duration::from_secs(180),
        false,
    );
    if outcome.timed_out {
        return HelperResponse::failure(request, "System Restore did not finish within 3 minutes.");
    }
    if !outcome.started {
        return HelperResponse::failure(
            request,
            "Windows did not start the restore-point command.",
        );
    }
    if outcome.success {
        return HelperResponse::success(request, "A System Restore point was created.");
    }
    let detail = first_line(&outcome.detail)
        .or_else(|| outcome.exit_code.map(|code| format!("exit code {code}")))
        .unwrap_or_else(|| "exit code unknown".to_owned());
    HelperResponse::failure(
        request,
        format!("System Restore did not create a point: {detail}"),
    )
}

/// Runs SFC verify-only or scan-now after validating the typed action.
#[must_use]
pub fn handle_run_sfc(request: &HelperRequest) -> HelperResponse {
    let validated = fpm_system::validate_command("RunSfc", &request.troubleshoot.action, "", "");
    if !validated.ok {
        return HelperResponse::failure(request, "Unsupported SFC mode.");
    }
    let argument = if validated.action == "ScanNow" {
        "/scannow"
    } else {
        "/verifyonly"
    };
    let outcome = run_fixed("sfc.exe", &[argument], Duration::from_mins(20), false);
    if outcome.success {
        HelperResponse::success(request, format!("SFC {} completed.", validated.action))
    } else {
        HelperResponse::failure(
            request,
            format!("SFC {} failed: {}", validated.action, outcome.detail),
        )
    }
}

/// Runs DISM scan-health or restore-health after validating the typed action.
#[must_use]
pub fn handle_run_dism(request: &HelperRequest) -> HelperResponse {
    let validated = fpm_system::validate_command("RunDism", &request.troubleshoot.action, "", "");
    if !validated.ok {
        return HelperResponse::failure(request, "Unsupported DISM mode.");
    }
    let arguments: &[&str] = if validated.action == "RestoreHealth" {
        &["/Online", "/Cleanup-Image", "/RestoreHealth"]
    } else {
        &["/Online", "/Cleanup-Image", "/ScanHealth"]
    };
    let outcome = run_fixed("dism.exe", arguments, Duration::from_mins(30), false);
    if outcome.success {
        HelperResponse::success(request, format!("DISM {} completed.", validated.action))
    } else {
        HelperResponse::failure(
            request,
            format!("DISM {} failed: {}", validated.action, outcome.detail),
        )
    }
}

/// Restarts one allow-listed service.
#[must_use]
pub fn handle_restart_service(request: &HelperRequest) -> HelperResponse {
    let validated =
        fpm_system::validate_command("RestartService", "", &request.troubleshoot.service_name, "");
    if !validated.ok {
        return HelperResponse::failure(request, "Unsupported service name.");
    }
    let service = validated.service;
    match restart_service(&service) {
        Ok(()) => HelperResponse::success(request, format!("Service {service} restarted.")),
        Err(error) => {
            HelperResponse::failure(request, format!("Could not restart {service}: {error}"))
        }
    }
}

#[cfg(windows)]
fn restart_service(service: &str) -> Result<(), String> {
    fpm_win::stop_service_if_running(service, 30_000).map_err(|error| error.to_string())?;
    fpm_win::start_service(service, 30_000).map_err(|error| error.to_string())
}

#[cfg(not(windows))]
fn restart_service(_service: &str) -> Result<(), String> {
    Err("Windows services are unavailable on this platform.".to_owned())
}

/// Runs the online read-only CHKDSK scan for the validated volume.
#[must_use]
pub fn handle_chkdsk_scan(request: &HelperRequest) -> HelperResponse {
    let validated =
        fpm_system::validate_command("ChkdskScan", "", "", &request.troubleshoot.volume);
    if !validated.ok {
        return HelperResponse::failure(request, "Unsupported volume.");
    }
    let drive = validated.volume.trim_end_matches('\\');
    let outcome = run_fixed(
        "chkdsk.exe",
        &[drive, "/scan"],
        Duration::from_mins(30),
        false,
    );
    if outcome.success {
        HelperResponse::success(request, format!("CHKDSK scan requested for {drive}."))
    } else {
        HelperResponse::failure(request, format!("CHKDSK scan failed: {}", outcome.detail))
    }
}

/// Enables Windows Sandbox with fixed DISM arguments; exit code 3010 counts as success.
#[must_use]
pub fn handle_enable_sandbox(request: &HelperRequest) -> HelperResponse {
    let outcome = run_fixed(
        "dism.exe",
        &[
            "/Online",
            "/Enable-Feature",
            "/FeatureName:Containers-DisposableClientVM",
            "/All",
            "/NoRestart",
        ],
        Duration::from_mins(15),
        true,
    );
    if outcome.success {
        HelperResponse::success(
            request,
            "Windows Sandbox was enabled. Restart Windows before using it.",
        )
    } else {
        HelperResponse::failure(
            request,
            format!("Windows Sandbox could not be enabled: {}", outcome.detail),
        )
    }
}

pub(crate) fn run_fixed(
    program: &str,
    arguments: &[&str],
    timeout: Duration,
    allow_reboot_exit: bool,
) -> FixedOutcome {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let Ok(mut child) = command.spawn() else {
        return FixedOutcome {
            success: false,
            detail: format!("Could not start {program}."),
            stdout: String::new(),
            stderr: String::new(),
            exit_code: None,
            timed_out: false,
            started: false,
        };
    };
    let stdout_reader = child
        .stdout
        .take()
        .map(|stdout| thread::spawn(move || read_capped(stdout)));
    let stderr_reader = child
        .stderr
        .take()
        .map(|stderr| thread::spawn(move || read_capped(stderr)));

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let stdout = stdout_reader
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();
    let stderr = stderr_reader
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();

    let Some(status) = status else {
        return FixedOutcome {
            success: false,
            detail: format!("{program} timed out."),
            stdout: String::new(),
            stderr: String::new(),
            exit_code: None,
            timed_out: true,
            started: true,
        };
    };
    let detail = if stderr.trim().is_empty() {
        stdout.clone()
    } else {
        stderr.clone()
    };
    let success = status.success() || (allow_reboot_exit && status.code() == Some(3010));
    FixedOutcome {
        success,
        detail,
        stdout,
        stderr,
        exit_code: status.code(),
        timed_out: false,
        started: true,
    }
}

fn read_capped<R: Read>(reader: R) -> String {
    let mut bytes = Vec::new();
    let _ = reader.take(OUTPUT_CAP_BYTES).read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

fn first_line(text: &str) -> Option<String> {
    const MAX_LINE: usize = 300;
    let line = text
        .split('\n')
        .map(str::trim)
        .find(|candidate| !candidate.is_empty())?;
    Some(line.chars().take(MAX_LINE).collect())
}
