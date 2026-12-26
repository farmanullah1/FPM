// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe read-only Windows drive wrappers for Storage map, Growth watch and Drive health (card
//! V10-R3-04): fixed-drive enumeration, volume label/format and total/free space. Nothing here
//! writes, formats or deletes.

use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};
use windows::core::PCWSTR;

use crate::error::WinError;

/// Total and free bytes of one drive, matching `DriveInfo.TotalSize` and `DriveInfo.TotalFreeSpace`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSpace {
    /// Total size of the volume in bytes.
    pub total: u64,
    /// Free bytes available to the caller.
    pub free: u64,
}

/// One ready fixed drive with its volume label and file-system name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveVolume {
    /// Drive root, for example `C:\`.
    pub name: String,
    /// Volume label, or an empty string when the volume has none.
    pub label: String,
    /// File-system name, for example `NTFS`.
    pub format: String,
    /// Total size in bytes.
    pub total: u64,
    /// Free bytes available to the caller.
    pub free: u64,
}

/// Reads total and free space for the volume that contains `path`.
///
/// # Errors
///
/// Returns [`WinError`] when the path cannot be converted to UTF-16 or the query fails.
pub fn disk_space(path: &str) -> Result<DiskSpace, WinError> {
    let wide = wide_vec(path);
    let mut free = 0_u64;
    let mut total = 0_u64;
    // SAFETY: `wide` is a valid NUL-terminated UTF-16 string and `free`/`total` are valid writable
    // u64 values on the stack; the total-free pointer is left null as the API allows.
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(wide.as_ptr()),
            Some(&raw mut free),
            Some(&raw mut total),
            None,
        )
    }?;
    Ok(DiskSpace { total, free })
}

/// Lists ready fixed drives in letter order with their label, format and space.
///
/// # Errors
///
/// Returns [`WinError`] when the drive bitmask cannot be read.
pub fn fixed_drives() -> Result<Vec<DriveVolume>, WinError> {
    // SAFETY: GetLogicalDrives takes no pointers and returns a 26-bit drive mask (0 on failure).
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return Err(WinError::InvalidData);
    }
    let mut drives = Vec::new();
    for bit in 0..26_u32 {
        if mask & (1 << bit) == 0 {
            continue;
        }
        let Some(letter) = u8::try_from(bit).ok().map(|index| char::from(b'A' + index)) else {
            continue;
        };
        let name = format!("{letter}:\\");
        let wide = wide_vec(&name);
        // SAFETY: `wide` is a valid NUL-terminated UTF-16 string; GetDriveTypeW reads it only.
        let kind = unsafe { GetDriveTypeW(PCWSTR(wide.as_ptr())) };
        // `DRIVE_FIXED` is 3 in the Win32 `GetDriveTypeW` result set.
        if kind != 3 {
            continue;
        }
        let Some(space) = disk_space(&name).ok() else {
            continue;
        };
        if space.total == 0 {
            continue;
        }
        let (label, format) = volume_names(&wide);
        drives.push(DriveVolume {
            name,
            label,
            format,
            total: space.total,
            free: space.free,
        });
    }
    Ok(drives)
}

fn volume_names(root: &[u16]) -> (String, String) {
    let mut label = [0_u16; 261];
    let mut format = [0_u16; 261];
    // SAFETY: `root` is a valid NUL-terminated UTF-16 root path and both buffers are valid
    // writable arrays; the serial, length and flag pointers are left null as the API allows.
    let result = unsafe {
        GetVolumeInformationW(
            PCWSTR(root.as_ptr()),
            Some(&mut label),
            None,
            None,
            None,
            Some(&mut format),
        )
    };
    if result.is_err() {
        return (String::new(), String::new());
    }
    (wide_string(&label), wide_string(&format))
}

fn wide_vec(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_string(buffer: &[u16]) -> String {
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}
