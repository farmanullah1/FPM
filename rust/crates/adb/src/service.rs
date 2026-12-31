// SPDX-License-Identifier: GPL-3.0-or-later
//! ADB location, server lifecycle and typed command execution
//! (C# `Services/Android/AdbService.cs`).

use std::path::Path;

use crate::command::{self, AdbCommand};
use crate::model::{
    AdbDevice, AdbDeviceInfo, AdbDeviceState, AdbLocateResult, AdbSnapshot, AdbStatusKind, AdbUser,
};
use crate::parsers;
use crate::provisioner::AdbProvisioner;

pub use crate::path::{AdbPathCandidate, AdbSearchPaths, resolve_adb_paths};
pub use crate::process::{AdbProcessResult, AdbRunner, AdbSignatureVerifier, is_device_disconnect};

/// Locates, verifies, starts and runs typed ADB commands.
pub struct AdbService {
    paths: AdbSearchPaths,
    configured_path: Option<String>,
    runner: Box<dyn AdbRunner>,
    signature: Box<dyn AdbSignatureVerifier>,
    provisioner: Box<dyn AdbProvisioner>,
    adb_path: Option<String>,
    server_ready: bool,
    started_server: bool,
}

impl AdbService {
    /// Creates the service with injected platform adapters.
    #[must_use]
    pub fn new(
        paths: AdbSearchPaths,
        configured_path: Option<String>,
        runner: Box<dyn AdbRunner>,
        signature: Box<dyn AdbSignatureVerifier>,
        provisioner: Box<dyn AdbProvisioner>,
    ) -> Self {
        Self {
            paths,
            configured_path,
            runner,
            signature,
            provisioner,
            adb_path: None,
            server_ready: false,
            started_server: false,
        }
    }

    /// Located executable path.
    #[must_use]
    pub fn executable_path(&self) -> Option<&str> {
        self.adb_path.as_deref()
    }

    /// True when FPM started the ADB server.
    #[must_use]
    pub fn server_started_by_fpm(&self) -> bool {
        self.started_server
    }

    /// Locates `adb.exe` and verifies the Google signature.
    pub fn locate(&mut self) -> AdbLocateResult {
        let candidates = resolve_adb_paths(self.configured_path.as_deref(), &self.paths, &|path| {
            Path::new(path).is_file()
        });
        let mut unverified: Option<String> = None;
        for candidate in candidates {
            if self.signature.is_google_signed(&candidate.path) {
                self.adb_path = Some(candidate.path.clone());
                return AdbLocateResult {
                    kind: AdbStatusKind::Ready,
                    message: format!("ADB found via {}: {}", candidate.source, candidate.path),
                    executable_path: Some(candidate.path),
                };
            }
            if unverified.is_none() {
                unverified = Some(candidate.path);
            }
        }
        self.adb_path = None;
        if let Some(path) = unverified {
            return AdbLocateResult {
                kind: AdbStatusKind::Unverified,
                executable_path: Some(path),
                message: "The adb.exe found is not signed by Google. FPM will not run it."
                    .to_owned(),
            };
        }
        AdbLocateResult {
            kind: AdbStatusKind::Missing,
            executable_path: None,
            message:
                "adb.exe was not found in the configured path, FPM tools, an Android SDK, or PATH."
                    .to_owned(),
        }
    }

    fn snapshot(
        &self,
        kind: AdbStatusKind,
        message: String,
        path: Option<String>,
        devices: Vec<AdbDevice>,
    ) -> AdbSnapshot {
        AdbSnapshot {
            kind,
            message,
            executable_path: path,
            devices,
            server_started_by_fpm: self.started_server,
        }
    }

    /// Locates, ensures the server and lists devices.
    pub fn refresh(&mut self) -> AdbSnapshot {
        let locate = self.locate();
        if locate.kind != AdbStatusKind::Ready || locate.executable_path.is_none() {
            return self.snapshot(
                locate.kind,
                locate.message,
                locate.executable_path,
                Vec::new(),
            );
        }
        if !self.ensure_server() {
            return self.snapshot(
                AdbStatusKind::ProcessFailed,
                "adb start-server did not succeed.".to_owned(),
                self.adb_path.clone(),
                Vec::new(),
            );
        }
        let executable = locate.executable_path.unwrap_or_default();
        let result = self.runner.run(&executable, &AdbCommand::devices());
        if !result.success() {
            return self.snapshot(
                AdbStatusKind::ProcessFailed,
                format!(
                    "adb devices -l failed: {}",
                    crate::package::process_message(&result)
                ),
                self.adb_path.clone(),
                Vec::new(),
            );
        }
        let devices = parsers::parse_devices(&result.standard_output);
        let kind = if devices.is_empty() {
            AdbStatusKind::NoDevice
        } else if devices.iter().any(AdbDevice::is_usable) {
            AdbStatusKind::Ready
        } else if devices
            .iter()
            .any(|device| device.state == AdbDeviceState::Unauthorized)
        {
            AdbStatusKind::Unauthorized
        } else if devices
            .iter()
            .any(|device| device.state == AdbDeviceState::Offline)
        {
            AdbStatusKind::Offline
        } else if devices
            .iter()
            .any(|device| device.state == AdbDeviceState::NoPermissions)
        {
            AdbStatusKind::NoPermissions
        } else {
            AdbStatusKind::ProcessFailed
        };
        let usable = devices.iter().filter(|device| device.is_usable()).count();
        let message = match kind {
            AdbStatusKind::Ready => format!("{usable} authorized device(s)."),
            AdbStatusKind::NoDevice => "No Android device is connected.".to_owned(),
            AdbStatusKind::Unauthorized => {
                "A device is waiting for USB debugging authorization.".to_owned()
            }
            AdbStatusKind::Offline => "A device is offline.".to_owned(),
            AdbStatusKind::NoPermissions => "Windows denied USB access to a device.".to_owned(),
            _ => "ADB returned no recognized device state.".to_owned(),
        };
        self.snapshot(kind, message, self.adb_path.clone(), devices)
    }

    /// Installs platform-tools through the injected provisioner after consent.
    pub fn install_platform_tools(&mut self, consented: bool) -> AdbSnapshot {
        if !consented {
            return self.snapshot(
                AdbStatusKind::Declined,
                "No consent was given; no download was attempted.".to_owned(),
                None,
                Vec::new(),
            );
        }
        let install = self.provisioner.install(consented);
        if !install.success() {
            return self.snapshot(
                install.kind,
                install.message,
                install.executable_path,
                Vec::new(),
            );
        }
        self.adb_path = install.executable_path;
        self.server_ready = false;
        self.refresh()
    }

    /// Reads device identity when ready.
    pub fn get_device_info(&mut self, device: &AdbDevice) -> Option<AdbDeviceInfo> {
        if !device.is_usable() || self.adb_path.is_none() || !self.ensure_server() {
            return None;
        }
        let executable = self.adb_path.clone().unwrap_or_default();
        let result = self
            .runner
            .run(&executable, &AdbCommand::get_properties(&device.serial));
        if result.success() {
            let properties = parsers::parse_get_prop(&result.standard_output);
            Some(parsers::build_info(device, &properties))
        } else {
            None
        }
    }

    /// Reads Android users when ready.
    pub fn get_users(&mut self, device: &AdbDevice) -> Vec<AdbUser> {
        if !device.is_usable() || self.adb_path.is_none() || !self.ensure_server() {
            return Vec::new();
        }
        let executable = self.adb_path.clone().unwrap_or_default();
        let result = self
            .runner
            .run(&executable, &AdbCommand::list_users(&device.serial));
        if result.success() {
            parsers::parse_users(&result.standard_output)
        } else {
            Vec::new()
        }
    }

    fn ensure_located_and_server(&mut self) -> Result<String, String> {
        if self.adb_path.is_none() {
            let locate = self.locate();
            if locate.kind != AdbStatusKind::Ready {
                return Err(locate.message);
            }
        }
        if !self.ensure_server() {
            return Err("ADB server could not start.".to_owned());
        }
        Ok(self.adb_path.clone().unwrap_or_default())
    }

    /// Pairs a wireless device.
    pub fn pair_wireless(&mut self, host: &str, port: i32, code: &str) -> AdbProcessResult {
        let executable = match self.ensure_located_and_server() {
            Ok(path) => path,
            Err(message) => {
                return AdbProcessResult {
                    exit_code: -1,
                    standard_error: message,
                    ..AdbProcessResult::default()
                };
            }
        };
        let command = AdbCommand::pair_wireless(host, port, code);
        if let Err(error) = command::build(&command) {
            return AdbProcessResult {
                exit_code: -1,
                standard_error: error.exception_message(),
                ..AdbProcessResult::default()
            };
        }
        self.runner.run(&executable, &command)
    }

    /// Connects a wireless device.
    pub fn connect_wireless(&mut self, host: &str, port: i32) -> AdbProcessResult {
        let executable = match self.ensure_located_and_server() {
            Ok(path) => path,
            Err(message) => {
                return AdbProcessResult {
                    exit_code: -1,
                    standard_error: message,
                    ..AdbProcessResult::default()
                };
            }
        };
        let command = AdbCommand::connect_wireless(host, port);
        if let Err(error) = command::build(&command) {
            return AdbProcessResult {
                exit_code: -1,
                standard_error: error.exception_message(),
                ..AdbProcessResult::default()
            };
        }
        self.runner.run(&executable, &command)
    }

    /// Disconnects a wireless device.
    pub fn disconnect_wireless(&mut self, device: &AdbDevice) -> AdbProcessResult {
        let Some(executable) = self.adb_path.clone() else {
            return AdbProcessResult {
                exit_code: -1,
                standard_error: "ADB is not located.".to_owned(),
                ..AdbProcessResult::default()
            };
        };
        self.runner.run(
            &executable,
            &AdbCommand::disconnect_wireless(&device.serial),
        )
    }

    /// Reads battery dump output.
    pub fn get_battery(&mut self, device: &AdbDevice) -> AdbProcessResult {
        if !device.is_usable() || self.adb_path.is_none() || !self.ensure_server() {
            return AdbProcessResult {
                exit_code: -1,
                standard_error: "Device is not authorized.".to_owned(),
                ..AdbProcessResult::default()
            };
        }
        let executable = self.adb_path.clone().unwrap_or_default();
        self.runner
            .run(&executable, &AdbCommand::get_battery(&device.serial))
    }

    /// Runs one typed command on a usable device.
    pub fn execute(&mut self, device: &AdbDevice, command: &AdbCommand) -> AdbProcessResult {
        if !device.is_usable() {
            return AdbProcessResult {
                exit_code: -1,
                standard_error: "The Android device is not authorized.".to_owned(),
                ..AdbProcessResult::default()
            };
        }
        if self.adb_path.is_none() || !self.ensure_server() {
            return AdbProcessResult {
                exit_code: -1,
                standard_error: "ADB is not ready.".to_owned(),
                ..AdbProcessResult::default()
            };
        }
        let executable = self.adb_path.clone().unwrap_or_default();
        self.runner.run(&executable, command)
    }

    /// Stops the server only when FPM started it.
    pub fn shutdown(&mut self) {
        if !self.started_server || self.adb_path.is_none() {
            return;
        }
        let executable = self.adb_path.clone().unwrap_or_default();
        let _ = self.runner.run(&executable, &AdbCommand::kill_server());
        self.started_server = false;
        self.server_ready = false;
    }

    fn ensure_server(&mut self) -> bool {
        if self.server_ready {
            return true;
        }
        let Some(executable) = self.adb_path.clone() else {
            return false;
        };
        let result = self.runner.run(&executable, &AdbCommand::start_server());
        if !result.success() {
            return false;
        }
        let output = result.combined().to_ascii_lowercase();
        self.started_server =
            output.contains("daemon not running") || output.contains("daemon started successfully");
        self.server_ready = true;
        true
    }
}
