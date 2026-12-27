// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only Win32 file version resource reader for the Agents page (card V10-R3-08).

use std::ffi::c_void;

use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::core::PCWSTR;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn query_string(block: &[u8], path: &str) -> Option<String> {
    let wide_path = wide(path);
    let mut pointer: *mut c_void = std::ptr::null_mut();
    let mut length = 0_u32;
    // SAFETY: `block` is a valid version resource buffer; `wide_path` is NUL terminated; the API
    // writes a pointer into `block` and the character count into `length`.
    let ok = unsafe {
        VerQueryValueW(
            block.as_ptr().cast::<c_void>(),
            PCWSTR(wide_path.as_ptr()),
            &raw mut pointer,
            &raw mut length,
        )
    };
    if !ok.as_bool() || pointer.is_null() || length == 0 {
        return None;
    }
    // SAFETY: VerQueryValueW returned a pointer to a UTF-16 string with `length` characters
    // inside `block`, which stays alive for the duration of this call.
    let count = usize::try_from(length).unwrap_or(0);
    let slice = unsafe { std::slice::from_raw_parts(pointer.cast::<u16>(), count) };
    let text = String::from_utf16_lossy(slice);
    let trimmed = text.trim_matches('\0').trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Reads the Win32 `ProductVersion` (or `FileVersion`) resource of an executable. Returns
/// `None` when the file has no readable version resource.
#[must_use]
pub fn file_version(path: &str) -> Option<String> {
    let wide_path = wide(path);
    let mut handle = 0_u32;
    // SAFETY: `wide_path` is NUL terminated; `handle` is a valid writable out variable or None.
    let size =
        unsafe { GetFileVersionInfoSizeW(PCWSTR(wide_path.as_ptr()), Some(&raw mut handle)) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0_u8; usize::try_from(size).unwrap_or(0)];
    // SAFETY: `block` is writable with `size` bytes; `wide_path` is NUL terminated.
    let read = unsafe {
        GetFileVersionInfoW(
            PCWSTR(wide_path.as_ptr()),
            None,
            size,
            block.as_mut_ptr().cast::<c_void>(),
        )
    };
    if read.is_err() {
        return None;
    }
    let translations = query_translation(&block)?;
    for (language, codepage) in translations {
        for key in ["ProductVersion", "FileVersion"] {
            let path = format!("\\StringFileInfo\\{language:04X}{codepage:04X}\\{key}");
            if let Some(value) = query_string(&block, &path) {
                return Some(value);
            }
        }
    }
    None
}

fn query_translation(block: &[u8]) -> Option<Vec<(u16, u16)>> {
    let path = wide(r"\VarFileInfo\Translation");
    let mut pointer: *mut c_void = std::ptr::null_mut();
    let mut length = 0_u32;
    // SAFETY: `block` is the version resource buffer; `path` is NUL terminated; the API writes a
    // pointer into `block` and a count of bytes/words into `length`.
    let ok = unsafe {
        VerQueryValueW(
            block.as_ptr().cast::<c_void>(),
            PCWSTR(path.as_ptr()),
            &raw mut pointer,
            &raw mut length,
        )
    };
    if !ok.as_bool() || pointer.is_null() || length == 0 {
        return None;
    }
    let words = usize::try_from(length).unwrap_or(0) / 2;
    // SAFETY: VerQueryValueW returned a pointer to `length` bytes of WORD pairs inside `block`.
    let slice = unsafe { std::slice::from_raw_parts(pointer.cast::<u16>(), words) };
    let (pairs, _) = slice.as_chunks::<2>();
    let mut out = Vec::new();
    for pair in pairs {
        out.push((pair[0], pair[1]));
    }
    if out.is_empty() { None } else { Some(out) }
}
