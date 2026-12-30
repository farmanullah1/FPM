// SPDX-License-Identifier: GPL-3.0-or-later
//! Closed helper request and response wire format, matching C# `HelperProtocol.cs`.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// Maximum request line size accepted from a client (C# `MaxRequestBytes`).
pub const MAX_REQUEST_BYTES: usize = 8192;
/// Seconds the helper waits for a client connection (C# `ConnectTimeoutSeconds`).
pub const CONNECT_TIMEOUT_SECONDS: u64 = 60;

/// Closed command set accepted over the helper pipe (C# `HelperCommand`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HelperCommand {
    /// Delete fixed elevated cleanup roots for a rule id.
    #[default]
    CleanRule,
    /// Create a System Restore point with fixed PowerShell arguments.
    CreateRestorePoint,
    /// Replace or remove the FPM hosts block.
    ManageHostsBlock,
    /// Apply one catalog tweak (debloat engine, V10-R4-05).
    ApplyTweak,
    /// Revert one catalog tweak (debloat engine, V10-R4-05).
    RevertTweak,
    /// Detect one catalog tweak (debloat engine, V10-R4-05).
    DetectTweak,
    /// Run SFC verify-only or scan-now.
    RunSfc,
    /// Run DISM scan-health or restore-health.
    RunDism,
    /// Restart one allow-listed service.
    RestartService,
    /// Run CHKDSK online scan on one volume.
    ChkdskScan,
    /// Enable the Windows Sandbox optional feature.
    EnableSandboxFeature,
}

const COMMAND_NAMES: [&str; 11] = [
    "CleanRule",
    "CreateRestorePoint",
    "ManageHostsBlock",
    "ApplyTweak",
    "RevertTweak",
    "DetectTweak",
    "RunSfc",
    "RunDism",
    "RestartService",
    "ChkdskScan",
    "EnableSandboxFeature",
];

impl HelperCommand {
    /// Every command in C# enum order.
    pub const ALL: [Self; 11] = [
        Self::CleanRule,
        Self::CreateRestorePoint,
        Self::ManageHostsBlock,
        Self::ApplyTweak,
        Self::RevertTweak,
        Self::DetectTweak,
        Self::RunSfc,
        Self::RunDism,
        Self::RestartService,
        Self::ChkdskScan,
        Self::EnableSandboxFeature,
    ];

    /// Exact C# enum member name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CleanRule => "CleanRule",
            Self::CreateRestorePoint => "CreateRestorePoint",
            Self::ManageHostsBlock => "ManageHostsBlock",
            Self::ApplyTweak => "ApplyTweak",
            Self::RevertTweak => "RevertTweak",
            Self::DetectTweak => "DetectTweak",
            Self::RunSfc => "RunSfc",
            Self::RunDism => "RunDism",
            Self::RestartService => "RestartService",
            Self::ChkdskScan => "ChkdskScan",
            Self::EnableSandboxFeature => "EnableSandboxFeature",
        }
    }

    /// Parses a command name case-insensitively, like `JsonStringEnumConverter`.
    #[must_use]
    pub fn parse_name(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|command| command.name().eq_ignore_ascii_case(value))
    }

    /// Parses the C# numeric enum value.
    #[must_use]
    pub fn parse_index(value: u64) -> Option<Self> {
        usize::try_from(value)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }
}

impl Serialize for HelperCommand {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for HelperCommand {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CommandVisitor(PhantomData<HelperCommand>);

        impl Visitor<'_> for CommandVisitor {
            type Value = HelperCommand;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a helper command name or enum number")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                HelperCommand::parse_name(value)
                    .ok_or_else(|| E::unknown_variant(value, &COMMAND_NAMES))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                HelperCommand::parse_index(value).ok_or_else(|| {
                    E::invalid_value(
                        de::Unexpected::Unsigned(value),
                        &"a helper command number 0..10",
                    )
                })
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                u64::try_from(value)
                    .ok()
                    .and_then(HelperCommand::parse_index)
                    .ok_or_else(|| {
                        E::invalid_value(
                            de::Unexpected::Signed(value),
                            &"a helper command number 0..10",
                        )
                    })
            }
        }

        deserializer.deserialize_any(CommandVisitor(PhantomData))
    }
}

/// Troubleshoot request fields (C# `TroubleshootRequest`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TroubleshootRequest {
    /// SFC/DISM action name.
    pub action: String,
    /// Service name for `RestartService`.
    pub service_name: String,
    /// Volume for `ChkdskScan`.
    pub volume: String,
}

/// One registry value's exact state (C# `RegistryValueState`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RegistryValueState {
    /// Logical hive name.
    pub hive: String,
    /// Registry key path.
    pub path: String,
    /// Value name.
    pub name: String,
    /// True when the value existed before the change.
    pub existed: bool,
    /// Value type name.
    pub value_type: String,
    /// JSON value.
    pub value: Option<Value>,
}

/// One request line on the helper pipe (C# `HelperRequest`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HelperRequest {
    /// Closed command.
    pub command: HelperCommand,
    /// Fixed cleanup rule id.
    pub rule_id: String,
    /// Client request id echoed in the response.
    pub request_id: String,
    /// Hosts domains; empty removes the FPM block.
    pub domains: Vec<String>,
    /// Catalog tweak id for debloat commands.
    pub tweak_id: String,
    /// Pre-state for `RevertTweak`.
    pub restore: Vec<RegistryValueState>,
    /// Typed target user token for debloat.
    pub target_user: String,
    /// Troubleshoot fields.
    pub troubleshoot: TroubleshootRequest,
}

/// One response line from the helper (C# `HelperResponse`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperResponse {
    /// True when the command completed.
    pub success: bool,
    /// True when the user declined administrator permission.
    pub cancelled: bool,
    /// Bytes the helper freed.
    pub bytes_freed: u64,
    /// Files the helper deleted.
    pub files_deleted: u32,
    /// Files the helper skipped.
    pub files_skipped: u32,
    /// Human-readable result text.
    pub message: String,
    /// Echoed request id.
    pub request_id: String,
    /// True when a failed apply restored what it had changed.
    pub rolled_back: bool,
    /// `DetectTweak` result (null for other commands).
    pub detected: Option<bool>,
    /// Registry states for debloat commands.
    pub values: Vec<RegistryValueState>,
    /// Resolved target display text.
    pub target_user: String,
}

impl HelperResponse {
    /// Successful response with the request id echoed and zero counts.
    #[must_use]
    pub fn success(request: &HelperRequest, message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            request_id: request.request_id.clone(),
            ..Self::default()
        }
    }

    /// Cleanup success response with measured byte and file counts.
    #[must_use]
    pub fn clean_success(
        request: &HelperRequest,
        bytes: u64,
        deleted: u32,
        skipped: u32,
        message: impl Into<String>,
    ) -> Self {
        Self {
            success: true,
            bytes_freed: bytes,
            files_deleted: deleted,
            files_skipped: skipped,
            message: message.into(),
            request_id: request.request_id.clone(),
            ..Self::default()
        }
    }

    /// Failure response with the request id echoed.
    #[must_use]
    pub fn failure(request: &HelperRequest, message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            request_id: request.request_id.clone(),
            ..Self::default()
        }
    }
}

/// Parses one request line; unknown fields are ignored like the C# serializer.
///
/// # Errors
///
/// Returns a JSON error description when the line is not a valid request.
pub fn parse_request(line: &str) -> Result<HelperRequest, String> {
    serde_json::from_str(line).map_err(|error| error.to_string())
}

/// Serializes one request to the compact single-line wire form.
///
/// # Errors
///
/// Returns a JSON error description when serialization fails.
pub fn request_to_wire(request: &HelperRequest) -> Result<String, String> {
    serde_json::to_string(request).map_err(|error| error.to_string())
}

/// Serializes one response to the compact single-line wire form.
///
/// # Errors
///
/// Returns a JSON error description when serialization fails.
pub fn response_to_wire(response: &HelperResponse) -> Result<String, String> {
    serde_json::to_string(response).map_err(|error| error.to_string())
}

/// Returns the C# enum member names in order.
#[must_use]
pub fn command_names() -> Vec<&'static str> {
    HelperCommand::ALL
        .into_iter()
        .map(HelperCommand::name)
        .collect()
}
