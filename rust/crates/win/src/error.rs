// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed error for the Windows wrappers.

use std::fmt;

use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_CANCELLED, WIN32_ERROR};

/// Error returned by [`crate::UserOnlyPipe`], [`crate::RegKey`] and the wrappers built on them.
#[derive(Debug)]
#[non_exhaustive]
pub enum WinError {
    /// A Win32 call failed with this operating-system error code.
    Os(u32),
    /// A `windows` crate call failed.
    Windows(windows::core::Error),
    /// The pipe name does not start with `\\.\pipe\`.
    InvalidPipeName,
    /// The pipe server has no listening instance left to accept a client.
    NoListeningInstance,
    /// The registry value exists but has a different type than the requested read.
    WrongValueType,
    /// A size or string conversion could not be represented.
    InvalidData,
    /// The operation timed out before it completed.
    Timeout,
    /// Windows did not start an elevated process.
    NoProcess,
}

impl WinError {
    /// The raw Win32 error code, when the error came from an operating-system call.
    #[must_use]
    pub fn os_code(&self) -> Option<u32> {
        match self {
            Self::Os(code) => Some(*code),
            Self::Windows(error) => {
                let low = error.code().0 & 0xFFFF;
                u32::try_from(low).ok()
            }
            _ => None,
        }
    }

    /// True when the error is `ERROR_ACCESS_DENIED` (the pipe ACL refused the client).
    #[must_use]
    pub fn is_access_denied(&self) -> bool {
        self.os_code() == Some(ERROR_ACCESS_DENIED.0)
    }

    /// True when the error is `ERROR_CANCELLED` (the UAC prompt was declined).
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.os_code() == Some(ERROR_CANCELLED.0)
    }
}

impl From<windows::core::Error> for WinError {
    fn from(error: windows::core::Error) -> Self {
        Self::Windows(error)
    }
}

impl From<WIN32_ERROR> for WinError {
    fn from(error: WIN32_ERROR) -> Self {
        Self::Os(error.0)
    }
}

impl fmt::Display for WinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Os(code) => write!(formatter, "Windows error {code}"),
            Self::Windows(error) => write!(formatter, "Windows call failed: {error}"),
            Self::InvalidPipeName => formatter.write_str("pipe name must start with \\\\.\\pipe\\"),
            Self::NoListeningInstance => formatter.write_str("the pipe has no listening instance"),
            Self::WrongValueType => formatter.write_str("the registry value has a different type"),
            Self::InvalidData => formatter.write_str("Windows returned data with an invalid size"),
            Self::Timeout => formatter.write_str("the operation timed out"),
            Self::NoProcess => formatter.write_str("Windows did not start the elevated helper"),
        }
    }
}

impl std::error::Error for WinError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Windows(error) => Some(error),
            _ => None,
        }
    }
}
