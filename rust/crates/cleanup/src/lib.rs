// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM cleanup engine (card V10-R2-01: `SafetyGuard`).
//!
//! The safety guard is the hard runtime veto for every cleanup rule. It is a data-driven
//! decision over a normalised Windows path: the rule's own roots are the only places it may
//! touch, and a static table refuses system folders, user document roots, FPM's own data,
//! credential-like names, reparse points and user-whitelisted paths. The C# build remains the
//! oracle (L31); deny/allow behaviour is checked with shared golden vectors in
//! `contracts/golden/fpm-cleanup/safety-guard.json` and property tests for path tricks.

#![forbid(unsafe_code)]

mod error;
mod roots;
mod safety;
mod tables;
mod windows_path;

pub use error::Error;
pub use safety::{NoWhitelist, SafetyGuard, SafetyVerdict, Whitelist};
