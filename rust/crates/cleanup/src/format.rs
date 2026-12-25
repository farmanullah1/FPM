// SPDX-License-Identifier: GPL-3.0-or-later
//! Byte size formatting moved to `fpm-core` in card V10-R3-01 so other system crates share one
//! implementation of C# `PCManager.Core.Formatting.ByteFormatter`.

pub use fpm_core::{format_bytes, format_delta};
