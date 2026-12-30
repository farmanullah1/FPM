// SPDX-License-Identifier: GPL-3.0-or-later
//! Process-token privilege helper used by the elevated helper's pipe endpoint.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows::Win32::Foundation::{CloseHandle, ERROR_NOT_ALL_ASSIGNED, GetLastError, HANDLE, LUID};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::PCWSTR;

use crate::error::WinError;

/// Enables a named privilege on the current process token (for example `SeSecurityPrivilege`).
///
/// # Errors
///
/// Returns [`WinError`] when the token cannot be opened or adjusted, or when the token does not
/// hold the privilege (`ERROR_NOT_ALL_ASSIGNED`).
pub(crate) fn enable_privilege(name: &str) -> Result<(), WinError> {
    let mut token = HANDLE::default();
    // SAFETY: GetCurrentProcess returns the current process pseudo-handle; the out-pointer is
    // valid and the returned token handle is owned by `_token_guard`.
    unsafe {
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &raw mut token,
        )
    }?;
    let _token_guard = TokenGuard(token);

    let wide: Vec<u16> = OsStr::new(name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut luid = LUID::default();
    // SAFETY: `wide` is a null-terminated UTF-16 privilege name; `luid` is a valid out-pointer.
    unsafe { LookupPrivilegeValueW(PCWSTR::null(), PCWSTR(wide.as_ptr()), &raw mut luid) }?;

    let state = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Luid: luid,
            Attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    // SAFETY: `token` is a live token handle with TOKEN_ADJUST_PRIVILEGES; `state` is a valid
    // TOKEN_PRIVILEGES for the duration of the call.
    unsafe { AdjustTokenPrivileges(token, false, Some(&raw const state), 0, None, None) }?;
    // SAFETY: GetLastError reads the calling thread's last-error value and needs no arguments.
    let last = unsafe { GetLastError() };
    if last == ERROR_NOT_ALL_ASSIGNED {
        return Err(WinError::Os(ERROR_NOT_ALL_ASSIGNED.0));
    }
    Ok(())
}

struct TokenGuard(HANDLE);

impl Drop for TokenGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the guard owns a token handle returned by OpenProcessToken.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}
