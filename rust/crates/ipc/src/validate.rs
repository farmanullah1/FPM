// SPDX-License-Identifier: GPL-3.0-or-later
//! The checks the sidecar makes on a command before it acts (`docs/dev/DOWNLOADS_IPC.md`, "Security
//! rules"). The client validates first; the sidecar validates again, because a pipe client is not
//! trusted to have done it — the token proves who it is, not that its input is sane.

use std::path::Path;

use crate::message::ErrorCode;

/// The schemes a download may use. `file:` and `ftp:` are refused by design: the first is a way to
/// read the disk, the second has no business in a downloader that speaks TLS everywhere else.
const SCHEMES: [&str; 3] = ["http://", "https://", "magnet:"];

/// The longest URL this crate will look at, so a megabyte of text is rejected before it is parsed.
const MAX_URL: usize = 8192;

/// Accepts `http`, `https` and `magnet` only.
///
/// # Errors
///
/// [`ErrorCode::BadUrl`] for any other scheme, an empty or over-long value, or text with control
/// characters (a raw newline in a URL is never legitimate and would confuse every log and header).
pub fn check_url(url: &str) -> Result<(), ErrorCode> {
    if url.is_empty() || url.len() > MAX_URL || url.chars().any(char::is_control) {
        return Err(ErrorCode::BadUrl);
    }

    if SCHEMES.iter().any(|scheme| url.starts_with(scheme)) {
        Ok(())
    } else {
        Err(ErrorCode::BadUrl)
    }
}

/// Accepts an absolute folder that exists and can be written to.
///
/// Writability is probed, not inferred: on Windows a folder's attributes say nothing reliable about
/// whether a file can be created in it, so a uniquely named empty file is created and removed. A
/// folder that refuses that is reported as [`ErrorCode::BadPath`].
///
/// # Errors
///
/// [`ErrorCode::BadPath`] for a relative path, a path with `..`, a missing folder, a file instead of
/// a folder, or a folder that refuses the write probe.
pub fn check_dir(dir: &str) -> Result<(), ErrorCode> {
    let path = Path::new(dir);

    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        return Err(ErrorCode::BadPath);
    }

    let metadata = std::fs::metadata(path).map_err(|_| ErrorCode::BadPath)?;

    if !metadata.is_dir() {
        return Err(ErrorCode::BadPath);
    }

    let probe = path.join(format!("fpm-write-probe-{}", std::process::id()));

    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(_) => Err(ErrorCode::BadPath),
    }
}

/// Accepts `sha256:<hex>` or a bare `<hex>` with exactly 64 hexadecimal digits.
///
/// Upper and lower case are both accepted, because a hash copied from a website is often upper case.
///
/// # Errors
///
/// [`ErrorCode::BadChecksum`] for any other prefix, a wrong length, or a non-hex character.
pub fn check_checksum(checksum: &str) -> Result<(), ErrorCode> {
    let hex = checksum
        .strip_prefix("sha256:")
        .or_else(|| checksum.strip_prefix("SHA256:"))
        .unwrap_or(checksum);

    if hex.len() == 64 && hex.chars().all(|character| character.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(ErrorCode::BadChecksum)
    }
}
