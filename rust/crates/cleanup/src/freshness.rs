// SPDX-License-Identifier: GPL-3.0-or-later
//! Plan freshness (card V10-R2-03), ported from C# `CleanupPlanFreshness`.
//!
//! An approval is a statement about the scan, not a licence to delete whatever is there later.
//! Before execution the row is measured again and a material change invalidates that row.

/// Minimum byte change that is always treated as material.
const MINIMUM_BYTE_TOLERANCE: u64 = 64 * 1024;
/// Fractional tolerance for ordinary log churn and filesystem rounding.
const FRACTIONAL_TOLERANCE: f64 = 0.05;
/// Minimum file-count change that is always treated as material.
const MINIMUM_FILE_TOLERANCE: u64 = 3;

/// True when a row changed materially between the scan and the moment of execution.
///
/// Mirrors `CleanupPlanFreshness.IsStale` in the C# oracle: a 0-byte/0-file baseline (an
/// inaccessible elevated target) is never stale, and the tolerances are 64 KiB or 5 % for
/// bytes and 3 files or 5 % for file counts.
#[must_use]
pub fn is_stale(
    expected_bytes: u64,
    expected_files: u32,
    actual_bytes: u64,
    actual_files: u32,
) -> bool {
    if expected_bytes == 0 && expected_files == 0 {
        return false;
    }

    // C# casts `expectedBytes * 0.05` (double) to long, truncating.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation
    )]
    let fractional_bytes = (expected_bytes as f64 * FRACTIONAL_TOLERANCE) as u64;
    let byte_tolerance = MINIMUM_BYTE_TOLERANCE.max(fractional_bytes);
    if expected_bytes.abs_diff(actual_bytes) > byte_tolerance {
        return true;
    }

    if expected_files == 0 {
        return false;
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation
    )]
    let fractional_files = (f64::from(expected_files) * FRACTIONAL_TOLERANCE).ceil() as u64;
    let file_tolerance = MINIMUM_FILE_TOLERANCE.max(fractional_files);

    u64::from(expected_files).abs_diff(u64::from(actual_files)) > file_tolerance
}
