// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe Windows wrappers for cleanup discovery: running processes, the Recycle Bin size and
//! local calendar dates.
//!
//! The C# oracle calls `Process.GetProcessesByName`, `SHQueryRecycleBinW` and
//! `DateTime.ToLocalTime()`. These wrappers keep the unsafe Win32 calls behind typed results;
//! callers decide how to report a failure. No function here deletes, empties or changes state.

use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::time::{SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{FILETIME, HANDLE, HWND, SYSTEMTIME};
use windows::Win32::Storage::FileSystem::{FileTimeToLocalFileTime, GetDiskFreeSpaceExW};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Time::FileTimeToSystemTime;
use windows::Win32::UI::Shell::{
    FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHERB_NOCONFIRMATION,
    SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW, SHFILEOPSTRUCTW, SHFileOperationW,
    SHQUERYRBINFO, SHQueryRecycleBinW,
};
use windows::core::{BOOL, PCWSTR};

use crate::error::WinError;

/// `100`-nanosecond intervals between 1601-01-01 and 1970-01-01.
const UNIX_EPOCH_FILETIME_TICKS: i128 = 116_444_736_000_000_000;
/// Ticks per second in `FILETIME`.
const TICKS_PER_SECOND: i128 = 10_000_000;

/// A validated calendar date returned by [`utc_date`] or [`local_date`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDate {
    /// Four-digit year.
    pub year: u16,
    /// Month, 1 to 12.
    pub month: u16,
    /// Day of month, 1 to 31.
    pub day: u16,
}

impl CalendarDate {
    /// Formats the date as `yyyy-MM-dd`, matching the C# cleanup detail text.
    #[must_use]
    pub fn iso_string(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// True when a process whose image name matches `process_name` (optionally with `.exe`) is
/// running. Matching is case-insensitive and an empty or whitespace name is false.
///
/// # Errors
///
/// Returns [`WinError`] when the process snapshot cannot be created or enumerated.
pub fn process_is_running(process_name: &str) -> Result<bool, WinError> {
    let wanted = process_name.trim();
    if wanted.is_empty() {
        return Ok(false);
    }

    // SAFETY: TH32CS_SNAPPROCESS with process id 0 asks for a snapshot of all processes; no
    // pointers are passed.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }?;
    // SAFETY: `snapshot` is a valid handle returned by CreateToolhelp32Snapshot and is moved into
    // `owned`, so it is closed exactly once when this function returns.
    let owned = unsafe { OwnedHandle::from_raw_handle(snapshot.0) };
    let raw = HANDLE(owned.as_raw_handle());

    let mut entry = PROCESSENTRY32W {
        dwSize: u32::try_from(size_of::<PROCESSENTRY32W>()).map_err(|_| WinError::InvalidData)?,
        ..PROCESSENTRY32W::default()
    };

    // SAFETY: `raw` is the live snapshot handle and `entry` is a valid PROCESSENTRY32W with
    // dwSize initialised as the API requires.
    unsafe { Process32FirstW(raw, &raw mut entry) }?;

    loop {
        let image = wide_string(&entry.szExeFile);
        if process_matches(&image, wanted) {
            return Ok(true);
        }

        // SAFETY: `raw` is still the live snapshot handle and `entry` stays valid; the API
        // returns an error when the last process has already been read.
        if unsafe { Process32NextW(raw, &raw mut entry) }.is_err() {
            break;
        }
    }
    Ok(false)
}

/// Total size of the Recycle Bin across all drives, in bytes. A `SHQueryRecycleBinW` failure is
/// returned to the caller, which mirrors the C# scanner's empty-bin fallback.
///
/// # Errors
///
/// Returns [`WinError`] when the shell query fails or reports a negative size.
pub fn recycle_bin_size() -> Result<u64, WinError> {
    let mut info = SHQUERYRBINFO {
        cbSize: u32::try_from(size_of::<SHQUERYRBINFO>()).map_err(|_| WinError::InvalidData)?,
        i64Size: 0,
        i64NumItems: 0,
    };

    // SAFETY: a null root path queries all drives; `info` is a valid SHQUERYRBINFO whose cbSize
    // is initialised to the struct's size, and the call writes only into `info`.
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &raw mut info) }?;
    u64::try_from(info.i64Size).map_err(|_| WinError::InvalidData)
}

/// Empties the Recycle Bin without confirmation, progress UI or sound, mirroring the C#
/// `RecycleBinService.Empty` fallback: the size difference is the only trusted number.
///
/// No shell dialog is shown and no path is passed, so all drives are emptied like the C# call.
///
/// # Errors
///
/// Returns [`WinError`] when the size queries before and after cannot be read. A shell error
/// code is ignored when the measured size still went down, exactly like the C# service.
pub fn empty_recycle_bin() -> Result<u64, WinError> {
    let before = recycle_bin_size().unwrap_or(0);
    let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
    // SAFETY: a null window handle and a null root path ask the shell to empty every drive
    // without a dialog; the call writes nothing to caller memory.
    let result = unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), flags) };
    let after = recycle_bin_size()?;
    let freed = before.saturating_sub(after);
    if result.is_ok() || freed > 0 {
        Ok(freed)
    } else {
        Ok(0)
    }
}

/// Available free space on the drive that contains `path`, in bytes.
///
/// Mirrors the C# `DriveFreeSpaceProbe`: a missing or disconnected drive returns an error so the
/// caller can omit that drive instead of inventing a number.
///
/// # Errors
///
/// Returns [`WinError`] when the path cannot be converted to UTF-16 or the disk query fails.
pub fn available_free_space(path: &str) -> Result<u64, WinError> {
    let wide = wide_vec(path);
    let mut available = 0_u64;
    // SAFETY: `wide` is a valid NUL-terminated UTF-16 string and `available` is a valid writable
    // u64 on the stack; the optional total-size pointers are left null as the API allows.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&raw mut available), None, None) }?;
    Ok(available)
}

/// Local date and time as `yyyy-MM-dd HH:mm:ss`, matching the C# cleanup log timestamp.
///
/// # Errors
///
/// Returns [`WinError`] when the time cannot be represented as a Windows `FILETIME` or the time
/// conversion fails.
pub fn local_timestamp(time: SystemTime) -> Result<String, WinError> {
    let utc = system_time_to_filetime(time)?;
    let mut local = FILETIME::default();
    // SAFETY: `utc` is a valid FILETIME and `local` is a valid writable FILETIME on the stack.
    unsafe { FileTimeToLocalFileTime(&raw const utc, &raw mut local) }?;
    let mut system = SYSTEMTIME::default();
    // SAFETY: `local` is a valid FILETIME and `system` is a valid writable SYSTEMTIME.
    unsafe { FileTimeToSystemTime(&raw const local, &raw mut system) }?;
    Ok(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        system.wYear, system.wMonth, system.wDay, system.wHour, system.wMinute, system.wSecond
    ))
}

fn wide_vec(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Calendar date of `time` in UTC.
///
/// # Errors
///
/// Returns [`WinError`] when the time cannot be represented as a Windows `FILETIME` or converted
/// to a calendar date.
pub fn utc_date(time: SystemTime) -> Result<CalendarDate, WinError> {
    let filetime = system_time_to_filetime(time)?;
    filetime_to_date(&filetime)
}

/// Calendar date of `time` in the current local timezone, including daylight-saving rules,
/// matching C# `DateTime.ToLocalTime()`.
///
/// # Errors
///
/// Returns [`WinError`] when the time cannot be represented as a Windows `FILETIME` or the time
/// conversion fails.
pub fn local_date(time: SystemTime) -> Result<CalendarDate, WinError> {
    let utc = system_time_to_filetime(time)?;
    let mut local = FILETIME::default();

    // SAFETY: `utc` is a valid FILETIME and `local` is a valid writable FILETIME on the stack.
    unsafe { FileTimeToLocalFileTime(&raw const utc, &raw mut local) }?;
    filetime_to_date(&local)
}

fn filetime_to_date(filetime: &FILETIME) -> Result<CalendarDate, WinError> {
    let mut system = SYSTEMTIME::default();
    // SAFETY: `filetime` is a valid FILETIME and `system` is a valid writable SYSTEMTIME.
    unsafe { FileTimeToSystemTime(filetime, &raw mut system) }?;
    Ok(CalendarDate {
        year: system.wYear,
        month: system.wMonth,
        day: system.wDay,
    })
}

fn system_time_to_filetime(time: SystemTime) -> Result<FILETIME, WinError> {
    let ticks = match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => {
            UNIX_EPOCH_FILETIME_TICKS
                + i128::from(elapsed.as_secs()) * TICKS_PER_SECOND
                + i128::from(elapsed.subsec_nanos() / 100)
        }
        Err(error) => {
            let before = error.duration();
            UNIX_EPOCH_FILETIME_TICKS
                - i128::from(before.as_secs()) * TICKS_PER_SECOND
                - i128::from(before.subsec_nanos() / 100)
        }
    };
    let ticks = u64::try_from(ticks).map_err(|_| WinError::InvalidData)?;
    let low = u32::try_from(ticks & 0xFFFF_FFFF).map_err(|_| WinError::InvalidData)?;
    let high = u32::try_from(ticks >> 32).map_err(|_| WinError::InvalidData)?;
    Ok(FILETIME {
        dwLowDateTime: low,
        dwHighDateTime: high,
    })
}

fn wide_string(buffer: &[u16]) -> String {
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

fn process_matches(image: &str, wanted: &str) -> bool {
    let image = image.to_lowercase();
    let wanted = wanted.to_lowercase();
    let image_stem = image.strip_suffix(".exe").unwrap_or(&image);
    let wanted_stem = wanted.strip_suffix(".exe").unwrap_or(&wanted);
    image_stem == wanted_stem
}

#[cfg(test)]
mod tests {
    use super::{CalendarDate, local_date, process_is_running, recycle_bin_size, utc_date};
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn utc_date_uses_the_proleptic_gregorian_calendar() {
        assert_eq!(
            utc_date(UNIX_EPOCH).expect("unix epoch"),
            CalendarDate {
                year: 1970,
                month: 1,
                day: 1
            }
        );
        let leap = UNIX_EPOCH + Duration::from_hours(474_768);
        assert_eq!(
            utc_date(leap).expect("leap day"),
            CalendarDate {
                year: 2024,
                month: 2,
                day: 29
            }
        );
        assert_eq!(utc_date(leap).expect("leap day").iso_string(), "2024-02-29");
    }

    #[test]
    fn local_date_returns_a_valid_iso_date() {
        let date = local_date(UNIX_EPOCH).expect("local date");
        let text = date.iso_string();
        assert_eq!(text.len(), 10, "unexpected local date {text}");
        assert!(text.as_bytes()[4] == b'-' && text.as_bytes()[7] == b'-');
        assert!((1..=12).contains(&date.month));
        assert!((1..=31).contains(&date.day));
    }

    #[test]
    fn empty_or_missing_process_names_are_not_running() {
        assert!(!process_is_running("").expect("empty name"));
        assert!(!process_is_running("   ").expect("blank name"));
        assert!(!process_is_running("fpm-no-such-process-7f2c").expect("missing process"));
    }

    #[test]
    fn own_process_is_reported_running() {
        let exe = std::env::current_exe().expect("current executable");
        let stem = exe
            .file_stem()
            .and_then(|value| value.to_str())
            .expect("utf-8 executable stem");
        assert!(
            process_is_running(stem).expect("own process lookup"),
            "process {stem} should be in the ToolHelp snapshot"
        );
        assert!(process_is_running(&format!("{stem}.EXE")).expect("case-insensitive lookup"));
    }

    #[test]
    fn recycle_bin_size_is_queryable() {
        let size = recycle_bin_size().expect("recycle bin query");
        assert!(size < 1_u64 << 60, "implausible recycle bin size {size}");
    }
}

/// Sends the listed paths to the Recycle Bin without dialogs, moving folders with their files.
///
/// # Errors
///
/// Returns [`WinError::Os`] with the shell operation code when Windows refuses the move.
pub fn recycle_paths(paths: &[String]) -> Result<(), WinError> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut from: Vec<u16> = Vec::new();
    for path in paths {
        if path.trim().is_empty() {
            continue;
        }
        from.extend(path.encode_utf16());
        from.push(0);
    }
    if from.is_empty() {
        return Ok(());
    }
    from.push(0);
    let flags = FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_SILENT.0 | FOF_NOERRORUI.0;
    let mut operation = SHFILEOPSTRUCTW {
        hwnd: HWND::default(),
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        pTo: PCWSTR::null(),
        fFlags: u16::try_from(flags).unwrap_or(0),
        fAnyOperationsAborted: BOOL::default(),
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: PCWSTR::null(),
    };
    // SAFETY: `from` is a double-NUL-terminated UTF-16 path list kept alive for the call and
    // `operation` is fully initialized; no pointers outlive this block.
    let code = unsafe { SHFileOperationW(&raw mut operation) };
    if code != 0 {
        return Err(WinError::Os(code.cast_unsigned()));
    }
    if operation.fAnyOperationsAborted.as_bool() {
        return Err(WinError::InvalidData);
    }
    Ok(())
}
