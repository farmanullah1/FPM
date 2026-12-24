// SPDX-License-Identifier: GPL-3.0-or-later
//! Probes used by the read-only cleanup scanner (card V10-R2-02).
//!
//! The traits keep golden replay and unit tests deterministic; the Windows implementations
//! call the typed helpers in `fpm-win`, the only crate allowed `unsafe`.

use crate::executor::{FreeSpaceProbe, RecycleBinControl};

/// Recycle-bin size probe used before the rule pass.
pub trait RecycleBinProbe {
    /// Size of the Recycle Bin in bytes; zero when it is empty or unavailable.
    fn size(&self) -> u64;
}

/// Recycle-bin probe that reports an empty bin (used when no shell probe is wired).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoRecycleBin;

impl RecycleBinProbe for NoRecycleBin {
    fn size(&self) -> u64 {
        0
    }
}

/// Process probe that tells whether an application that must be closed is running.
pub trait ProcessProbe {
    /// True when a process with `process_name` is running.
    fn is_running(&self, process_name: &str) -> bool;
}

/// Process probe that reports every application as closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoProcessProbe;

impl ProcessProbe for NoProcessProbe {
    fn is_running(&self, _process_name: &str) -> bool {
        false
    }
}

/// Production Recycle Bin probe backed by `SHQueryRecycleBinW`.
///
/// Mirrors the C# `TryMeasureRecycleBin` fallback: a failed shell query reports an empty bin.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowsRecycleBinProbe;

#[cfg(windows)]
impl RecycleBinProbe for WindowsRecycleBinProbe {
    fn size(&self) -> u64 {
        fpm_win::recycle_bin_size().unwrap_or(0)
    }
}

/// Production Recycle Bin control backed by `SHQueryRecycleBinW` and `SHEmptyRecycleBinW`.
///
/// No shell dialog is shown. A failed query reports an empty bin and frees nothing, matching the
/// C# `RecycleBinService` fallback.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowsRecycleBinControl;

#[cfg(windows)]
impl RecycleBinControl for WindowsRecycleBinControl {
    fn size(&self) -> u64 {
        fpm_win::recycle_bin_size().unwrap_or(0)
    }

    fn empty(&self) -> u64 {
        fpm_win::empty_recycle_bin().unwrap_or(0)
    }
}

/// Production free-space probe backed by `GetDiskFreeSpaceExW`.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowsFreeSpaceProbe;

#[cfg(windows)]
impl FreeSpaceProbe for WindowsFreeSpaceProbe {
    fn available_free_space(&self, drive: &str) -> Option<u64> {
        fpm_win::available_free_space(drive).ok()
    }
}

/// Production process probe backed by a `ToolHelp` process snapshot.
///
/// Mirrors the C# `IsRunning` fallback: a failed snapshot reports the application as closed.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowsProcessProbe;

#[cfg(windows)]
impl ProcessProbe for WindowsProcessProbe {
    fn is_running(&self, process_name: &str) -> bool {
        fpm_win::process_is_running(process_name).unwrap_or(false)
    }
}
