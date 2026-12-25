// SPDX-License-Identifier: GPL-3.0-or-later
//! Byte size formatting ported from C# `PCManager.Core.Formatting.ByteFormatter` (cards V10-R2-02,
//! V10-R3-01).

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// Formats a byte count with binary units: `0 B`, `1.5 KB`, `-2 KB`.
///
/// The `f64` conversion mirrors the C# `ByteFormatter` (`double` value), so rounding matches
/// the oracle for every value the formatter is used with.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn format_bytes(bytes: i64) -> String {
    let mut value = bytes.unsigned_abs() as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let sign = if bytes < 0 { "-" } else { "" };
    if unit == 0 {
        format!("{sign}{value:.0} {}", UNITS[unit])
    } else {
        let rounded = format!("{value:.2}");
        let trimmed = rounded.trim_end_matches('0').trim_end_matches('.');
        format!("{sign}{trimmed} {}", UNITS[unit])
    }
}

/// Formats a signed change, always showing the direction: `+1 KB`, `-2 KB`, `+0 B`.
#[must_use]
pub fn format_delta(bytes: i64) -> String {
    if bytes >= 0 {
        format!("+{}", format_bytes(bytes))
    } else {
        format_bytes(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::{format_bytes, format_delta};

    #[test]
    fn formats_binary_units_and_delta_signs() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1_048_576), "1 MB");
        assert_eq!(format_bytes(1023 * 1024), "1023 KB");
        assert_eq!(format_bytes(-2048), "-2 KB");
        assert_eq!(format_delta(0), "+0 B");
        assert_eq!(format_delta(1024), "+1 KB");
        assert_eq!(format_delta(-1024), "-1 KB");
        assert_eq!(format_delta(i64::MIN), "-8388608 TB");
    }
}
