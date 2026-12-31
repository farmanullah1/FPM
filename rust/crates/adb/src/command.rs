// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed ADB command surface (C# `Core/Android/AdbCommandLine.cs`).
//!
//! Serials, package ids and users are data, never shell text. The builder emits an
//! argument list and rejects malformed values with the oracle's messages.

use serde::{Deserialize, Serialize};

use crate::command_validate::{
    CommandError, require_package_command, require_pairing_code, require_serial, require_user,
    require_wireless_target,
};

pub use crate::command_validate::{is_private_ip_address, is_valid_package_id, is_valid_serial};

/// The complete typed ADB command surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdbCommandKind {
    /// `start-server`
    StartServer,
    /// `kill-server`
    KillServer,
    /// `devices -l`
    Devices,
    /// `shell getprop`
    GetProperties,
    /// `shell pm list users`
    ListUsers,
    /// `shell pm list packages`
    ListPackages,
    /// `shell pm uninstall -k --user N pkg`
    UninstallPackage,
    /// `shell pm disable-user --user N pkg`
    DisablePackage,
    /// `shell pm enable --user N pkg`
    EnablePackage,
    /// `shell cmd package install-existing --user N pkg`
    RestorePackage,
    /// `pair host:port code`
    PairWireless,
    /// `connect host:port`
    ConnectWireless,
    /// `disconnect serial`
    DisconnectWireless,
    /// `shell dumpsys battery`
    GetBattery,
}

/// Filter for `pm list packages`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PackageListFilter {
    /// `-u`
    All,
    /// `-s -u`
    System,
    /// `-e`
    Enabled,
    /// `-d`
    Disabled,
}

/// One typed ADB command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbCommand {
    /// Command kind.
    pub kind: AdbCommandKind,
    /// Device serial.
    pub serial: String,
    /// Package id.
    pub package_id: String,
    /// User id, `-1` when unused.
    pub user_id: i32,
    /// Package list filter.
    pub list_filter: PackageListFilter,
    /// Wireless host.
    pub host: String,
    /// Wireless port, `-1` when unused.
    pub port: i32,
    /// Wireless pairing code.
    pub pairing_code: String,
}

impl AdbCommand {
    fn new(kind: AdbCommandKind) -> Self {
        Self {
            kind,
            serial: String::new(),
            package_id: String::new(),
            user_id: -1,
            list_filter: PackageListFilter::All,
            host: String::new(),
            port: -1,
            pairing_code: String::new(),
        }
    }

    /// `start-server`.
    #[must_use]
    pub fn start_server() -> Self {
        Self::new(AdbCommandKind::StartServer)
    }

    /// `kill-server`.
    #[must_use]
    pub fn kill_server() -> Self {
        Self::new(AdbCommandKind::KillServer)
    }

    /// `devices -l`.
    #[must_use]
    pub fn devices() -> Self {
        Self::new(AdbCommandKind::Devices)
    }

    /// `getprop` for one device.
    #[must_use]
    pub fn get_properties(serial: &str) -> Self {
        Self {
            serial: serial.to_owned(),
            ..Self::new(AdbCommandKind::GetProperties)
        }
    }

    /// `pm list users` for one device.
    #[must_use]
    pub fn list_users(serial: &str) -> Self {
        Self {
            serial: serial.to_owned(),
            ..Self::new(AdbCommandKind::ListUsers)
        }
    }

    /// `pm list packages` for one device and user.
    #[must_use]
    pub fn list_packages(serial: &str, user_id: i32, filter: PackageListFilter) -> Self {
        Self {
            serial: serial.to_owned(),
            user_id,
            list_filter: filter,
            ..Self::new(AdbCommandKind::ListPackages)
        }
    }

    /// `pm uninstall -k` for one package and user.
    #[must_use]
    pub fn uninstall_package(serial: &str, package_id: &str, user_id: i32) -> Self {
        Self {
            serial: serial.to_owned(),
            package_id: package_id.to_owned(),
            user_id,
            ..Self::new(AdbCommandKind::UninstallPackage)
        }
    }

    /// `pm disable-user` for one package and user.
    #[must_use]
    pub fn disable_package(serial: &str, package_id: &str, user_id: i32) -> Self {
        Self {
            serial: serial.to_owned(),
            package_id: package_id.to_owned(),
            user_id,
            ..Self::new(AdbCommandKind::DisablePackage)
        }
    }

    /// `pm enable` for one package and user.
    #[must_use]
    pub fn enable_package(serial: &str, package_id: &str, user_id: i32) -> Self {
        Self {
            serial: serial.to_owned(),
            package_id: package_id.to_owned(),
            user_id,
            ..Self::new(AdbCommandKind::EnablePackage)
        }
    }

    /// `cmd package install-existing` for one package and user.
    #[must_use]
    pub fn restore_package(serial: &str, package_id: &str, user_id: i32) -> Self {
        Self {
            serial: serial.to_owned(),
            package_id: package_id.to_owned(),
            user_id,
            ..Self::new(AdbCommandKind::RestorePackage)
        }
    }

    /// Wireless pairing command.
    #[must_use]
    pub fn pair_wireless(host: &str, port: i32, pairing_code: &str) -> Self {
        Self {
            host: host.to_owned(),
            port,
            pairing_code: pairing_code.to_owned(),
            ..Self::new(AdbCommandKind::PairWireless)
        }
    }

    /// Wireless connect command.
    #[must_use]
    pub fn connect_wireless(host: &str, port: i32) -> Self {
        Self {
            host: host.to_owned(),
            port,
            ..Self::new(AdbCommandKind::ConnectWireless)
        }
    }

    /// Wireless disconnect command.
    #[must_use]
    pub fn disconnect_wireless(serial: &str) -> Self {
        Self {
            serial: serial.to_owned(),
            ..Self::new(AdbCommandKind::DisconnectWireless)
        }
    }

    /// Battery dump command.
    #[must_use]
    pub fn get_battery(serial: &str) -> Self {
        Self {
            serial: serial.to_owned(),
            ..Self::new(AdbCommandKind::GetBattery)
        }
    }
}

/// Why a command could not be built.
/// Builds the argument list for a typed command.
///
/// # Errors
/// Returns the oracle validation error for malformed serials, packages, users or wireless input.
#[allow(clippy::too_many_lines)]
pub fn build(command: &AdbCommand) -> Result<Vec<String>, CommandError> {
    let owned = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
    match command.kind {
        AdbCommandKind::StartServer => Ok(owned(&["start-server"])),
        AdbCommandKind::KillServer => Ok(owned(&["kill-server"])),
        AdbCommandKind::Devices => Ok(owned(&["devices", "-l"])),
        AdbCommandKind::GetProperties => {
            require_serial(command)?;
            Ok(owned(&["-s", &command.serial, "shell", "getprop"]))
        }
        AdbCommandKind::ListUsers => {
            require_serial(command)?;
            Ok(owned(&[
                "-s",
                &command.serial,
                "shell",
                "pm",
                "list",
                "users",
            ]))
        }
        AdbCommandKind::ListPackages => {
            require_serial(command)?;
            require_user(command.user_id)?;
            let mut arguments = vec![
                "-s".to_owned(),
                command.serial.clone(),
                "shell".to_owned(),
                "pm".to_owned(),
                "list".to_owned(),
                "packages".to_owned(),
            ];
            match command.list_filter {
                PackageListFilter::All => arguments.push("-u".to_owned()),
                PackageListFilter::System => {
                    arguments.push("-s".to_owned());
                    arguments.push("-u".to_owned());
                }
                PackageListFilter::Enabled => arguments.push("-e".to_owned()),
                PackageListFilter::Disabled => arguments.push("-d".to_owned()),
            }
            arguments.push("--user".to_owned());
            arguments.push(command.user_id.to_string());
            Ok(arguments)
        }
        AdbCommandKind::UninstallPackage => {
            require_package_command(command)?;
            Ok(owned(&[
                "-s",
                &command.serial,
                "shell",
                "pm",
                "uninstall",
                "-k",
                "--user",
                &command.user_id.to_string(),
                &command.package_id,
            ]))
        }
        AdbCommandKind::DisablePackage => {
            require_package_command(command)?;
            Ok(owned(&[
                "-s",
                &command.serial,
                "shell",
                "pm",
                "disable-user",
                "--user",
                &command.user_id.to_string(),
                &command.package_id,
            ]))
        }
        AdbCommandKind::EnablePackage => {
            require_package_command(command)?;
            Ok(owned(&[
                "-s",
                &command.serial,
                "shell",
                "pm",
                "enable",
                "--user",
                &command.user_id.to_string(),
                &command.package_id,
            ]))
        }
        AdbCommandKind::RestorePackage => {
            require_package_command(command)?;
            Ok(owned(&[
                "-s",
                &command.serial,
                "shell",
                "cmd",
                "package",
                "install-existing",
                "--user",
                &command.user_id.to_string(),
                &command.package_id,
            ]))
        }
        AdbCommandKind::PairWireless => {
            require_wireless_target(&command.host, command.port)?;
            require_pairing_code(&command.pairing_code)?;
            Ok(vec![
                "pair".to_owned(),
                format!("{}:{}", command.host, command.port),
                command.pairing_code.clone(),
            ])
        }
        AdbCommandKind::ConnectWireless => {
            require_wireless_target(&command.host, command.port)?;
            Ok(vec![
                "connect".to_owned(),
                format!("{}:{}", command.host, command.port),
            ])
        }
        AdbCommandKind::DisconnectWireless => {
            require_serial(command)?;
            Ok(owned(&["disconnect", &command.serial]))
        }
        AdbCommandKind::GetBattery => {
            require_serial(command)?;
            Ok(owned(&[
                "-s",
                &command.serial,
                "shell",
                "dumpsys",
                "battery",
            ]))
        }
    }
}
