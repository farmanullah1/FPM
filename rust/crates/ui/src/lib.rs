// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme tokens, motion policy and accessibility helpers for the Rust port (card V10-R1-06).
//!
//! This crate is toolkit-agnostic: it holds the pure data and decisions (motion level,
//! WCAG contrast ratio, theme tokens) that both the Tauri shell and the audit tools consume.
//! No UI framework dependency lives here (law L30: `unsafe` only in `fpm-win`).

#![forbid(unsafe_code)]

mod contrast;
mod design;
mod motion;
mod tokens;

pub use contrast::{ContrastLevel, contrast_ratio, meets_contrast};
pub use design::{DESIGN_TOKENS_JSON, DesignError, check_contrast, parse_design_tokens};
pub use motion::{DurationPreset, MotionEnvironment, MotionKit, MotionLevel, MotionPolicy};
pub use tokens::{MotionTimings, Radius, Spacing, ThemeMode, TokenPair, Tokens, TypeScale};
