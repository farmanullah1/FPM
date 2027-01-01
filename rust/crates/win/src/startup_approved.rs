// SPDX-License-Identifier: GPL-3.0-or-later
//! Writer for the 12-byte `StartupApproved` registry blob used by the Startup page toggle.

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_BINARY,
    REG_OPTION_NON_VOLATILE, RegCloseKey, RegCreateKeyExW, RegSetValueExW,
};
use windows::core::PCWSTR;

use crate::error::WinError;
use crate::reg::RegHive;

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: `Key` only holds a handle returned by RegCreateKeyExW that is still open.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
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
    // SAFETY: `path` is NUL-terminated UTF-16, `handle` is a valid writable out slot, and the
    // optional class/disposition pointers are null. The opened key is closed by `Key`.
    let status = unsafe {
        RegCreateKeyExW(
            root,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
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
            PCWSTR(name_wide.as_ptr()),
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
