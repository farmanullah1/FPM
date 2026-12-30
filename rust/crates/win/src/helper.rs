// SPDX-License-Identifier: GPL-3.0-or-later
//! Client-process lookup for the elevated helper's image check.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

use crate::error::WinError;

/// Returns the full image path of the process with `process_id`.
///
/// # Errors
///
/// Returns [`WinError`] when the process cannot be opened or its image path cannot be read.
pub fn process_image_path(process_id: u32) -> Result<String, WinError> {
    // SAFETY: OpenProcess with query-limited access and no inheritance is a plain call; the
    // returned handle is moved into `owned` so it is closed exactly once.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) }?;
    // SAFETY: `handle` is a valid owned process handle from OpenProcess.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());

    let mut buffer = vec![0_u16; 32_768];
    let mut length = u32::try_from(buffer.len()).map_err(|_| WinError::InvalidData)?;
    // SAFETY: `raw` is a live process handle with query access; `buffer` is writable for
    // `length` UTF-16 code units and `length` is a valid in/out size pointer.
    unsafe {
        QueryFullProcessImageNameW(
            raw,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buffer.as_mut_ptr()),
            &raw mut length,
        )
    }?;
    let count = usize::try_from(length).map_err(|_| WinError::InvalidData)?;
    String::from_utf16(&buffer[..count]).map_err(|_| WinError::InvalidData)
}
