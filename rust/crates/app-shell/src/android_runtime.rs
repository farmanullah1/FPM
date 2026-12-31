// SPDX-License-Identifier: GPL-3.0-or-later
//! Production adapters for the Android tab (card V10-R4-08): fixed-argument `adb.exe` process
//! runner, Google Authenticode check and the no-download provisioner.
#![allow(clippy::assigning_clones)]

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fpm_adb::command::{AdbCommand, build};
use fpm_adb::engine::AdbCommandExecutor;
use fpm_adb::model::{AdbDevice, AdbProvisionResult, AdbStatusKind};
use fpm_adb::provisioner::AdbProvisioner;
use fpm_adb::service::{
    AdbProcessResult, AdbRunner, AdbSearchPaths, AdbService, AdbSignatureVerifier,
};
use fpm_settings::AppSettings;

use crate::shell::settings_store;

const COMMAND_TIMEOUT_SECS: u64 = 30;

/// Runs typed `adb.exe` argument lists with a timeout and no console window.
pub(crate) struct WindowsAdbRunner;

impl AdbRunner for WindowsAdbRunner {
    fn run(&mut self, executable: &str, command: &AdbCommand) -> AdbProcessResult {
        let args = match build(command) {
            Ok(args) => args,
            Err(error) => {
                return AdbProcessResult {
                    exit_code: -1,
                    standard_error: error.exception_message(),
                    ..AdbProcessResult::default()
                };
            }
        };
        let mut process = Command::new(executable);
        process
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            process.creation_flags(0x0800_0000);
        }
        let mut child = match process.spawn() {
            Ok(child) => child,
            Err(error) => {
                return AdbProcessResult {
                    exit_code: -1,
                    standard_error: error.to_string(),
                    ..AdbProcessResult::default()
                };
            }
        };
        let deadline = Instant::now() + Duration::from_secs(COMMAND_TIMEOUT_SECS);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) if Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(error) => {
                    let _ = child.kill();
                    return AdbProcessResult {
                        exit_code: -1,
                        standard_error: error.to_string(),
                        ..AdbProcessResult::default()
                    };
                }
            }
        };
        let mut stdout = String::new();
        let mut stderr = String::new();
        if let Some(mut out) = child.stdout.take() {
            let _ = out.read_to_string(&mut stdout);
        }
        if let Some(mut err) = child.stderr.take() {
            let _ = err.read_to_string(&mut stderr);
        }
        match status {
            Some(status) => AdbProcessResult {
                exit_code: status.code().unwrap_or(-1),
                standard_output: stdout,
                standard_error: stderr,
                timed_out: false,
                cancelled: false,
            },
            None => AdbProcessResult {
                exit_code: -1,
                standard_output: stdout,
                standard_error: stderr,
                timed_out: true,
                cancelled: false,
            },
        }
    }
}

/// Checks the Authenticode signature through a fixed PowerShell script; the path is an argument.
pub(crate) struct PowerShellSignatureVerifier;

const SIGNATURE_SCRIPT: &str = "$sig = Get-AuthenticodeSignature -LiteralPath $args[0]\n\
if ($sig.Status -eq 'Valid' -and $sig.SignerCertificate -and $sig.SignerCertificate.Subject -match 'Google LLC') { 'GOOGLE_VALID' } else { 'GOOGLE_INVALID' }";

impl AdbSignatureVerifier for PowerShellSignatureVerifier {
    fn is_google_signed(&self, path: &str) -> bool {
        crate::ps_run::run_powershell(SIGNATURE_SCRIPT, &[path], 20)
            .is_ok_and(|output| output.trim() == "GOOGLE_VALID")
    }
}

/// Honest provisioner: platform-tools are installed by the user (L26 network allow-list).
pub(crate) struct NoDownloadProvisioner;

impl AdbProvisioner for NoDownloadProvisioner {
    fn install(&mut self, _consented: bool) -> AdbProvisionResult {
        AdbProvisionResult {
            kind: AdbStatusKind::Missing,
            executable_path: None,
            message: "FPM does not download platform-tools in this build. Install Google's platform-tools yourself and set the adb.exe path.".to_owned(),
        }
    }
}

/// Builds the production service with an optional configured path.
pub(crate) fn new_service(configured_path: Option<String>) -> AdbService {
    AdbService::new(
        AdbSearchPaths::from_environment(),
        configured_path,
        Box::new(WindowsAdbRunner),
        Box::new(PowerShellSignatureVerifier),
        Box::new(NoDownloadProvisioner),
    )
}

/// Borrows the service as the package engine command executor.
pub(crate) struct ServiceExecutor<'a> {
    pub(crate) service: &'a mut AdbService,
}

impl AdbCommandExecutor for ServiceExecutor<'_> {
    fn execute(&mut self, device: &AdbDevice, command: &AdbCommand) -> AdbProcessResult {
        self.service.execute(device, command)
    }
}

/// Current configured `adb.exe` path from settings.
pub(crate) fn configured_path() -> String {
    settings_store().load().settings.adb_path
}

/// Persists the configured `adb.exe` path.
///
/// # Errors
/// Returns an error when the settings file cannot be saved.
pub(crate) fn save_adb_path(path: &str) -> Result<(), String> {
    update_settings(|settings| settings.adb_path = path.to_owned())
}

/// Persists the Android safety acknowledgement.
///
/// # Errors
/// Returns an error when the settings file cannot be saved.
pub(crate) fn save_safety_acknowledged(value: bool) -> Result<(), String> {
    update_settings(|settings| settings.android_safety_acknowledged = value)
}

fn update_settings(change: impl FnOnce(&mut AppSettings)) -> Result<(), String> {
    let store = settings_store();
    let mut loaded = store.load();
    change(&mut loaded.settings);
    store
        .save(&loaded.settings)
        .map_err(|error| error.to_string())
}
