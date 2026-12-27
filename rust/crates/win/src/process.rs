// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe Windows process wrappers for the Process page (card V10-R3-01).
//!
//! Mirrors the C# `ProcessManager`: a `ToolHelp` snapshot with CPU time, working set, session id
//! and main-window presence; a graceful `WM_CLOSE` request that waits a bounded time and never
//! terminates; and `TerminateProcess` for the confirmed second step. Refusal rules live in
//! `fpm-system`; these wrappers only perform the `Win32` calls and return typed results.

use std::collections::HashMap;
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::Win32::Foundation::{
    ERROR_INVALID_PARAMETER, FILETIME, HANDLE, HWND, LPARAM, WAIT_OBJECT_0,
};
use windows::Win32::Storage::FileSystem::SYNCHRONIZE;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_TERMINATE, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongW, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

use crate::error::WinError;

/// One process read from the operating system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessSnapshotEntry {
    /// Process id.
    pub process_id: u32,
    /// Image name without `.exe`, matching `Process.ProcessName`.
    pub name: String,
    /// Cumulative CPU time in 100-nanosecond ticks.
    pub cpu_ticks: u64,
    /// Working set in bytes.
    pub memory_bytes: u64,
    /// Session id.
    pub session_id: u32,
    /// True when the process owns a visible top-level window.
    pub has_main_window: bool,
}

/// One visible top-level window from another process (popup scan, card V10-R3-06).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PopupWindowInfo {
    /// Owner process id.
    pub process_id: u32,
    /// Owner process name without `.exe`.
    pub process_name: String,
    /// Window title, trimmed and truncated to 120 characters.
    pub title: String,
}

/// What happened when the process's window was asked to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseResult {
    /// The process exited within the wait.
    Closed,
    /// The process is still running after the wait.
    StillRunning,
    /// The process has no visible window to close.
    NoWindow,
    /// The process had already exited before the request.
    Gone,
}

/// Reads every process in a `ToolHelp` snapshot. Processes that cannot be opened are still listed
/// with zero CPU and memory, matching the C# per-property catch blocks.
///
/// # Errors
///
/// Returns [`WinError`] when the process snapshot cannot be created or enumerated.
pub fn process_snapshot() -> Result<Vec<ProcessSnapshotEntry>, WinError> {
    let windows = visible_windows_by_process()?;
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

    let mut results = Vec::new();
    loop {
        let process_id = entry.th32ProcessID;
        let image = wide_string(&entry.szExeFile);
        let name = strip_exe_suffix(&image);
        let mut session_id = 1_u32;
        // SAFETY: `process_id` is a plain process id value; the out pointer is valid.
        if unsafe { ProcessIdToSessionId(process_id, &raw mut session_id) }.is_err() {
            session_id = 1;
        }
        let (cpu_ticks, memory_bytes) = read_cpu_and_memory(process_id);
        results.push(ProcessSnapshotEntry {
            process_id,
            name,
            cpu_ticks,
            memory_bytes,
            session_id,
            has_main_window: windows.contains_key(&process_id),
        });
        // SAFETY: `raw` is still the live snapshot handle and `entry` stays valid; the API
        // returns an error when the last process has already been read.
        if unsafe { Process32NextW(raw, &raw mut entry) }.is_err() {
            break;
        }
    }
    Ok(results)
}

fn read_cpu_and_memory(process_id: u32) -> (u64, u64) {
    // SAFETY: OpenProcess with query access and no inheritance returns a handle or an error; the
    // process id is a plain value.
    let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) })
    else {
        return (0, 0);
    };
    // SAFETY: `handle` is a valid process handle and is moved into `owned`, so it is closed once.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());

    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    let cpu = if unsafe {
        // SAFETY: `raw` is a valid handle and all four out pointers are valid FILETIMEs.
        GetProcessTimes(
            raw,
            &raw mut creation,
            &raw mut exit,
            &raw mut kernel,
            &raw mut user,
        )
    }
    .is_ok()
    {
        filetime_ticks(kernel) + filetime_ticks(user)
    } else {
        0
    };

    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS>()).unwrap_or(0),
        ..PROCESS_MEMORY_COUNTERS::default()
    };
    let memory = if unsafe {
        // SAFETY: `raw` is a valid handle and `counters` is a valid PROCESS_MEMORY_COUNTERS whose
        // cb is initialised to the struct size.
        K32GetProcessMemoryInfo(raw, &raw mut counters, counters.cb)
    }
    .as_bool()
    {
        counters.WorkingSetSize as u64
    } else {
        0
    };
    (cpu, memory)
}

/// Asks the process's visible main window to close (`WM_CLOSE`) and waits up to `wait_ms`
/// (clamped to `250..=30_000` like the C# oracle). Never terminates the process.
///
/// # Errors
///
/// Returns [`WinError`] when the window list cannot be read, the process cannot be opened, or the
/// close message cannot be posted.
pub fn request_close_process(process_id: u32, wait_ms: u32) -> Result<CloseResult, WinError> {
    // SAFETY: OpenProcess with synchronize and query access and no inheritance returns a handle or
    // an error; the process id is a plain value.
    let handle = match unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_ACCESS_RIGHTS(SYNCHRONIZE.0),
            false,
            process_id,
        )
    } {
        Ok(handle) => handle,
        Err(error)
            if i32::try_from(ERROR_INVALID_PARAMETER.0).ok() == Some(error.code().0 & 0xFFFF) =>
        {
            return Ok(CloseResult::Gone);
        }
        Err(error) => return Err(error.into()),
    };
    // SAFETY: `handle` is a valid process handle and is moved into `owned`, so it is closed once.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());

    // SAFETY: `raw` is a valid process handle; waiting zero means "is it signalled now".
    if unsafe { WaitForSingleObject(raw, 0) } == WAIT_OBJECT_0 {
        return Ok(CloseResult::Gone);
    }

    let windows = visible_windows_by_process()?;
    let Some(&window) = windows.get(&process_id) else {
        return Ok(CloseResult::NoWindow);
    };
    // SAFETY: `window` is a valid top-level window handle from EnumWindows; WM_CLOSE takes no
    // payload and the message is posted to that window's queue.
    unsafe {
        PostMessageW(
            Some(window),
            WM_CLOSE,
            windows::Win32::Foundation::WPARAM(0),
            LPARAM(0),
        )
    }?;

    let wait = wait_ms.clamp(250, 30_000);
    // SAFETY: `raw` is a valid process handle and `wait` is a bounded millisecond timeout.
    let status = unsafe { WaitForSingleObject(raw, wait) };
    Ok(if status == WAIT_OBJECT_0 {
        CloseResult::Closed
    } else {
        CloseResult::StillRunning
    })
}

/// Terminates one process. Callers must apply the refusal rules in `fpm-system` first.
///
/// # Errors
///
/// Returns [`WinError`] when the process cannot be opened or terminated.
pub fn terminate_process(process_id: u32) -> Result<(), WinError> {
    // SAFETY: OpenProcess with terminate access and no inheritance returns a handle or an error.
    let handle = unsafe { OpenProcess(PROCESS_TERMINATE, false, process_id) }?;
    // SAFETY: `handle` is a valid process handle and is moved into `owned`, so it is closed once.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
    let raw = HANDLE(owned.as_raw_handle());
    // SAFETY: `raw` is a valid handle opened with PROCESS_TERMINATE; exit code 1 is the C# default.
    unsafe { windows::Win32::System::Threading::TerminateProcess(raw, 1) }?;
    Ok(())
}

/// Enumerates visible, titled, non-tool top-level windows owned by other processes
/// (`PopupMonitorService.CollectWindow`). Windows whose process cannot be resolved are skipped.
///
/// # Errors
///
/// Returns [`WinError`] when window enumeration or the process snapshot fails.
pub fn popup_windows(own_pid: u32) -> Result<Vec<PopupWindowInfo>, WinError> {
    let mut collected: Vec<(u32, String)> = Vec::new();
    let mut state = (own_pid, &mut collected);
    // SAFETY: the callback state lives for the duration of the EnumWindows call and the
    // callback appends only while that call runs.
    unsafe {
        EnumWindows(Some(enum_popup_window), LPARAM((&raw mut state) as isize))?;
    }
    let collected = std::mem::take(&mut *state.1);
    let names: HashMap<u32, String> = process_snapshot()?
        .into_iter()
        .map(|entry| (entry.process_id, entry.name))
        .collect();
    Ok(collected
        .into_iter()
        .filter_map(|(process_id, title)| {
            names.get(&process_id).map(|name| PopupWindowInfo {
                process_id,
                process_name: name.clone(),
                title,
            })
        })
        .collect())
}

unsafe extern "system" fn enum_popup_window(window: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` points to the live `(own_pid, Vec)` tuple owned by `popup_windows` for the
    // duration of the EnumWindows call.
    let (own_pid, collected) = unsafe { &mut *(lparam.0 as *mut (u32, &mut Vec<(u32, String)>)) };
    // SAFETY: `window` is a top-level window handle supplied by EnumWindows.
    if !unsafe { IsWindowVisible(window) }.as_bool() {
        return BOOL(1);
    }
    let length = unsafe { GetWindowTextLengthW(window) };
    if length <= 0 {
        return BOOL(1);
    }
    // SAFETY: `window` is valid and GWL_EXSTYLE reads its extended style bits.
    let extended_style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) };
    if extended_style & WS_EX_TOOLWINDOW.0.cast_signed() != 0 {
        return BOOL(1);
    }
    let mut process_id = 0_u32;
    // SAFETY: `window` is valid and the out pointer is a valid u32.
    unsafe { GetWindowThreadProcessId(window, Some(&raw mut process_id)) };
    if process_id == 0 || process_id == *own_pid {
        return BOOL(1);
    }
    let capacity = usize::try_from(length).unwrap_or(0).saturating_add(1);
    let mut buffer = vec![0_u16; capacity];
    // SAFETY: `buffer` has `capacity` u16 slots and `window` is valid.
    let copied = unsafe { GetWindowTextW(window, &mut buffer) };
    let copied = usize::try_from(copied).unwrap_or(0).min(buffer.len());
    let title = String::from_utf16_lossy(&buffer[..copied]);
    let trimmed = title.trim();
    if !trimmed.is_empty() {
        let truncated: String = trimmed.chars().take(120).collect();
        collected.push((process_id, truncated));
    }
    BOOL(1)
}

fn visible_windows_by_process() -> Result<HashMap<u32, HWND>, WinError> {
    let mut collected: Vec<(u32, HWND)> = Vec::new();
    let data = &raw mut collected;
    // SAFETY: `enum_window` is a valid callback for the duration of the call and `data` points to
    // a live Vec that the callback appends to; EnumWindows enumerates top-level windows only.
    unsafe {
        EnumWindows(Some(enum_window), LPARAM(data as isize))?;
    }
    let mut first: HashMap<u32, HWND> = HashMap::new();
    for (process_id, window) in collected {
        first.entry(process_id).or_insert(window);
    }
    Ok(first)
}

unsafe extern "system" fn enum_window(window: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the pointer to the Vec passed by `visible_windows_by_process`, which
    // outlives the EnumWindows call; the callback only runs during that call.
    let collected = unsafe { &mut *(lparam.0 as *mut Vec<(u32, HWND)>) };
    // SAFETY: `window` is a top-level window handle supplied by EnumWindows.
    // SAFETY: `window` is a valid top-level window handle; GW_OWNER reads its owner. The windows
    // crate returns an error for the null owner of an unowned window, which is the common case.
    let unowned = match unsafe { GetWindow(window, GW_OWNER) } {
        Ok(owner) => owner.0.is_null(),
        Err(_) => true,
    };
    // SAFETY: `window` is a top-level window handle supplied by EnumWindows.
    if unsafe { IsWindowVisible(window) }.as_bool() && unowned {
        let mut process_id = 0_u32;
        // SAFETY: `window` is valid and the out pointer is a valid u32.
        unsafe { GetWindowThreadProcessId(window, Some(&raw mut process_id)) };
        collected.push((process_id, window));
    }
    BOOL(1)
}

fn filetime_ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

fn strip_exe_suffix(image: &str) -> String {
    let bytes = image.as_bytes();
    if bytes.len() >= 4 && bytes[bytes.len() - 4..].eq_ignore_ascii_case(b".exe") {
        image[..image.len() - 4].to_owned()
    } else {
        image.to_owned()
    }
}

fn wide_string(buffer: &[u16]) -> String {
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

#[cfg(test)]
mod tests {
    use super::{
        CloseResult, popup_windows, process_snapshot, request_close_process, strip_exe_suffix,
    };

    #[test]
    fn strips_exe_suffix_case_insensitively() {
        assert_eq!(strip_exe_suffix("notepad.exe"), "notepad");
        assert_eq!(strip_exe_suffix("FPM.EXE"), "FPM");
        assert_eq!(strip_exe_suffix("System"), "System");
    }

    #[test]
    fn popup_scan_returns_without_own_windows() {
        let windows = popup_windows(std::process::id()).expect("popup scan");
        assert!(
            windows
                .iter()
                .all(|window| window.process_id != std::process::id())
        );
        assert!(windows.iter().all(|window| !window.title.is_empty()));
    }

    #[test]
    fn snapshot_contains_this_process() {
        let entries = process_snapshot().expect("snapshot");
        let own = std::process::id();
        let entry = entries
            .iter()
            .find(|entry| entry.process_id == own)
            .expect("own process in snapshot");
        assert_ne!(entry.name.len(), 0);
        assert!(entry.memory_bytes > 0, "own working set should be readable");
    }

    #[test]
    fn missing_process_is_reported_gone() {
        let result = request_close_process(u32::MAX, 250).expect("query");
        assert_eq!(result, CloseResult::Gone);
    }
}
