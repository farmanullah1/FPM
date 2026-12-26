// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe Windows memory wrappers for Boost and Memory (card V10-R3-03).
//!
//! `GlobalMemoryStatusEx` for physical and commit totals, per-process private bytes and working
//! sets from a `ToolHelp` snapshot, `SetProcessWorkingSetSizeEx(-1, -1)` to trim a working set
//! (the same call Task Manager's "Empty working set" uses), and a terminate-with-wait helper
//! for the confirmed memory-relief fallback. Refusal rules live in `fpm-system`.

use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::SYNCHRONIZE;
use windows::Win32::System::Memory::{
    SETPROCESSWORKINGSETSIZEEX_FLAGS, SetProcessWorkingSetSizeEx,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    PROCESS_TERMINATE, WaitForSingleObject,
};

use crate::error::WinError;
use crate::process::{ProcessSnapshotEntry, process_snapshot};

/// Current physical and commit memory, matching C# `MemorySnapshot` / `ExtendedMemorySnapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryStatus {
    /// Installed physical memory in bytes.
    pub total_physical: u64,
    /// Available physical memory in bytes.
    pub available: u64,
    /// Memory load percentage (`0..=100`).
    pub load_percent: u32,
    /// Committed bytes (`total page file - available page file`).
    pub committed: u64,
    /// Commit limit (`total page file`).
    pub commit_limit: u64,
}

/// One process with the memory values the Memory page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryProcessEntry {
    /// Process id.
    pub process_id: u32,
    /// Image name without `.exe`.
    pub name: String,
    /// Working set in bytes.
    pub working_set: u64,
    /// Private committed bytes (`PagefileUsage`), or 0 when it cannot be read.
    pub private_bytes: u64,
    /// Session id.
    pub session_id: u32,
    /// True when the process owns a visible top-level window.
    pub has_main_window: bool,
}

/// Reads physical and commit memory through `GlobalMemoryStatusEx`.
///
/// # Errors
///
/// Returns [`WinError`] when the operating system refuses the call.
pub fn memory_status() -> Result<MemoryStatus, WinError> {
    let mut status = MEMORYSTATUSEX {
        dwLength: u32::try_from(size_of::<MEMORYSTATUSEX>()).map_err(|_| WinError::InvalidData)?,
        ..MEMORYSTATUSEX::default()
    };
    // SAFETY: `status` is a valid MEMORYSTATUSEX with dwLength set to its size as the API
    // requires; the pointer stays valid for the duration of the call.
    unsafe { GlobalMemoryStatusEx(&raw mut status) }?;
    Ok(MemoryStatus {
        total_physical: status.ullTotalPhys,
        available: status.ullAvailPhys,
        load_percent: status.dwMemoryLoad,
        committed: status
            .ullTotalPageFile
            .saturating_sub(status.ullAvailPageFile),
        commit_limit: status.ullTotalPageFile,
    })
}

/// Reads every process with its working set, private bytes, session and window presence.
///
/// # Errors
///
/// Returns [`WinError`] when the `ToolHelp` snapshot cannot be read.
pub fn memory_process_snapshot() -> Result<Vec<MemoryProcessEntry>, WinError> {
    Ok(process_snapshot()?
        .into_iter()
        .map(|entry| {
            let private_bytes = read_private_bytes(entry.process_id);
            from_entry(entry, private_bytes)
        })
        .collect())
}

fn from_entry(entry: ProcessSnapshotEntry, private_bytes: u64) -> MemoryProcessEntry {
    MemoryProcessEntry {
        process_id: entry.process_id,
        name: entry.name,
        working_set: entry.memory_bytes,
        private_bytes,
        session_id: entry.session_id,
        has_main_window: entry.has_main_window,
    }
}

fn read_private_bytes(process_id: u32) -> u64 {
    // SAFETY: OpenProcess with query access and no inheritance returns a handle or an error; the
    // process id is a plain value.
    let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) })
    else {
        return 0;
    };
    // SAFETY: `handle` is a valid process handle and is moved into `owned`, so it is closed once.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS>()).unwrap_or(0),
        ..PROCESS_MEMORY_COUNTERS::default()
    };
    // SAFETY: `raw` is a valid handle and `counters` is a valid PROCESS_MEMORY_COUNTERS whose cb
    // is the struct size; the call only writes into `counters`.
    if unsafe { K32GetProcessMemoryInfo(raw, &raw mut counters, counters.cb) }.as_bool() {
        counters.PagefileUsage as u64
    } else {
        0
    }
}

/// Asks the memory manager to trim one process's working set (`SetProcessWorkingSetSizeEx`
/// with `(SIZE_T)-1` limits). Returns false when the process cannot be opened (access denied or
/// exited) or the call fails; the caller then skips it, as the C# optimizer does.
#[must_use]
pub fn trim_working_set(process_id: u32) -> bool {
    // SAFETY: OpenProcess with set-quota and query access and no inheritance returns a handle or
    // an error; the process id is a plain value.
    let Ok(handle) = (unsafe {
        OpenProcess(
            PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            process_id,
        )
    }) else {
        return false;
    };
    // SAFETY: `handle` is a valid process handle and is moved into `owned`, so it is closed once.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());
    // SAFETY: `raw` is a valid handle opened with PROCESS_SET_QUOTA; `usize::MAX` is `(SIZE_T)-1`,
    // which asks for the minimum working set, and flags 0 matches the C# oracle.
    unsafe {
        SetProcessWorkingSetSizeEx(
            raw,
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        )
    }
    .is_ok()
}

/// Terminates one process and waits up to `wait_ms` for it to exit. Used only after the explicit
/// memory-relief confirmation and, when a window exists, the graceful close already failed.
#[must_use]
pub fn terminate_process_and_wait(process_id: u32, wait_ms: u32) -> bool {
    // SAFETY: OpenProcess with terminate, synchronize and query access and no inheritance returns
    // a handle or an error; the process id is a plain value.
    let Ok(handle) = (unsafe {
        OpenProcess(
            PROCESS_TERMINATE
                | PROCESS_ACCESS_RIGHTS(SYNCHRONIZE.0)
                | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            process_id,
        )
    }) else {
        return false;
    };
    // SAFETY: `handle` is a valid process handle and is moved into `owned`, so it is closed once.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());
    // SAFETY: `raw` is a valid handle opened with PROCESS_TERMINATE; exit code 1 matches the C#
    // default used by `Process.Kill`.
    if unsafe { windows::Win32::System::Threading::TerminateProcess(raw, 1) }.is_err() {
        return false;
    }
    // SAFETY: `raw` was opened with SYNCHRONIZE; `wait_ms` is a bounded timeout in milliseconds.
    unsafe { WaitForSingleObject(raw, wait_ms) == windows::Win32::Foundation::WAIT_OBJECT_0 }
}

#[cfg(test)]
mod tests {
    use super::{memory_process_snapshot, memory_status, trim_working_set};

    #[test]
    fn memory_status_reports_physical_memory() {
        let status = memory_status().expect("status");
        assert!(status.total_physical > 0);
        assert!(status.available <= status.total_physical);
        assert!(status.load_percent <= 100);
        assert!(status.commit_limit >= status.committed);
    }

    #[test]
    fn snapshot_contains_this_process_with_private_bytes() {
        let entries = memory_process_snapshot().expect("snapshot");
        let own = std::process::id();
        let entry = entries
            .iter()
            .find(|entry| entry.process_id == own)
            .expect("own process in snapshot");
        assert!(entry.working_set > 0);
        assert!(entry.private_bytes > 0);
    }

    #[test]
    fn trimming_the_own_working_set_does_not_fail_the_call() {
        // Windows may ignore the request; the wrapper only reports whether the call succeeded.
        let _ = trim_working_set(std::process::id());
    }
}
