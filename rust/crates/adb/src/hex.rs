// SPDX-License-Identifier: GPL-3.0-or-later
//! Lower-case hex encoding helper for SHA-256 digests.

use std::fmt::Write as _;

/// Encodes bytes as lower-case hex.
#[must_use]
pub(crate) fn encode(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}
