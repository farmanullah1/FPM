// SPDX-License-Identifier: GPL-3.0-or-later
//! Core primitives for the Rust port (card V10-R1-01).
//!
//! This crate ports the small, dependency-free pieces of `PCManager.Core` that everything else
//! builds on: identity and author constants, application paths, path normalisation, redaction
//! and the hosts-file content transforms. The C# build remains the oracle (L31); behaviour is
//! checked with shared golden vectors (`contracts/golden/fpm-core/`) and unit tests.

#![forbid(unsafe_code)]

mod bytes;
mod error;
mod hosts;
mod identity;
mod paths;
mod redact;

pub use bytes::{format_bytes, format_delta};
pub use error::CoreError;
pub use hosts::{
    BEGIN_MARKER, END_MARKER, HostsDomainValidator, HostsFileContent, MAX_DOMAINS_PER_REQUEST,
};
pub use identity::{AppInfo, AuthorInfo, DevInstanceOptions, ThemeOption};
pub use paths::{AppPaths, normalize_path};
pub use redact::{RedactionContext, redact_path, redact_text};
