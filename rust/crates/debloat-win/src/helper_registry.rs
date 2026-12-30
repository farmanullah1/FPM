// SPDX-License-Identifier: GPL-3.0-or-later
//! Registry and optional-feature seams for the helper debloat commands, matching `DebloatRegistry.cs`.

use serde_json::Value;

use crate::model::{DebloatAction, DebloatTarget, DebloatTargetKind, RegistryValueState};

/// Registry root used by the backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegRoot {
    /// `HKEY_CURRENT_USER`.
    CurrentUser,
    /// `HKEY_LOCAL_MACHINE`.
    LocalMachine,
    /// `HKEY_USERS`.
    Users,
}

/// Typed registry data matching the C# CLR values stored by `DebloatRegistry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegData {
    /// 32-bit number.
    DWord(u32),
    /// 64-bit number.
    QWord(u64),
    /// String (`REG_SZ`).
    String(String),
    /// Expandable string (`REG_EXPAND_SZ`).
    ExpandString(String),
    /// Multi-string (`REG_MULTI_SZ`).
    MultiString(Vec<String>),
    /// Binary bytes (`REG_BINARY`).
    Binary(Vec<u8>),
}

impl RegData {
    /// Exact C# value type label.
    #[must_use]
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::DWord(_) => "DWord",
            Self::QWord(_) => "QWord",
            Self::String(_) => "String",
            Self::ExpandString(_) => "ExpandString",
            Self::MultiString(_) => "MultiString",
            Self::Binary(_) => "Binary",
        }
    }

    /// JSON value representation used in `RegistryValueState.value`.
    #[must_use]
    pub fn to_json(&self) -> Value {
        match self {
            Self::DWord(number) => Value::from(*number),
            Self::QWord(number) => Value::from(*number),
            Self::String(text) | Self::ExpandString(text) => Value::String(text.clone()),
            Self::MultiString(items) => {
                Value::Array(items.iter().cloned().map(Value::String).collect())
            }
            Self::Binary(bytes) => Value::String(hex_string(bytes)),
        }
    }

    /// Converts catalog or restore JSON data with the C# `ToClr`/`ToKind` rules.
    ///
    /// # Errors
    ///
    /// Returns an error when the JSON data does not match the requested type.
    pub fn from_parts(value_type: &str, value: Option<&Value>) -> Result<Self, String> {
        let Some(value) = value else {
            return match value_type {
                "DWord" | "QWord" | "MultiString" | "Binary" => {
                    Err("Registry value data is missing.".to_owned())
                }
                "ExpandString" => Ok(Self::ExpandString(String::new())),
                _ => Ok(Self::String(String::new())),
            };
        };
        match value_type {
            "DWord" => value
                .as_u64()
                .and_then(|number| u32::try_from(number).ok())
                .map(Self::DWord)
                .ok_or_else(|| "DWord value must be an unsigned 32-bit number.".to_owned()),
            "QWord" => value
                .as_u64()
                .map(Self::QWord)
                .ok_or_else(|| "QWord value must be an unsigned 64-bit number.".to_owned()),
            "MultiString" => value
                .as_array()
                .map(|items| {
                    Self::MultiString(
                        items
                            .iter()
                            .map(|item| item.as_str().unwrap_or("").to_owned())
                            .collect(),
                    )
                })
                .ok_or_else(|| "MultiString value must be an array.".to_owned()),
            "Binary" => value
                .as_str()
                .ok_or_else(|| "Binary value must be a hexadecimal string.".to_owned())
                .and_then(decode_hex)
                .map(Self::Binary),
            "ExpandString" => value
                .as_str()
                .map(|text| Self::ExpandString(text.to_owned()))
                .ok_or_else(|| "ExpandString value must be a string.".to_owned()),
            _ => value
                .as_str()
                .map(|text| Self::String(text.to_owned()))
                .ok_or_else(|| "String value must be a string.".to_owned()),
        }
    }
}

fn hex_string(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

fn decode_hex(text: &str) -> Result<Vec<u8>, String> {
    if !text.len().is_multiple_of(2) {
        return Err("Binary hexadecimal text has an odd length.".to_owned());
    }
    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16)
                .map_err(|_| "Binary hexadecimal text is invalid.".to_owned())
        })
        .collect()
}

/// Platform registry backend seam.
pub trait RegistryBackend {
    /// Reads one value; missing key or value returns `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Returns the platform error text when the read fails.
    fn read(&mut self, root: RegRoot, subkey: &str, name: &str) -> Result<Option<RegData>, String>;
    /// Creates the key path as needed and writes one value.
    ///
    /// # Errors
    ///
    /// Returns the platform error text when the write fails.
    fn write(
        &mut self,
        root: RegRoot,
        subkey: &str,
        name: &str,
        data: &RegData,
    ) -> Result<(), String>;
    /// Deletes one value; a missing key or value succeeds.
    ///
    /// # Errors
    ///
    /// Returns the platform error text when deletion fails.
    fn delete_value(&mut self, root: RegRoot, subkey: &str, name: &str) -> Result<(), String>;
}

/// Optional-feature backend seam (DISM in production).
pub trait FeatureBackend {
    /// True when the feature is enabled.
    ///
    /// # Errors
    ///
    /// Returns the process error text when DISM cannot be started.
    fn is_enabled(&mut self, name: &str) -> Result<bool, String>;
    /// Enables or disables the feature.
    ///
    /// # Errors
    ///
    /// Returns the DISM failure message.
    fn set_enabled(&mut self, name: &str, enable: bool) -> Result<(), String>;
}

/// Registry access for one resolved target.
pub struct DebloatRegistry<'a> {
    target: &'a DebloatTarget,
    backend: &'a mut dyn RegistryBackend,
}

impl<'a> DebloatRegistry<'a> {
    /// Creates a registry view over `target`.
    pub fn new(target: &'a DebloatTarget, backend: &'a mut dyn RegistryBackend) -> Self {
        Self { target, backend }
    }

    /// Captures exact state for the registry targets of `actions`, deduplicated case-insensitively.
    ///
    /// # Errors
    ///
    /// Returns the read error when capturing fails.
    pub fn capture(
        &mut self,
        actions: &[DebloatAction],
    ) -> Result<Vec<RegistryValueState>, String> {
        let mut states = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for action in actions {
            let Some(name) = action.value_name() else {
                continue;
            };
            let (Some(hive), Some(path)) = (action.hive(), action.path()) else {
                continue;
            };
            let key = format!("{hive}\\{path}\\{name}").to_lowercase();
            if !seen.insert(key) {
                continue;
            }
            states.push(self.read_state(hive, path, name)?);
        }
        Ok(states)
    }

    /// Reads one logical value into a journal state.
    ///
    /// # Errors
    ///
    /// Returns the read error when the value cannot be read.
    pub fn read_state(
        &mut self,
        logical_hive: &str,
        path: &str,
        name: &str,
    ) -> Result<RegistryValueState, String> {
        let (root, subkey) = self.root_and_subkey(logical_hive, path)?;
        if let Some(data) = self.backend.read(root, &subkey, name)? {
            Ok(RegistryValueState {
                hive: logical_hive.to_owned(),
                path: path.to_owned(),
                name: name.to_owned(),
                existed: true,
                value_type: data.kind_name().to_owned(),
                value: Some(data.to_json()),
            })
        } else {
            Ok(RegistryValueState {
                hive: logical_hive.to_owned(),
                path: path.to_owned(),
                name: name.to_owned(),
                existed: false,
                ..RegistryValueState::default()
            })
        }
    }

    /// Executes a registry value action.
    ///
    /// # Errors
    ///
    /// Returns an error for unsupported actions and platform write failures.
    pub fn execute(&mut self, action: &DebloatAction) -> Result<(), String> {
        match action {
            DebloatAction::RegistryDelete {
                hive, path, name, ..
            } => {
                let (root, subkey) = self.root_and_subkey(hive, path)?;
                self.backend.delete_value(root, &subkey, name)
            }
            DebloatAction::RegistrySet {
                hive,
                path,
                name,
                value_type,
                value,
            } => {
                let data = RegData::from_parts(value_type, Some(value))?;
                let (root, subkey) = self.root_and_subkey(hive, path)?;
                self.backend.write(root, &subkey, name, &data)
            }
            DebloatAction::RegistryKeyDelete { .. }
            | DebloatAction::OptionalFeature { .. }
            | DebloatAction::AppxRemove { .. } => {
                Err("This action is not a registry value change.".to_owned())
            }
        }
    }

    /// Restores each state, continuing after individual failures like the C# oracle.
    pub fn try_restore(
        &mut self,
        states: &[RegistryValueState],
        log: &mut dyn FnMut(&str),
    ) -> bool {
        let mut ok = true;
        for state in states {
            let result = self.restore_state(state);
            if let Err(error) = result {
                ok = false;
                log(&format!(
                    "Restore failed for {}\\{}\\{}: {error}",
                    state.hive, state.path, state.name
                ));
            }
        }
        ok
    }

    fn restore_state(&mut self, state: &RegistryValueState) -> Result<(), String> {
        let (root, subkey) = self.root_and_subkey(&state.hive, &state.path)?;
        if !state.existed {
            return self.backend.delete_value(root, &subkey, &state.name);
        }
        let data = RegData::from_parts(&state.value_type, state.value.as_ref())?;
        self.backend.write(root, &subkey, &state.name, &data)
    }

    fn root_and_subkey(&self, logical_hive: &str, path: &str) -> Result<(RegRoot, String), String> {
        match logical_hive {
            "HKLM" => Ok((RegRoot::LocalMachine, path.to_owned())),
            "HKCU" if self.target.kind == DebloatTargetKind::CurrentUser => {
                Ok((RegRoot::CurrentUser, path.to_owned()))
            }
            "HKCU" => {
                let lower = self.target.mount_root.to_ascii_lowercase();
                if !lower.starts_with("hku\\") {
                    return Err("The user target has no valid HKU mount.".to_owned());
                }
                let mount = self
                    .target
                    .mount_root
                    .get(4..)
                    .ok_or_else(|| "The user target has no valid HKU mount.".to_owned())?;
                Ok((RegRoot::Users, format!("{mount}\\{path}")))
            }
            _ => Err(format!("Unknown hive '{logical_hive}'.")),
        }
    }
}
