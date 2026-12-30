// SPDX-License-Identifier: GPL-3.0-or-later
//! A named pipe with a protected, user-only DACL.
//!
//! The C# helper creates its pipe with SDDL `D:P(A;;FA;;;<user SID>)S:(ML;;NW;;;ME)`; the
//! downloads sidecar used the process-default DACL because the workspace forbade `unsafe`
//! (`docs/dev/DOWNLOADS_IPC.md`, deviation 2026-12-13). This wrapper builds the protected DACL
//! `D:P(A;;FA;;;<current user SID>)` with no inherited ACEs and grants full control only to the
//! signed-in user. It also rejects remote clients.

use std::ffi::OsStr;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::{
    CloseHandle, ERROR_PIPE_CONNECTED, GetLastError, HANDLE, HLOCAL, LocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    TokenUser,
};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::{PCWSTR, PWSTR};

use crate::error::WinError;

/// The listening end of a named pipe with a protected, user-only DACL.
///
/// One instance exists at a time (`first_pipe_instance` claims the name and rejects a second
/// process). [`UserOnlyPipe::accept`] connects the client and hands back the connection.
#[derive(Debug)]
pub struct UserOnlyPipe {
    name: String,
    current: Option<OwnedHandle>,
}

impl UserOnlyPipe {
    /// Creates the first (and only) instance of `name` with a protected DACL for the signed-in
    /// user.
    ///
    /// `name` must be a full pipe path such as `\\.\pipe\fpm-helper`.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::InvalidPipeName`] when `name` is not a local pipe path, and
    /// [`WinError::Os`] or [`WinError::Windows`] when the user SID, security descriptor or pipe
    /// cannot be created — including when another process already owns the pipe name.
    pub fn bind(name: &str) -> Result<Self, WinError> {
        if !name.starts_with(r"\\.\pipe\") || name.len() <= r"\\.\pipe\".len() {
            return Err(WinError::InvalidPipeName);
        }

        // The medium integrity label lets the user's unelevated app write to the elevated
        // helper's pipe. Setting a mandatory label needs SeSecurityPrivilege, which an elevated
        // administrator holds; when the token does not hold it (for example an unelevated test),
        // the protected DACL still restricts the pipe to the signed-in user.
        let has_label = crate::privilege::enable_privilege("SeSecurityPrivilege").is_ok();
        let descriptor = user_only_security_descriptor(has_label)?;
        let _descriptor_guard = LocalAllocGuard(descriptor);

        let wide: Vec<u16> = OsStr::new(name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let attributes = SECURITY_ATTRIBUTES {
            nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>())
                .map_err(|_| WinError::InvalidData)?,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: windows::Win32::Foundation::FALSE,
        };

        // SAFETY: `wide` is a null-terminated UTF-16 pipe name; `attributes` points at a valid
        // security descriptor held alive by `_descriptor_guard` for the duration of the call.
        // CreateNamedPipeW copies the descriptor into the new pipe object.
        let raw = unsafe {
            CreateNamedPipeW(
                PCWSTR(wide.as_ptr()),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                4096,
                4096,
                0,
                Some(&raw const attributes),
            )
        };

        if raw.is_invalid() {
            // SAFETY: GetLastError reads the calling thread's last-error value and needs no
            // pointer arguments.
            return Err(WinError::from(unsafe { GetLastError() }));
        }

        // SAFETY: `raw` is a valid, owned pipe handle returned by CreateNamedPipeW; ownership is
        // moved into OwnedHandle so it is closed exactly once on drop.
        let owned = unsafe { OwnedHandle::from_raw_handle(raw.0) };

        Ok(Self {
            name: name.to_owned(),
            current: Some(owned),
        })
    }

    /// The full pipe path.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Waits for a client and returns the connected pipe.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::NoListeningInstance`] when the current instance was already accepted,
    /// and [`WinError::Os`] / [`WinError::Windows`] when the wait fails.
    pub fn accept(&mut self) -> Result<UserOnlyPipeConnection, WinError> {
        let handle = self.current.take().ok_or(WinError::NoListeningInstance)?;
        let raw = HANDLE(handle.as_raw_handle());

        // SAFETY: `raw` is a live server handle owned by `handle`; a null OVERLAPPED requests
        // synchronous connection. ERROR_PIPE_CONNECTED means the client connected before this
        // call and is a successful accept.
        match unsafe { ConnectNamedPipe(raw, None) } {
            Ok(()) => {}
            Err(error) if is_win32_code(&error, ERROR_PIPE_CONNECTED.0) => {}
            Err(error) => return Err(WinError::from(error)),
        }

        Ok(UserOnlyPipeConnection { handle })
    }
}

/// A connected user-only pipe.
#[derive(Debug)]
pub struct UserOnlyPipeConnection {
    handle: OwnedHandle,
}

impl UserOnlyPipeConnection {
    /// Reads up to `buffer.len()` bytes from the pipe.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::Os`] when the pipe cannot be read.
    pub fn read(&self, buffer: &mut [u8]) -> Result<usize, WinError> {
        let mut read = 0_u32;
        // SAFETY: `self.handle` is a live pipe handle; `buffer` is valid for writes of its
        // length, and `read` is a valid out-pointer.
        unsafe {
            ReadFile(
                HANDLE(self.handle.as_raw_handle()),
                Some(buffer),
                Some(&raw mut read),
                None,
            )
        }?;
        usize::try_from(read).map_err(|_| WinError::InvalidData)
    }

    /// Writes `data` to the pipe.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::Os`] when the pipe cannot be written.
    pub fn write(&self, data: &[u8]) -> Result<usize, WinError> {
        let mut written = 0_u32;
        // SAFETY: `self.handle` is a live pipe handle; `data` is valid for reads of its length,
        // and `written` is a valid out-pointer.
        unsafe {
            WriteFile(
                HANDLE(self.handle.as_raw_handle()),
                Some(data),
                Some(&raw mut written),
                None,
            )
        }?;
        usize::try_from(written).map_err(|_| WinError::InvalidData)
    }

    /// Returns the process id of the client connected to this pipe instance.
    ///
    /// # Errors
    ///
    /// Returns [`WinError`] when Windows cannot resolve the client process id.
    pub fn client_process_id(&self) -> Result<u32, WinError> {
        let mut process_id = 0_u32;
        // SAFETY: `self.handle` is a live connected pipe handle and `process_id` is a valid
        // out-pointer.
        unsafe {
            windows::Win32::System::Pipes::GetNamedPipeClientProcessId(
                HANDLE(self.handle.as_raw_handle()),
                &raw mut process_id,
            )
        }?;
        Ok(process_id)
    }
}

fn user_only_security_descriptor(has_label: bool) -> Result<PSECURITY_DESCRIPTOR, WinError> {
    let sid = current_user_sid()?;
    let sddl = if has_label {
        format!("D:P(A;;FA;;;{sid})S:(ML;;NW;;;ME)")
    } else {
        format!("D:P(A;;FA;;;{sid})")
    };
    let wide: Vec<u16> = OsStr::new(&sddl)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut descriptor = PSECURITY_DESCRIPTOR(std::ptr::null_mut());

    // SAFETY: `wide` is a null-terminated UTF-16 SDDL string; the API writes an allocated
    // security descriptor into `descriptor` on success.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide.as_ptr()),
            SDDL_REVISION_1,
            &raw mut descriptor,
            None,
        )
    }?;

    Ok(descriptor)
}

/// Returns the signed-in user's SID as text.
///
/// # Errors
///
/// Returns [`WinError`] when the process token cannot be opened or the SID string cannot be read.
pub fn current_user_sid() -> Result<String, WinError> {
    let mut token = HANDLE::default();
    // SAFETY: GetCurrentProcess returns the current process pseudo-handle (no close needed);
    // OpenProcessToken writes an owned token handle on success.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) }?;
    let _token_guard = TokenGuard(token);

    let mut needed = 0_u32;
    // SAFETY: a null buffer asks for the required byte size; failure with
    // ERROR_INSUFFICIENT_BUFFER is expected and `needed` receives the size.
    let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &raw mut needed) };
    if needed == 0 {
        // SAFETY: GetLastError needs no pointer arguments.
        return Err(WinError::from(unsafe { GetLastError() }));
    }

    let bytes = usize::try_from(needed).map_err(|_| WinError::InvalidData)?;
    let words = bytes.div_ceil(size_of::<usize>());
    let mut buffer = vec![0_usize; words];

    // SAFETY: `buffer` has at least `needed` bytes and usize alignment; TokenUser writes a
    // TOKEN_USER followed by its SID into the buffer.
    unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            needed,
            &raw mut needed,
        )
    }?;

    // SAFETY: the successful TokenUser call initialised a TOKEN_USER at the start of `buffer`
    // whose SID pointer points inside the same still-alive buffer.
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };

    let mut sid_string = PWSTR::null();
    // SAFETY: `sid` is a valid SID pointer inside `buffer`; the API allocates the string with
    // LocalAlloc and writes its pointer to `sid_string`.
    unsafe { ConvertSidToStringSidW(sid, &raw mut sid_string) }?;
    let _sid_guard = LocalAllocStringGuard(sid_string);

    // SAFETY: ConvertSidToStringSidW returned a valid null-terminated UTF-16 string.
    unsafe { sid_string.to_string() }.map_err(|_| WinError::InvalidData)
}

fn is_win32_code(error: &windows::core::Error, code: u32) -> bool {
    i32::try_from(code).is_ok_and(|expected| error.code().0 & 0xFFFF == expected)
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

struct LocalAllocGuard(PSECURITY_DESCRIPTOR);

impl Drop for LocalAllocGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the security descriptor was allocated by
            // ConvertStringSecurityDescriptorToSecurityDescriptorW with LocalAlloc.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(self.0.0)));
            }
        }
    }
}

struct LocalAllocStringGuard(PWSTR);

impl Drop for LocalAllocStringGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the string was allocated by ConvertSidToStringSidW with LocalAlloc.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(self.0.0.cast())));
            }
        }
    }
}
