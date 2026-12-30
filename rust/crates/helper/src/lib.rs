// SPDX-License-Identifier: GPL-3.0-or-later
//! Elevated typed-command helper (card V10-R4-04).
//!
//! One launch accepts one JSON request line over a user-only named pipe, answers, and exits.
//! The client can never send a path, command line, executable, service name or feature name:
//! every action comes from a closed command set and fixed allow-lists in code. Client image
//! checking closes the same-user connection race recorded as AR-43.

#![forbid(unsafe_code)]

pub mod clean;
pub mod debloat;
pub mod dispatch;
pub mod hosts;
pub mod policy;
pub mod process_runner;
pub mod protocol;
#[cfg(windows)]
pub mod server;
