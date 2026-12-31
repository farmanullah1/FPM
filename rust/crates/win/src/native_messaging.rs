// SPDX-License-Identifier: GPL-3.0-or-later
//! Audited per-user (`HKCU\`) native-messaging registry helpers (card V10-R5-03).
//!
//! Only keys prefixed with `HKCU\` are accepted, mirroring `HkcuNativeMessagingRegistry`:
//! a mistyped path can never reach `HKLM`.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegDeleteTreeW, RegOpenKeyExW, RegSetValueExW,
};
use windows::core::PCWSTR;

use crate::reg::RegHive;
use crate::startup::registry_string;

const HKCU_PREFIX: &str = "HKCU\\";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn close(key: HKEY) {
    // SAFETY: `key` was returned open by this module and is not used after this call.
    let _ = unsafe { RegCloseKey(key) };
}

fn strip_hkcu(key_path: &str) -> Result<&str, String> {
    if key_path.len() >= HKCU_PREFIX.len()
        && key_path[..HKCU_PREFIX.len()].eq_ignore_ascii_case(HKCU_PREFIX)
    {
        Ok(&key_path[HKCU_PREFIX.len()..])
    } else {
        Err(format!(
            "Only {HKCU_PREFIX} keys are written here, not '{key_path}'."
        ))
    }
}

/// Reads the default string value (`(Default)`) of an `HKCU\...` key.
///
/// # Errors
/// Returns an error if `key_path` does not begin with `HKCU\`.
pub fn hkcu_default_get(key_path: &str) -> Result<Option<String>, String> {
    let subkey = strip_hkcu(key_path)?;
    Ok(registry_string(RegHive::CurrentUser, subkey, "")
        .ok()
        .flatten())
}

/// Writes the default string value (`(Default)`) of an `HKCU\...` key.
///
/// # Errors
/// Returns an error if `key_path` does not begin with `HKCU\` or the registry write fails.
pub fn hkcu_default_set(key_path: &str, value: &str) -> Result<(), String> {
    let subkey = strip_hkcu(key_path)?;
    let path = wide(subkey);
    let mut key = HKEY::default();
    // SAFETY: `path` is a valid NUL-terminated UTF-16 string and `key` is a valid handle slot.
    // Optional class/security/disposition pointers are null; the opened key is closed below.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &raw mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("The key {key_path} could not be created."));
    }
    let value_wide = wide(value);
    let bytes = value_wide.len() * std::mem::size_of::<u16>();
    // SAFETY: `value_wide` owns `bytes` initialized UTF-16 bytes for the duration of the call.
    let data = unsafe { std::slice::from_raw_parts(value_wide.as_ptr().cast::<u8>(), bytes) };
    // SAFETY: `key` is an open HKCU key; passing `PCWSTR::null()` writes the default value.
    let write = unsafe { RegSetValueExW(key, PCWSTR::null(), None, REG_SZ, Some(data)) };
    close(key);
    if write == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!("Could not write default value for {key_path}."))
    }
}

/// Deletes an `HKCU\...` key tree; returns `Ok(false)` if the key did not exist.
///
/// # Errors
/// Returns an error if `key_path` does not begin with `HKCU\` or deletion fails.
pub fn hkcu_delete_key_tree(key_path: &str) -> Result<bool, String> {
    let subkey = strip_hkcu(key_path)?;
    let path = wide(subkey);
    let mut key = HKEY::default();
    // SAFETY: `path` is a valid NUL-terminated UTF-16 string and `key` is a valid handle slot.
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            KEY_SET_VALUE,
            &raw mut key,
        )
    };
    if open == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if open != ERROR_SUCCESS {
        return Err(format!(
            "The key {key_path} could not be opened for removal."
        ));
    }
    close(key);
    // SAFETY: `path` is a valid NUL-terminated UTF-16 subkey path under `HKEY_CURRENT_USER`.
    let delete = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(path.as_ptr())) };
    if delete == ERROR_SUCCESS || delete == ERROR_FILE_NOT_FOUND {
        Ok(delete == ERROR_SUCCESS)
    } else {
        Err(format!("The key {key_path} could not be removed."))
    }
}
