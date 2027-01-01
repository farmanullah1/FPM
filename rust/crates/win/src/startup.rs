// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only registry helpers for the Startup page (card V10-R3-02).
//!
//! Enumerates string values under a Run key and reads or writes the 12-byte `StartupApproved`
//! blob. `registry_set_binary` is used only for the Startup page enable/disable toggle.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WOW64_32KEY,
    REG_BINARY, REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW,
};

use crate::error::WinError;
use crate::reg::RegHive;

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: `Key` only holds a handle returned by RegOpenKeyExW that has not been closed.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Registry view used when reading a key (card V10-R3-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegView {
    /// The default view for the process (64-bit on a 64-bit build).
    Default,
    /// The 32-bit (`WOW6432Node`) view, used for 32-bit Uninstall entries.
    Wow6432,
}

fn open(hive: RegHive, subkey: &str) -> Result<Option<Key>, WinError> {
    open_in(hive, RegView::Default, subkey)
}

fn open_in(hive: RegHive, view: RegView, subkey: &str) -> Result<Option<Key>, WinError> {
    let root = match hive {
        RegHive::CurrentUser => HKEY_CURRENT_USER,
        RegHive::LocalMachine => HKEY_LOCAL_MACHINE,
        _ => return Err(WinError::InvalidData),
    };
    let access = match view {
        RegView::Default => KEY_READ,
        RegView::Wow6432 => KEY_READ | KEY_WOW64_32KEY,
    };
    let path = wide(subkey);
    let mut handle = HKEY::default();
    // SAFETY: `path` is a NUL-terminated UTF-16 string and `handle` is a valid writable out slot.
    let status = unsafe {
        RegOpenKeyExW(
            root,
            windows::core::PCWSTR(path.as_ptr()),
            None,
            access,
            &raw mut handle,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(WinError::Os(status.0));
    }
    Ok(Some(Key(handle)))
}

fn query_value(key: &Key, name: &str) -> Result<Option<(REG_VALUE_TYPE, Vec<u8>)>, WinError> {
    let name_wide = wide(name);
    let mut kind = REG_VALUE_TYPE::default();
    let mut size = 0_u32;
    // SAFETY: first call asks for the type and byte size only; data pointer is null and size is a
    // valid writable u32.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            windows::core::PCWSTR(name_wide.as_ptr()),
            None,
            Some(&raw mut kind),
            None,
            Some(&raw mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(WinError::Os(status.0));
    }
    let mut data = vec![0_u8; usize::try_from(size).map_err(|_| WinError::InvalidData)?];
    // SAFETY: `data` has `size` bytes and `size` is a valid in/out length.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            windows::core::PCWSTR(name_wide.as_ptr()),
            None,
            Some(&raw mut kind),
            Some(data.as_mut_ptr()),
            Some(&raw mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(WinError::Os(status.0));
    }
    data.truncate(usize::try_from(size).map_err(|_| WinError::InvalidData)?);
    Ok(Some((kind, data)))
}

fn decode_wide(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index + 1 < bytes.len() {
        units.push(u16::from_le_bytes([bytes[index], bytes[index + 1]]));
        index += 2;
    }
    let end = units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

/// Reads one string value; a missing key or value is `Ok(None)`.
///
/// # Errors
///
/// Returns [`WinError`] when the key cannot be opened, the read fails, or the value has another
/// type.
pub fn registry_string(
    hive: RegHive,
    subkey: &str,
    name: &str,
) -> Result<Option<String>, WinError> {
    registry_string_in(hive, RegView::Default, subkey, name)
}

/// Reads one string value in the chosen view; a missing key or value is `Ok(None)`.
///
/// # Errors
///
/// Returns [`WinError`] when the key cannot be opened, the read fails, or the value has another
/// type.
pub fn registry_string_in(
    hive: RegHive,
    view: RegView,
    subkey: &str,
    name: &str,
) -> Result<Option<String>, WinError> {
    let Some(key) = open_in(hive, view, subkey)? else {
        return Ok(None);
    };
    let Some((kind, data)) = query_value(&key, name)? else {
        return Ok(None);
    };
    if kind != REG_SZ && kind != REG_EXPAND_SZ {
        return Err(WinError::WrongValueType);
    }
    Ok(Some(decode_wide(&data)))
}

/// Lists the non-empty string values under a key, in Windows enumeration order. A missing key is
/// an empty list.
///
/// # Errors
///
/// Returns [`WinError`] when the key cannot be enumerated.
pub fn registry_string_values(
    hive: RegHive,
    subkey: &str,
) -> Result<Vec<(String, String)>, WinError> {
    let Some(key) = open(hive, subkey)? else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    let mut index = 0_u32;
    loop {
        let mut buffer = vec![0_u16; 16_384];
        let mut length = u32::try_from(buffer.len()).map_err(|_| WinError::InvalidData)?;
        // SAFETY: `buffer` and `length` are valid for the call; the API writes the name and length.
        let status = unsafe {
            RegEnumValueW(
                key.0,
                index,
                Some(windows::core::PWSTR(buffer.as_mut_ptr())),
                &raw mut length,
                None,
                None,
                None,
                None,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            return Err(WinError::Os(status.0));
        }
        let name = String::from_utf16_lossy(&buffer[..usize::try_from(length).unwrap_or(0)]);
        if !name.trim().is_empty() {
            names.push(name);
        }
        index += 1;
    }
    let mut values = Vec::new();
    for name in names {
        match query_value(&key, &name)? {
            Some((kind, data)) if kind == REG_SZ || kind == REG_EXPAND_SZ => {
                let text = decode_wide(&data);
                if !text.trim().is_empty() {
                    values.push((name, text));
                }
            }
            _ => {}
        }
    }
    Ok(values)
}

/// Reads the first byte of a `REG_BINARY` value, or `None` when the key or value is missing or
/// has another type (matching the C# `GetValue(...) is byte[]` fallback to enabled).
///
/// # Errors
///
/// Returns [`WinError`] when the key cannot be opened or the read fails.
pub fn registry_binary_first_byte(
    hive: RegHive,
    subkey: &str,
    name: &str,
) -> Result<Option<u8>, WinError> {
    let Some(key) = open(hive, subkey)? else {
        return Ok(None);
    };
    let Some((kind, data)) = query_value(&key, name)? else {
        return Ok(None);
    };
    if kind != REG_BINARY {
        return Ok(None);
    }
    Ok(data.first().copied())
}

/// Lists the immediate subkey names under a registry key in Windows enumeration order.
/// A missing key returns an empty list.
///
/// # Errors
///
/// Returns [`WinError`] when the key exists but cannot be enumerated.
pub fn registry_subkeys(hive: RegHive, subkey: &str) -> Result<Vec<String>, WinError> {
    registry_subkeys_in(hive, RegView::Default, subkey)
}

/// Lists the immediate subkey names under a key in the chosen view; a missing key is empty.
///
/// # Errors
///
/// Returns [`WinError`] when the key exists but cannot be enumerated.
pub fn registry_subkeys_in(
    hive: RegHive,
    view: RegView,
    subkey: &str,
) -> Result<Vec<String>, WinError> {
    let Some(key) = open_in(hive, view, subkey)? else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    let mut index = 0_u32;
    loop {
        let mut buffer = vec![0_u16; 512];
        let mut length = u32::try_from(buffer.len()).map_err(|_| WinError::InvalidData)?;
        // SAFETY: `buffer` and `length` are valid for the call; Windows writes the subkey name.
        let status = unsafe {
            RegEnumKeyExW(
                key.0,
                index,
                Some(windows::core::PWSTR(buffer.as_mut_ptr())),
                &raw mut length,
                None,
                None,
                None,
                None,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            return Err(WinError::Os(status.0));
        }
        names.push(String::from_utf16_lossy(
            &buffer[..usize::try_from(length).unwrap_or(0)],
        ));
        index += 1;
    }
    Ok(names)
}

/// Reads a `REG_DWORD` value; a missing key or value is `Ok(None)`.
///
/// # Errors
///
/// Returns [`WinError::WrongValueType`] when the value has another type, or another
/// [`WinError`] when the read fails.
pub fn registry_dword(hive: RegHive, subkey: &str, name: &str) -> Result<Option<u32>, WinError> {
    registry_dword_in(hive, RegView::Default, subkey, name)
}

/// Reads a `REG_DWORD` value in the chosen view; a missing key or value is `Ok(None)`.
///
/// # Errors
///
/// Returns [`WinError::WrongValueType`] when the value has another type, or another
/// [`WinError`] when the read fails.
pub fn registry_dword_in(
    hive: RegHive,
    view: RegView,
    subkey: &str,
    name: &str,
) -> Result<Option<u32>, WinError> {
    let Some(key) = open_in(hive, view, subkey)? else {
        return Ok(None);
    };
    let Some((kind, data)) = query_value(&key, name)? else {
        return Ok(None);
    };
    if kind != REG_DWORD {
        return Err(WinError::WrongValueType);
    }
    if data.len() < 4 {
        return Err(WinError::InvalidData);
    }
    Ok(Some(u32::from_le_bytes([
        data[0], data[1], data[2], data[3],
    ])))
}

/// True when `subkey` exists under `hive` (`RegistryKey.OpenSubKey` non-null check).
///
/// # Errors
///
/// Returns [`WinError`] when the key cannot be opened.
pub fn registry_key_exists(hive: RegHive, subkey: &str) -> Result<bool, WinError> {
    Ok(open(hive, subkey)?.is_some())
}

/// True when a `REG_MULTI_SZ` value exists and holds at least one non-empty string
/// (`PendingFileRenameOperations` check in `WindowsUpdateStatusService`).
///
/// # Errors
///
/// Returns [`WinError`] when the key or value cannot be read.
pub fn registry_multi_string_present(
    hive: RegHive,
    subkey: &str,
    name: &str,
) -> Result<bool, WinError> {
    let Some(key) = open(hive, subkey)? else {
        return Ok(false);
    };
    let Some((kind, data)) = query_value(&key, name)? else {
        return Ok(false);
    };
    if kind != REG_MULTI_SZ {
        return Ok(false);
    }
    Ok(!decode_wide(&data).is_empty())
}

/// Writes a binary registry value under `hive\subkey`, creating the key when needed.
///
/// # Errors
///
/// Returns [`WinError::Os`] with the Windows code (for example 5 for access denied).
pub fn registry_set_binary(
    hive: RegHive,
    subkey: &str,
    name: &str,
    data: &[u8],
) -> Result<(), WinError> {
    let root = match hive {
        RegHive::CurrentUser => HKEY_CURRENT_USER,
        RegHive::LocalMachine => HKEY_LOCAL_MACHINE,
        _ => return Err(WinError::InvalidData),
    };
    let path = wide(subkey);
    let mut handle = HKEY::default();
    // SAFETY: `path` is a NUL-terminated UTF-16 string, `handle` is a valid writable out slot,
    // and the optional class/disposition pointers are null. The opened key is closed below.
    let status = unsafe {
        RegCreateKeyExW(
            root,
            windows::core::PCWSTR(path.as_ptr()),
            None,
            windows::core::PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &raw mut handle,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(WinError::Os(status.0));
    }
    let key = Key(handle);
    let name_wide = wide(name);
    // SAFETY: `key.0` is a live registry key, `name_wide` is NUL-terminated UTF-16, and `data`
    // is a valid slice whose byte length is taken by the call.
    let write = unsafe {
        RegSetValueExW(
            key.0,
            windows::core::PCWSTR(name_wide.as_ptr()),
            None,
            REG_BINARY,
            Some(data),
        )
    };
    if write != ERROR_SUCCESS {
        return Err(WinError::Os(write.0));
    }
    Ok(())
}
