// SPDX-License-Identifier: GPL-3.0-or-later
//! Elevated helper launch, named-pipe client and console attach wrappers (card V10-R4-06).
//!
//! The client launches the packaged helper with the `runas` verb, connects to the fresh
//! per-launch pipe the helper binds, and writes/reads bytes. Every `unsafe` call carries a
//! `// SAFETY:` comment; callers stay in safe Rust.

use std::fmt::Write as _;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY, GENERIC_READ, GENERIC_WRITE, HANDLE,
    WAIT_OBJECT_0,
};
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_MODE, OPEN_EXISTING, ReadFile, WriteFile,
};
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows::Win32::System::Pipes::{PIPE_READMODE_BYTE, SetNamedPipeHandleState};
use windows::Win32::System::Threading::{TerminateProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::PCWSTR;

use crate::error::WinError;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn win32_code(error: &windows::core::Error) -> u32 {
    error.code().0.cast_unsigned() & 0xFFFF
}

/// A launched elevated helper process that is waited for and terminated when finished.
#[derive(Debug)]
pub struct ElevatedProcess {
    handle: Option<OwnedHandle>,
}

impl ElevatedProcess {
    /// Waits up to `timeout_ms` for the helper to exit, then terminates it if still running.
    pub fn finish(&mut self, timeout_ms: u32) {
        let Some(handle) = self.handle.take() else {
            return;
        };
        let raw = HANDLE(handle.as_raw_handle());
        // SAFETY: `raw` is a live process handle; `timeout_ms` is a plain wait timeout in ms.
        let waited = unsafe { WaitForSingleObject(raw, timeout_ms) };
        if waited != WAIT_OBJECT_0 {
            // SAFETY: `raw` is still a live process handle; TerminateProcess is requested only
            // after our own timeout so no helper process is left running.
            let _ = unsafe { TerminateProcess(raw, 1) };
        }
        drop(handle);
    }
}

impl Drop for ElevatedProcess {
    fn drop(&mut self) {
        self.finish(3000);
    }
}

/// Launches `exe` elevated (`runas`) with quoted `arguments` and `working_dir`.
///
/// # Errors
///
/// Returns [`WinError::Os`] with code 1223 when the UAC prompt is declined, and another error
/// when Windows cannot start the process.
pub fn launch_elevated_process(
    exe: &Path,
    arguments: &str,
    working_dir: &Path,
) -> Result<ElevatedProcess, WinError> {
    let verb = wide("runas");
    let file: Vec<u16> = exe
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let parameters = wide(arguments);
    let directory: Vec<u16> = working_dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut info = SHELLEXECUTEINFOW {
        cbSize: u32::try_from(size_of::<SHELLEXECUTEINFOW>()).map_err(|_| WinError::InvalidData)?,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        lpDirectory: PCWSTR(directory.as_ptr()),
        nShow: SW_HIDE.0,
        ..SHELLEXECUTEINFOW::default()
    };
    // SAFETY: every PCWSTR points at a NUL-terminated UTF-16 buffer kept alive for this call,
    // and `info` is a valid writable SHELLEXECUTEINFOW with cbSize set.
    let result = unsafe { ShellExecuteExW(&raw mut info) };
    if let Err(error) = result {
        let code = win32_code(&error);
        if code == ERROR_CANCELLED.0 {
            return Err(WinError::Os(ERROR_CANCELLED.0));
        }
        return Err(WinError::from(error));
    }
    if info.hProcess.is_invalid() {
        return Err(WinError::NoProcess);
    }
    // SAFETY: ShellExecuteExW returned a live process handle in `info.hProcess`; it is moved
    // into `OwnedHandle` so it is closed exactly once.
    let owned = unsafe { OwnedHandle::from_raw_handle(info.hProcess.0) };
    Ok(ElevatedProcess {
        handle: Some(owned),
    })
}

/// A connected client end of an FPM helper named pipe.
#[derive(Debug)]
pub struct PipeClient {
    handle: OwnedHandle,
}

impl PipeClient {
    /// Connects to `full_name` (for example `\\.\pipe\FPM.Helper...`) within `timeout`.
    ///
    /// # Errors
    ///
    /// Returns [`WinError::InvalidPipeName`] when the path is not a local pipe name,
    /// [`WinError::Timeout`] when no server instance appears before the deadline, or the
    /// Windows error that refused the connection.
    pub fn connect(full_name: &str, timeout: Duration) -> Result<Self, WinError> {
        if !full_name.starts_with(r"\\.\pipe\") || full_name.len() <= r"\\.\pipe\".len() {
            return Err(WinError::InvalidPipeName);
        }
        let name = wide(full_name);
        let deadline = Instant::now() + timeout;
        let access = GENERIC_READ.0 | GENERIC_WRITE.0;
        loop {
            // SAFETY: `name` is a NUL-terminated UTF-16 pipe path; optional pointers are None
            // so Windows uses defaults (no security attributes, no template file).
            match unsafe {
                CreateFileW(
                    PCWSTR(name.as_ptr()),
                    access,
                    FILE_SHARE_MODE(0),
                    None,
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    None,
                )
            } {
                Ok(handle) => {
                    // SAFETY: `handle` is a live pipe handle from CreateFileW and is moved into
                    // `OwnedHandle` so it is closed exactly once.
                    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
                    let raw = HANDLE(owned.as_raw_handle());
                    let mode = PIPE_READMODE_BYTE;
                    // SAFETY: `raw` is a live pipe handle and `mode` is a valid byte read mode.
                    unsafe { SetNamedPipeHandleState(raw, Some(&raw const mode), None, None) }?;
                    return Ok(Self { handle: owned });
                }
                Err(error) => {
                    let code = win32_code(&error);
                    if code != ERROR_PIPE_BUSY.0 && code != ERROR_FILE_NOT_FOUND.0 {
                        return Err(WinError::Os(code));
                    }
                    if Instant::now() >= deadline {
                        return Err(WinError::Timeout);
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }

    /// Writes all bytes to the pipe.
    ///
    /// # Errors
    ///
    /// Returns [`WinError`] when a write fails or makes no progress.
    pub fn write_all(&self, data: &[u8]) -> Result<(), WinError> {
        let raw = HANDLE(self.handle.as_raw_handle());
        let mut offset = 0_usize;
        while offset < data.len() {
            let mut written = 0_u32;
            // SAFETY: `raw` is a live pipe handle; the remaining slice is valid for reads and
            // `written` is a valid out-pointer.
            unsafe { WriteFile(raw, Some(&data[offset..]), Some(&raw mut written), None) }?;
            let count = usize::try_from(written).map_err(|_| WinError::InvalidData)?;
            if count == 0 {
                return Err(WinError::InvalidData);
            }
            offset += count;
        }
        Ok(())
    }

    /// Reads up to one line (without the trailing `\n`) with `max_bytes` limit.
    ///
    /// Returns `Ok(None)` when the helper closes the pipe before sending any byte.
    ///
    /// # Errors
    ///
    /// Returns [`WinError`] when a read fails or the line exceeds `max_bytes`.
    pub fn read_line(&self, max_bytes: usize) -> Result<Option<Vec<u8>>, WinError> {
        let mut line = Vec::new();
        let mut buffer = [0_u8; 1024];
        loop {
            let mut read = 0_u32;
            // SAFETY: `self.handle` is a live pipe handle; `buffer` is valid for writes and
            // `read` is a valid out-pointer.
            unsafe {
                ReadFile(
                    HANDLE(self.handle.as_raw_handle()),
                    Some(&mut buffer),
                    Some(&raw mut read),
                    None,
                )
            }?;
            let count = usize::try_from(read).map_err(|_| WinError::InvalidData)?;
            if count == 0 {
                if line.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(line));
            }
            if let Some(index) = buffer[..count].iter().position(|byte| *byte == b'\n') {
                line.extend_from_slice(&buffer[..index]);
                if line.len() > max_bytes {
                    return Err(WinError::InvalidData);
                }
                return Ok(Some(line));
            }
            line.extend_from_slice(&buffer[..count]);
            if line.len() > max_bytes {
                return Err(WinError::InvalidData);
            }
        }
    }
}

/// Returns `byte_count` random bytes as lower-case hexadecimal text.
///
/// # Errors
///
/// Returns [`WinError::Os`] when Windows cannot generate random bytes.
pub fn random_hex(byte_count: usize) -> Result<String, WinError> {
    let mut bytes = vec![0_u8; byte_count];
    // SAFETY: `bytes` is a valid writable slice and the system-preferred RNG needs no handle.
    let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.0 < 0 {
        return Err(WinError::Os(status.0.cast_unsigned()));
    }
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    Ok(text)
}

/// Attaches to the parent console when the GUI build runs a CLI command.
pub fn attach_parent_console() {
    // SAFETY: AttachConsole reads no pointers; failure simply leaves the process without a
    // console, which the caller handles by still running the command.
    let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}
