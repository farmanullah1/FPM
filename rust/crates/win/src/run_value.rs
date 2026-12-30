// SPDX-License-Identifier: GPL-3.0-or-later
//! Per-user Run value helpers for Audio Guard's opt-in sign-in entry (card V10-R4-03).
//!
//! Only the signed-in user's `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` key is
//! touched, and only when Audio Guard's own `FPM-AudioGuard` value is synced by its trait store.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::core::PCWSTR;

use crate::reg::RegHive;
use crate::startup::registry_string;

/// `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
pub const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn close(key: HKEY) {
    // SAFETY: `key` was returned open by this module and is not used after this call.
    let _ = unsafe { RegCloseKey(key) };
}

/// Reads a string Run value; absent or unreadable values return `None`.
#[must_use]
pub fn run_value_get(name: &str) -> Option<String> {
    registry_string(RegHive::CurrentUser, RUN_KEY_PATH, name)
        .ok()
        .flatten()
}

/// Writes a string Run value under HKCU; returns true only on success.
#[must_use]
pub fn run_value_set(name: &str, value: &str) -> bool {
    let path = wide(RUN_KEY_PATH);
    let mut key = HKEY::default();
    // SAFETY: `path` is a valid NUL-terminated UTF-16 string; `key` is a valid writable handle
    // slot and the optional class/disposition arguments are null. The opened key is closed below.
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
        return false;
    }
    let name_wide = wide(name);
    let value_wide = wide(value);
    let bytes = value_wide.len() * std::mem::size_of::<u16>();
    // SAFETY: `value_wide` owns `bytes` initialized bytes of UTF-16 data and lives for the call.
    let data = unsafe { std::slice::from_raw_parts(value_wide.as_ptr().cast::<u8>(), bytes) };
    // SAFETY: `key` is an open HKCU key and `name_wide` is a valid NUL-terminated UTF-16 name.
    let write =
        unsafe { RegSetValueExW(key, PCWSTR(name_wide.as_ptr()), None, REG_SZ, Some(data)) };
    close(key);
    write == ERROR_SUCCESS
}

/// Deletes a Run value under HKCU; a missing key or value counts as success, matching C#.
#[must_use]
pub fn run_value_delete(name: &str) -> bool {
    let path = wide(RUN_KEY_PATH);
    let mut key = HKEY::default();
    // SAFETY: `path` is a valid NUL-terminated UTF-16 string and `key` is a writable handle slot.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            None,
            KEY_SET_VALUE,
            &raw mut key,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return true;
    }
    if status != ERROR_SUCCESS {
        return false;
    }
    let name_wide = wide(name);
    // SAFETY: `key` is an open HKCU key and `name_wide` is a valid NUL-terminated UTF-16 name.
    let delete = unsafe { RegDeleteValueW(key, PCWSTR(name_wide.as_ptr())) };
    close(key);
    delete == ERROR_SUCCESS || delete == ERROR_FILE_NOT_FOUND
}
