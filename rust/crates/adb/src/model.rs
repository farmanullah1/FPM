// SPDX-License-Identifier: GPL-3.0-or-later
//! ADB models, package constants and onboarding texts (C# `Core/Android/AdbModels.cs`,
//! `AdbPackage.cs`).

use serde::{Deserialize, Serialize};

/// The state reported by `adb devices -l`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdbDeviceState {
    /// Authorized and usable.
    Device,
    /// Waiting for the USB debugging prompt.
    Unauthorized,
    /// Connected but offline.
    Offline,
    /// Windows denied USB access.
    NoPermissions,
    /// Another state text.
    Unknown,
}

/// How a device is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdbConnectionKind {
    /// USB cable.
    Usb,
    /// Wireless debugging.
    Wireless,
    /// Emulator.
    Emulator,
    /// Unknown transport.
    Unknown,
}

/// One device row from `adb devices -l`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbDevice {
    /// Device serial.
    pub serial: String,
    /// Parsed state.
    pub state: AdbDeviceState,
    /// Raw state text.
    pub raw_state: String,
    /// `model:` attribute.
    pub model: Option<String>,
    /// `product:` attribute.
    pub product: Option<String>,
    /// `device:` attribute.
    pub device: Option<String>,
    /// `transport_id:` attribute.
    pub transport_id: Option<String>,
    /// Connection kind derived from the serial.
    pub connection: AdbConnectionKind,
}

impl AdbDevice {
    /// True when the device is authorized.
    #[must_use]
    pub fn is_usable(&self) -> bool {
        self.state == AdbDeviceState::Device
    }

    /// Display name with underscores replaced when a model is known.
    #[must_use]
    pub fn display_name(&self) -> String {
        match &self.model {
            Some(model) if !model.is_empty() => {
                format!("{} · {}", model.replace('_', " "), self.serial)
            }
            _ => self.serial.clone(),
        }
    }

    /// Human state label.
    #[must_use]
    pub fn state_text(&self) -> &'static str {
        match self.state {
            AdbDeviceState::Device => "Authorized",
            AdbDeviceState::Unauthorized => "Unauthorized",
            AdbDeviceState::Offline => "Offline",
            AdbDeviceState::NoPermissions => "No USB permission",
            AdbDeviceState::Unknown => "Unknown",
        }
    }
}

/// One Android user from `pm list users`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbUser {
    /// Numeric user id.
    pub id: i32,
    /// User name.
    pub name: String,
    /// Raw flags text.
    pub flags: String,
    /// True when marked running.
    pub is_running: bool,
    /// True for a work profile (0x20 flag or "work" in the name).
    pub is_work_profile: bool,
}

/// Device identity from `getprop`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbDeviceInfo {
    /// Device serial.
    pub serial: String,
    /// Brand.
    pub brand: String,
    /// Manufacturer.
    pub manufacturer: String,
    /// Model or market name.
    pub model: String,
    /// Device codename.
    pub device: String,
    /// Android release.
    pub android_version: String,
    /// SDK level.
    pub sdk_level: String,
    /// Build fingerprint.
    pub build_fingerprint: String,
    /// Security patch.
    pub security_patch: String,
    /// Incremental build.
    pub incremental: String,
    /// Display name.
    pub display_name: String,
    /// Connection label.
    pub transport: String,
}

/// ADB availability/locate status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdbStatusKind {
    /// Ready to use.
    Ready,
    /// No `adb.exe` found.
    Missing,
    /// Found but not Google-signed.
    Unverified,
    /// Download declined.
    Declined,
    /// Download or extraction failed.
    DownloadFailed,
    /// Archive hash mismatch.
    ChecksumMismatch,
    /// No device connected.
    NoDevice,
    /// Device unauthorized.
    Unauthorized,
    /// Device offline.
    Offline,
    /// No USB permission.
    NoPermissions,
    /// ADB returned no usable response.
    ProcessFailed,
}

/// Device snapshot from a refresh.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbSnapshot {
    /// Status kind.
    pub kind: AdbStatusKind,
    /// Status message.
    pub message: String,
    /// Located executable path.
    pub executable_path: Option<String>,
    /// Listed devices.
    pub devices: Vec<AdbDevice>,
    /// True when FPM started the ADB server.
    pub server_started_by_fpm: bool,
}

impl AdbSnapshot {
    /// True when at least one usable device exists.
    #[must_use]
    pub fn has_usable_device(&self) -> bool {
        self.devices.iter().any(AdbDevice::is_usable)
    }
}

/// Result of locating `adb.exe`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbLocateResult {
    /// Status kind.
    pub kind: AdbStatusKind,
    /// Executable path.
    pub executable_path: Option<String>,
    /// Status message.
    pub message: String,
}

/// Result of provisioning platform-tools.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbProvisionResult {
    /// Status kind.
    pub kind: AdbStatusKind,
    /// Executable path.
    pub executable_path: Option<String>,
    /// Status message.
    pub message: String,
}

impl AdbProvisionResult {
    /// True only for `Ready`.
    #[must_use]
    pub fn success(&self) -> bool {
        self.kind == AdbStatusKind::Ready
    }
}

/// Pre-apply health check values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdbHealthStatus {
    /// Battery percent when known.
    pub battery_percent: Option<i32>,
    /// AC powered flag.
    pub ac_powered: Option<bool>,
    /// USB powered flag.
    pub usb_powered: Option<bool>,
    /// Device unlocked flag.
    pub device_unlocked: bool,
    /// USB debugging authorized flag.
    pub usb_debugging_authorized: bool,
    /// Connection stable flag.
    pub connection_stable: bool,
    /// Health message.
    pub message: String,
}

impl AdbHealthStatus {
    /// True unless a known battery percent is below 30.
    #[must_use]
    pub fn is_apply_safe(&self) -> bool {
        self.battery_percent.is_none_or(|percent| percent >= 30)
    }
}

/// The one platform-tools package FPM may offer (never bundled).
pub struct AdbPackage;

impl AdbPackage {
    /// Pinned version.
    pub const VERSION: &'static str = "35.0.2";
    /// Archive file name.
    pub const ARCHIVE_NAME: &'static str = "platform-tools_r35.0.2-win.zip";
    /// Official download URL.
    pub const DOWNLOAD_URL: &'static str =
        "https://dl.google.com/android/repository/platform-tools_r35.0.2-win.zip";
    /// Pinned archive SHA-256.
    pub const SHA256: &'static str =
        "2975a3eac0b19182748d64195375ad056986561d994fffbdc64332a516300bb9";
    /// Archive size in bytes.
    pub const ARCHIVE_BYTES: i64 = 6_700_829;
    /// License URL.
    pub const LICENSE_URL: &'static str = "https://developer.android.com/studio/terms";
    /// License notice.
    pub const LICENSE_NOTICE: &'static str = "Google Android SDK Platform-Tools 35.0.2 is governed by the Android SDK License Agreement. \
         FPM does not bundle these tools. After you accept, FPM downloads the official archive, \
         checks the pinned SHA-256 and requires a valid Google Authenticode signature before use. \
         License: developer.android.com/studio/terms";
}

/// Onboarding copy for each ADB status.
pub struct AdbOnboarding;

impl AdbOnboarding {
    /// Returns the oracle onboarding text for `kind`.
    #[must_use]
    pub fn text(kind: AdbStatusKind) -> &'static str {
        match kind {
            AdbStatusKind::Missing => {
                "ADB was not found. Set a path above, install Android platform-tools, or download Google's official package after accepting the Android SDK license. FPM never downloads automatically."
            }
            AdbStatusKind::Unverified => {
                "The adb.exe found is missing a valid Google Authenticode signature, so FPM will not run it. Choose another copy or download the official platform-tools package."
            }
            AdbStatusKind::Declined => {
                "Download declined. No network request was made and no files were changed."
            }
            AdbStatusKind::ChecksumMismatch => {
                "The downloaded archive did not match the pinned SHA-256 checksum. It was deleted before extraction; nothing was installed."
            }
            AdbStatusKind::DownloadFailed => {
                "The platform-tools download or extraction did not complete. Nothing was installed; check the network and try again."
            }
            AdbStatusKind::NoDevice => {
                "No Android device is connected. On the phone: enable Developer options, turn on USB debugging, install the OEM USB driver, then try another cable or USB port. Driver link: developer.android.com/studio/run/oem-usb#Drivers"
            }
            AdbStatusKind::Unauthorized => {
                "The phone is connected but not authorized. Unlock it and accept the USB debugging prompt; tick \u{201C}Always allow from this computer\u{201D}."
            }
            AdbStatusKind::Offline => {
                "The device is offline. Reconnect the USB cable, unlock the phone, and refresh. If it stays offline, restart the ADB server."
            }
            AdbStatusKind::NoPermissions => {
                "Windows denied USB access to the device. Install the OEM USB driver and check the cable/port; FPM cannot fix a missing driver."
            }
            AdbStatusKind::ProcessFailed => {
                "ADB did not return a usable response. Refresh to retry; the app log has the exact command result."
            }
            AdbStatusKind::Ready => {
                "The selected device is ready for read-only identity checks. Package scanning and actions belong to later Android cards."
            }
        }
    }
}
