// SPDX-License-Identifier: GPL-3.0-or-later
//! Snapshot models, pure snapshot/log builders (C# `AndroidBackupModels.cs`,
//! `AndroidBackupService.cs`).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::model::{AdbDevice, AdbUser};
use crate::package::{PackageAction, PackageActionRequest, PackageActionResult, PackageState};

mod state_serde {
    use super::{Deserialize, Deserializer, PackageState, Serializer};

    /// Serializes the state as the C# numeric enum value (0 Enabled, 1 Disabled, 2 Uninstalled).
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(super) fn serialize<S: Serializer>(
        state: &PackageState,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let value = match state {
            PackageState::Enabled => 0_u8,
            PackageState::Disabled => 1,
            PackageState::Uninstalled => 2,
        };
        serializer.serialize_u8(value)
    }

    /// Reads a numeric C# state or a Rust string state.
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<PackageState, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        if let Some(number) = value.as_u64() {
            return match number {
                0 => Ok(PackageState::Enabled),
                1 => Ok(PackageState::Disabled),
                2 => Ok(PackageState::Uninstalled),
                _ => Err(serde::de::Error::custom("invalid package state")),
            };
        }
        if let Some(text) = value.as_str() {
            return match text {
                "Enabled" => Ok(PackageState::Enabled),
                "Disabled" => Ok(PackageState::Disabled),
                "Uninstalled" => Ok(PackageState::Uninstalled),
                _ => Err(serde::de::Error::custom("invalid package state")),
            };
        }
        Err(serde::de::Error::custom("invalid package state"))
    }
}

/// One snapshot entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AndroidPackageSnapshotEntry {
    /// Package id.
    pub package_id: String,
    /// State at snapshot time.
    #[serde(with = "state_serde")]
    pub state: PackageState,
}

/// A saved package snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AndroidPackageSnapshot {
    /// Snapshot id.
    pub id: String,
    /// Creation time string (ISO 8601).
    pub created_at: String,
    /// SHA-256 of the device serial.
    pub device_serial_hash: String,
    /// Device model or display name.
    pub device_model: String,
    /// Android user id.
    pub user_id: i32,
    /// Android user name.
    pub user_name: String,
    /// Packages sorted by id ordinal.
    pub packages: Vec<AndroidPackageSnapshotEntry>,
}

/// SHA-256 hex string of a device serial.
#[must_use]
pub fn hash_serial(serial: &str) -> String {
    let digest = Sha256::digest(serial.as_bytes());
    crate::hex::encode(&digest)
}

/// Replaces CR/LF/tab with spaces for one log line field.
#[must_use]
pub fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            '\r' | '\n' | '\t' => ' ',
            other => other,
        })
        .collect()
}

/// Builds snapshot data without touching disk.
#[must_use]
pub fn build_snapshot(
    device: &AdbDevice,
    user: &AdbUser,
    scan: &crate::package::PackageScan,
    created_at: &str,
    stamp: &str,
) -> AndroidPackageSnapshot {
    let serial_hash = hash_serial(&device.serial);
    let id = format!(
        "{}_{}_{}",
        &serial_hash[..serial_hash.len().min(12)],
        user.id,
        stamp
    );
    let mut packages: Vec<AndroidPackageSnapshotEntry> = scan
        .packages
        .iter()
        .map(|package| AndroidPackageSnapshotEntry {
            package_id: package.id.clone(),
            state: package.state,
        })
        .collect();
    packages.sort_by(|left, right| left.package_id.cmp(&right.package_id));
    AndroidPackageSnapshot {
        id,
        created_at: created_at.to_owned(),
        device_serial_hash: serial_hash,
        device_model: device
            .model
            .clone()
            .unwrap_or_else(|| device.display_name()),
        user_id: user.id,
        user_name: user.name.clone(),
        packages,
    }
}

/// Maps a snapshot back to restore requests.
#[must_use]
pub fn restore_requests(snapshot: &AndroidPackageSnapshot) -> Vec<PackageActionRequest> {
    snapshot
        .packages
        .iter()
        .map(|entry| {
            let action = match entry.state {
                PackageState::Enabled => PackageAction::Enable,
                PackageState::Disabled => PackageAction::Disable,
                PackageState::Uninstalled => PackageAction::Restore,
            };
            PackageActionRequest {
                package_id: entry.package_id.clone(),
                action,
            }
        })
        .collect()
}

/// Builds log lines for one batch.
#[must_use]
pub fn log_lines(
    device: &AdbDevice,
    user: &AdbUser,
    results: &[PackageActionResult],
    timestamp: &str,
) -> Vec<String> {
    let serial_hash = hash_serial(&device.serial);
    let model = sanitize(
        device
            .model
            .clone()
            .unwrap_or_else(|| device.display_name())
            .as_str(),
    );
    results
        .iter()
        .map(|result| {
            format!(
                "{timestamp}\tserial={serial_hash}\tmodel={model}\tuser={}\tpackage={}\taction={}\tresult={}:{}",
                user.id,
                result.package_id,
                result.action,
                result_status_text(result.status),
                sanitize(&result.message)
            )
        })
        .collect()
}

fn result_status_text(status: crate::package::PackageResultStatus) -> &'static str {
    match status {
        crate::package::PackageResultStatus::Ok => "Ok",
        crate::package::PackageResultStatus::Already => "Already",
        crate::package::PackageResultStatus::Failed => "Failed",
        crate::package::PackageResultStatus::BlockedDenylist => "BlockedDenylist",
    }
}
