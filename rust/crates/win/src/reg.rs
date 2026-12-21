// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only registry access behind a trait, with an in-memory fake for tests.
//!
//! The C# app reads registry values for startup, debloat and app reporting; writes only happen
//! through reviewed plan executors after a `.reg` backup. This first slice defines the typed,
//! read-only surface and the fake every test uses — **never the real registry**.

use std::collections::BTreeMap;

use crate::error::WinError;

/// Registry root keys exposed through [`RegKey`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RegHive {
    /// `HKEY_CLASSES_ROOT`.
    ClassesRoot,
    /// `HKEY_CURRENT_USER`.
    CurrentUser,
    /// `HKEY_LOCAL_MACHINE`.
    LocalMachine,
    /// `HKEY_USERS`.
    Users,
}

impl RegHive {
    const fn as_str(self) -> &'static str {
        match self {
            Self::ClassesRoot => "HKEY_CLASSES_ROOT",
            Self::CurrentUser => "HKEY_CURRENT_USER",
            Self::LocalMachine => "HKEY_LOCAL_MACHINE",
            Self::Users => "HKEY_USERS",
        }
    }
}

/// A typed registry value held by [`FakeRegKey`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegData {
    /// A `REG_SZ` / `REG_EXPAND_SZ` value as text.
    String(String),
    /// A `REG_DWORD` value.
    U32(u32),
}

/// Read-only access to registry keys and values.
///
/// Writes are intentionally not part of this trait: debloat and startup writers must go through
/// reviewed plan executors (card V10-R4-05), never direct registry calls.
pub trait RegKey {
    /// True when `subkey` exists under `hive`.
    ///
    /// # Errors
    ///
    /// Returns [`WinError`] when the backend cannot answer.
    fn key_exists(&self, hive: RegHive, subkey: &str) -> Result<bool, WinError>;

    /// Reads a string value; `Ok(None)` means the key or value is absent.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::WrongValueType`] when the value has another type, or another
    /// [`WinError`] when the backend fails.
    fn string(&self, hive: RegHive, subkey: &str, value: &str) -> Result<Option<String>, WinError>;

    /// Reads a `REG_DWORD` value; `Ok(None)` means the key or value is absent.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::WrongValueType`] when the value has another type, or another
    /// [`WinError`] when the backend fails.
    fn u32(&self, hive: RegHive, subkey: &str, value: &str) -> Result<Option<u32>, WinError>;
}

/// In-memory [`RegKey`] for tests. It never touches the real Windows registry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FakeRegKey {
    keys: BTreeMap<String, BTreeMap<String, RegData>>,
}

impl FakeRegKey {
    /// Creates an empty fake registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an empty key (an existing key is kept with its values).
    pub fn create_key(&mut self, hive: RegHive, subkey: &str) {
        self.keys.entry(key_path(hive, subkey)).or_default();
    }

    /// Stores a string value for test setup.
    pub fn set_string(&mut self, hive: RegHive, subkey: &str, name: &str, value: &str) {
        self.keys
            .entry(key_path(hive, subkey))
            .or_default()
            .insert(name.to_owned(), RegData::String(value.to_owned()));
    }

    /// Stores a `REG_DWORD` value for test setup.
    pub fn set_u32(&mut self, hive: RegHive, subkey: &str, name: &str, value: u32) {
        self.keys
            .entry(key_path(hive, subkey))
            .or_default()
            .insert(name.to_owned(), RegData::U32(value));
    }

    /// Removes a value for test setup; returns true when it existed.
    pub fn remove_value(&mut self, hive: RegHive, subkey: &str, name: &str) -> bool {
        self.keys
            .get_mut(&key_path(hive, subkey))
            .and_then(|values| values.remove(name))
            .is_some()
    }

    /// Removes a key and its values for test setup.
    pub fn remove_key(&mut self, hive: RegHive, subkey: &str) -> bool {
        self.keys.remove(&key_path(hive, subkey)).is_some()
    }
}

impl RegKey for FakeRegKey {
    fn key_exists(&self, hive: RegHive, subkey: &str) -> Result<bool, WinError> {
        Ok(self.keys.contains_key(&key_path(hive, subkey)))
    }

    fn string(&self, hive: RegHive, subkey: &str, value: &str) -> Result<Option<String>, WinError> {
        match self.value(hive, subkey, value) {
            None => Ok(None),
            Some(RegData::String(text)) => Ok(Some(text.clone())),
            Some(RegData::U32(_)) => Err(WinError::WrongValueType),
        }
    }

    fn u32(&self, hive: RegHive, subkey: &str, value: &str) -> Result<Option<u32>, WinError> {
        match self.value(hive, subkey, value) {
            None => Ok(None),
            Some(RegData::U32(number)) => Ok(Some(*number)),
            Some(RegData::String(_)) => Err(WinError::WrongValueType),
        }
    }
}

impl FakeRegKey {
    fn value(&self, hive: RegHive, subkey: &str, value: &str) -> Option<&RegData> {
        self.keys
            .get(&key_path(hive, subkey))
            .and_then(|values| values.get(value))
    }
}

fn key_path(hive: RegHive, subkey: &str) -> String {
    format!("{}\\{}", hive.as_str(), subkey.trim_matches('\\'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_reads_typed_values_and_reports_missing_entries() {
        let mut registry = FakeRegKey::new();
        registry.create_key(RegHive::CurrentUser, r"Software\FPM");
        registry.set_string(RegHive::CurrentUser, r"Software\FPM", "LastPage", "home");
        registry.set_u32(RegHive::CurrentUser, r"Software\FPM", "SchemaVersion", 3);

        assert!(
            registry
                .key_exists(RegHive::CurrentUser, r"Software\FPM")
                .expect("key exists")
        );
        assert!(
            !registry
                .key_exists(RegHive::LocalMachine, r"Software\FPM")
                .expect("key missing")
        );
        assert_eq!(
            registry
                .string(RegHive::CurrentUser, r"Software\FPM", "LastPage")
                .expect("string read"),
            Some("home".to_owned())
        );
        assert_eq!(
            registry
                .u32(RegHive::CurrentUser, r"Software\FPM", "SchemaVersion")
                .expect("number read"),
            Some(3)
        );
        assert_eq!(
            registry
                .string(RegHive::CurrentUser, r"Software\FPM", "Missing")
                .expect("missing value is None"),
            None
        );
    }

    #[test]
    fn fake_refuses_a_read_with_the_wrong_type() {
        let mut registry = FakeRegKey::new();
        registry.set_string(RegHive::LocalMachine, r"Software\FPM", "Name", "FPM");
        registry.set_u32(RegHive::LocalMachine, r"Software\FPM", "Count", 2);

        assert!(matches!(
            registry.u32(RegHive::LocalMachine, r"Software\FPM", "Name"),
            Err(WinError::WrongValueType)
        ));
        assert!(matches!(
            registry.string(RegHive::LocalMachine, r"Software\FPM", "Count"),
            Err(WinError::WrongValueType)
        ));
        assert!(registry.remove_value(RegHive::LocalMachine, r"Software\FPM", "Count"));
        assert!(registry.remove_key(RegHive::LocalMachine, r"Software\FPM"));
        assert!(
            !registry
                .key_exists(RegHive::LocalMachine, r"Software\FPM")
                .expect("removed key")
        );
    }
}
