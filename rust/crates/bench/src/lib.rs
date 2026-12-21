// SPDX-License-Identifier: GPL-3.0-or-later
//! Benchmark fixtures and reference hot-path models for the Rust port (card V10-R0-04).
//!
//! These are harness-side reference implementations, not the product scanner. They measure the
//! cost of directory walking, metadata scanning, hashing and the 10,000-row scroll model on the
//! same machine as the C# baseline in `docs/dev/PERF_BASELINE.md`.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

/// One row step in the synthetic scroll model (logical pixels).
pub const ROW_HEIGHT_PX: u64 = 56;

/// Counts returned by a directory walk or metadata scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeStats {
    /// Number of regular files visited.
    pub files: u64,
    /// Number of directories visited.
    pub dirs: u64,
    /// Sum of file lengths in bytes.
    pub bytes: u64,
    /// Number of files whose extension matched the scan filter.
    pub matched: u64,
}

/// Walks `root` recursively with `std::fs::read_dir` and reads each file's metadata.
///
/// # Errors
///
/// Returns an I/O error when a directory cannot be read or a file's metadata cannot be read.
pub fn walk_tree(root: &Path) -> io::Result<TreeStats> {
    let mut stats = TreeStats {
        files: 0,
        dirs: 0,
        bytes: 0,
        matched: 0,
    };
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                stats.dirs += 1;
                stack.push(entry.path());
            } else if file_type.is_file() {
                let len = entry.metadata()?.len();
                stats.files += 1;
                stats.bytes += len;
            }
        }
    }
    Ok(stats)
}

/// Scans `root` like a cleanup scanner: metadata for each file, extension filter, byte total.
///
/// The extension match is ASCII case-insensitive and compares the extension without the dot.
///
/// # Errors
///
/// Returns an I/O error when a directory cannot be read or a file's metadata cannot be read.
pub fn scan_tree(root: &Path, allowed_extensions: &[&str]) -> io::Result<TreeStats> {
    let mut stats = TreeStats {
        files: 0,
        dirs: 0,
        bytes: 0,
        matched: 0,
    };
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                stats.dirs += 1;
                stack.push(entry.path());
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            let metadata = entry.metadata()?;
            stats.files += 1;
            stats.bytes += metadata.len();
            let extension = entry
                .path()
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if allowed_extensions
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(&extension))
            {
                stats.matched += 1;
            }
        }
    }
    Ok(stats)
}

/// Computes the SHA-256 digest of `path` with a 64 KiB read buffer.
///
/// # Errors
///
/// Returns an I/O error when the file cannot be opened or read.
pub fn sha256_file(path: &Path) -> io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}

/// Result of one full scroll-model pass over a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollPass {
    /// Number of simulated frames in the pass.
    pub frames: u64,
    /// Largest number of visible rows in a frame.
    pub max_visible: u64,
    /// Number of row positions that left the viewport during the pass.
    pub scrolled_out: u64,
    /// Last simulated vertical offset in pixels.
    pub last_offset: u64,
}

/// Pure model of a virtualized list scrolling from top to bottom in `step_px` jumps.
///
/// A frame's viewport covers `[offset, offset + viewport_px)` in row-height units. This measures
/// the per-frame index arithmetic only; it does not measure layout or rendering.
///
/// # Panics
///
/// Panics when `step_px` is zero.
#[must_use]
pub fn scroll_model(rows: u64, viewport_px: u64, step_px: u64) -> ScrollPass {
    assert!(step_px > 0, "step must advance the scroll offset");
    let total = rows.saturating_mul(ROW_HEIGHT_PX);
    let mut offset = 0_u64;
    let mut frames = 0_u64;
    let mut max_visible = 0_u64;
    let mut scrolled_out = 0_u64;
    let mut previous_start = 0_u64;
    loop {
        let start = (offset / ROW_HEIGHT_PX).min(rows);
        let end = (offset
            .saturating_add(viewport_px)
            .saturating_add(ROW_HEIGHT_PX - 1)
            / ROW_HEIGHT_PX)
            .min(rows);
        let visible = end.saturating_sub(start);
        if visible > max_visible {
            max_visible = visible;
        }
        if start > previous_start {
            scrolled_out = scrolled_out.saturating_add((start - previous_start).min(visible));
            previous_start = start;
        }
        frames += 1;
        if offset >= total {
            break;
        }
        offset = offset.saturating_add(step_px).min(total);
    }
    ScrollPass {
        frames,
        max_visible,
        scrolled_out,
        last_offset: offset,
    }
}

/// Creates a deterministic fixture tree under `root` for benchmark and test runs.
///
/// # Errors
///
/// Returns an I/O error when a directory or file cannot be created or written.
pub fn make_fixture(
    root: &Path,
    directories: usize,
    files_per_directory: usize,
    bytes_per_file: usize,
) -> io::Result<u64> {
    let payload = vec![b'x'; bytes_per_file];
    let mut total = 0_u64;
    for directory in 0..directories {
        let dir = root.join(format!("d{directory:03}"));
        fs::create_dir_all(&dir)?;
        for file in 0..files_per_directory {
            let path = dir.join(format!("f{file:04}.tmp"));
            let mut handle = File::create(&path)?;
            handle.write_all(&payload)?;
            total = total.saturating_add(u64::try_from(bytes_per_file).unwrap_or(0));
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    #[test]
    fn walk_and_scan_agree_on_fixture() {
        let dir = tempfile::tempdir().expect("temp dir");
        let total = make_fixture(dir.path(), 2, 3, 64).expect("fixture");
        assert_eq!(total, 384);
        let walked = walk_tree(dir.path()).expect("walk");
        assert_eq!(walked.files, 6);
        assert_eq!(walked.dirs, 2);
        assert_eq!(walked.bytes, 384);
        let scanned = scan_tree(dir.path(), &["TMP"]).expect("scan");
        assert_eq!(scanned.files, 6);
        assert_eq!(scanned.matched, 6);
        let none = scan_tree(dir.path(), &["log"]).expect("scan");
        assert_eq!(none.matched, 0);
    }

    #[test]
    fn sha256_matches_known_digest() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("abc.txt");
        fs::write(&path, b"abc").expect("write");
        let digest = sha256_file(&path).expect("hash");
        let mut hex = String::new();
        for byte in digest {
            write!(hex, "{byte:02x}").expect("hex write");
        }
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn scroll_model_covers_rows() {
        let pass = scroll_model(10_000, 900, 360);
        assert_eq!(pass.max_visible, 17);
        assert_eq!(pass.last_offset, 560_000);
        assert!(pass.frames > 1_500);
        assert!(pass.scrolled_out > 9_000);
    }

    #[test]
    #[should_panic(expected = "step must advance")]
    fn scroll_model_rejects_zero_step() {
        let _ = scroll_model(10_000, 900, 0);
    }
}
