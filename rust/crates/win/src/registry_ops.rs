// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed registry read/write and hive load helpers for the elevated debloat helper (V10-R4-05).
//!
//! Only the elevated helper calls the write and hive functions; the client-side pages stay
//! read-only. Tests exercise the pure `fpm-debloat-win` logic with a fake backend and never call
//! these functions.

use std::mem::size_of;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, HKEY_USERS, KEY_CREATE_SUB_KEY, KEY_READ,
    KEY_SET_VALUE, REG_BINARY, REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_OPTION_NON_VOLATILE,
    REG_QWORD, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegLoadKeyW,
    RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::Win32::System::SystemInformation::{GetVersionExW, OSVERSIONINFOW};
use windows::core::PCWSTR;

use crate::error::WinError;
use crate::reg::RegHive;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegUnLoadKeyW(hkey: HKEY, lpsubkey: PCWSTR) -> WIN32_ERROR;
}

/// Typed registry data for the helper adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryData {
    /// 32-bit number (`REG_DWORD`).
    DWord(u32),
    /// 64-bit number (`REG_QWORD`).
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

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: `Key` only holds an open handle returned by RegOpenKeyExW/RegCreateKeyExW.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn root_handle(hive: RegHive) -> Result<HKEY, WinError> {
    match hive {
        RegHive::CurrentUser => Ok(HKEY_CURRENT_USER),
        RegHive::LocalMachine => Ok(HKEY_LOCAL_MACHINE),
        RegHive::Users => Ok(HKEY_USERS),
        RegHive::ClassesRoot => Err(WinError::InvalidData),
    }
}

fn open(
    hive: RegHive,
    subkey: &str,
    access: windows::Win32::System::Registry::REG_SAM_FLAGS,
) -> Result<Option<Key>, WinError> {
    let root = root_handle(hive)?;
    let path = wide(subkey);
    let mut handle = HKEY::default();
    // SAFETY: `path` is NUL-terminated UTF-16 and `handle` is a valid writable out slot.
    let status =
        unsafe { RegOpenKeyExW(root, PCWSTR(path.as_ptr()), None, access, &raw mut handle) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(WinError::Os(status.0));
    }
    Ok(Some(Key(handle)))
}

fn query_raw(key: &Key, name: &str) -> Result<Option<(REG_VALUE_TYPE, Vec<u8>)>, WinError> {
    let name_wide = wide(name);
    let mut kind = REG_VALUE_TYPE::default();
    let mut size = 0_u32;
    // SAFETY: first call asks for type and byte size only; data pointer is null and size is valid.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name_wide.as_ptr()),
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
            PCWSTR(name_wide.as_ptr()),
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

fn decode_units(data: &[u8]) -> Vec<u16> {
    let (chunks, _) = data.as_chunks::<2>();
    chunks
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect()
}

fn decode_string(data: &[u8]) -> String {
    let units = decode_units(data);
    let end = units
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

fn decode_multi_string(data: &[u8]) -> Vec<String> {
    let mut units = decode_units(data);
    while units.last() == Some(&0) {
        units.pop();
    }
    if units.is_empty() {
        return Vec::new();
    }
    units
        .split(|unit| *unit == 0)
        .map(String::from_utf16_lossy)
        .collect()
}

/// Reads one typed registry value; a missing key or value returns `Ok(None)`.
///
/// # Errors
///
/// Returns [`WinError::WrongValueType`] for unsupported registry types or another [`WinError`]
/// when the read fails.
pub fn read_value(
    hive: RegHive,
    subkey: &str,
    name: &str,
) -> Result<Option<RegistryData>, WinError> {
    let Some(key) = open(hive, subkey, KEY_READ)? else {
        return Ok(None);
    };
    let Some((kind, data)) = query_raw(&key, name)? else {
        return Ok(None);
    };
    let value = match kind {
        REG_DWORD => {
            if data.len() < 4 {
                return Err(WinError::InvalidData);
            }
            RegistryData::DWord(u32::from_le_bytes([data[0], data[1], data[2], data[3]]))
        }
        REG_QWORD => {
            if data.len() < 8 {
                return Err(WinError::InvalidData);
            }
            let mut bytes = [0_u8; 8];
            bytes.copy_from_slice(&data[..8]);
            RegistryData::QWord(u64::from_le_bytes(bytes))
        }
        REG_SZ => RegistryData::String(decode_string(&data)),
        REG_EXPAND_SZ => RegistryData::ExpandString(decode_string(&data)),
        REG_MULTI_SZ => RegistryData::MultiString(decode_multi_string(&data)),
        REG_BINARY => RegistryData::Binary(data),
        _ => return Err(WinError::WrongValueType),
    };
    Ok(Some(value))
}

fn encode_wide(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn encode_multi(items: &[String]) -> Vec<u8> {
    let mut units = Vec::new();
    for item in items {
        units.extend(item.encode_utf16());
        units.push(0);
    }
    if items.is_empty() {
        units.push(0);
    }
    units.push(0);
    units.into_iter().flat_map(u16::to_le_bytes).collect()
}

fn bytes_for(data: &RegistryData) -> (REG_VALUE_TYPE, Vec<u8>) {
    match data {
        RegistryData::DWord(number) => (REG_DWORD, number.to_le_bytes().to_vec()),
        RegistryData::QWord(number) => (REG_QWORD, number.to_le_bytes().to_vec()),
        RegistryData::String(text) => (REG_SZ, encode_wide(text)),
        RegistryData::ExpandString(text) => (REG_EXPAND_SZ, encode_wide(text)),
        RegistryData::MultiString(items) => (REG_MULTI_SZ, encode_multi(items)),
        RegistryData::Binary(bytes) => (REG_BINARY, bytes.clone()),
    }
}

/// Creates the key path as needed and writes one typed registry value.
///
/// # Errors
///
/// Returns [`WinError`] when the key or value cannot be written.
pub fn write_value(
    hive: RegHive,
    subkey: &str,
    name: &str,
    data: &RegistryData,
) -> Result<(), WinError> {
    let root = root_handle(hive)?;
    let path = wide(subkey);
    let mut handle = HKEY::default();
    // SAFETY: `path` is NUL-terminated UTF-16; `handle` is a valid writable out slot; optional
    // arguments are null and the returned handle is owned by `Key`.
    let status = unsafe {
        RegCreateKeyExW(
            root,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE | KEY_CREATE_SUB_KEY,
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
    let (kind, bytes) = bytes_for(data);
    let slice: Option<&[u8]> = if bytes.is_empty() {
        None
    } else {
        Some(bytes.as_slice())
    };
    // SAFETY: `key` is an open key; `name_wide` is NUL-terminated UTF-16; `slice` owns valid
    // initialized bytes for the duration of the call.
    let status = unsafe { RegSetValueExW(key.0, PCWSTR(name_wide.as_ptr()), None, kind, slice) };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(WinError::Os(status.0))
    }
}

/// Deletes one registry value; a missing key or value succeeds.
///
/// # Errors
///
/// Returns [`WinError`] when the delete fails for another reason.
pub fn delete_value(hive: RegHive, subkey: &str, name: &str) -> Result<(), WinError> {
    let Some(key) = open(hive, subkey, KEY_SET_VALUE)? else {
        return Ok(());
    };
    let name_wide = wide(name);
    // SAFETY: `key` is open and `name_wide` is NUL-terminated UTF-16.
    let status = unsafe { RegDeleteValueW(key.0, PCWSTR(name_wide.as_ptr())) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(WinError::Os(status.0))
    }
}

/// True when `subkey` exists under `hive`.
///
/// # Errors
///
/// Returns [`WinError`] when opening fails for a reason other than absence.
pub fn key_exists(hive: RegHive, subkey: &str) -> Result<bool, WinError> {
    Ok(open(hive, subkey, KEY_READ)?.is_some())
}

/// Loads a hive file under `HKEY_USERS\<mount_key>`.
///
/// # Errors
///
/// Returns [`WinError`] when Windows refuses the load.
pub fn load_hive(mount_key: &str, hive_file: &str) -> Result<(), WinError> {
    let mount = wide(mount_key);
    let file = wide(hive_file);
    // SAFETY: both strings are NUL-terminated UTF-16 and live for the call.
    let status = unsafe { RegLoadKeyW(HKEY_USERS, PCWSTR(mount.as_ptr()), PCWSTR(file.as_ptr())) };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(WinError::Os(status.0))
    }
}

/// Unloads a hive under `HKEY_USERS`, retrying briefly while scanners release the file.
///
/// # Errors
///
/// Returns [`WinError::Os`] after ten failed attempts.
pub fn unload_hive(mount_key: &str) -> Result<(), WinError> {
    let mount = wide(mount_key);
    let mut last = 0_u32;
    for _ in 0..10 {
        // SAFETY: `mount` is NUL-terminated UTF-16 and lives for the call.
        let status = unsafe { RegUnLoadKeyW(HKEY_USERS, PCWSTR(mount.as_ptr())) };
        last = status.0;
        if status == ERROR_SUCCESS {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    Err(WinError::Os(last))
}

/// Current Windows build number, or `None` when the API call fails.
#[must_use]
pub fn os_build_number() -> Option<u32> {
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: u32::try_from(size_of::<OSVERSIONINFOW>()).ok()?,
        ..OSVERSIONINFOW::default()
    };
    // SAFETY: `version` is initialized with its size and is a valid writable out structure.
    unsafe { GetVersionExW(&raw mut version) }.ok()?;
    Some(version.dwBuildNumber)
}
