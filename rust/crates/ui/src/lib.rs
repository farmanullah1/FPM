// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme tokens, motion policy and accessibility helpers for the Rust port (card V10-R1-06).
//!
//! This crate is toolkit-agnostic: it holds the pure data and decisions (motion level,
//! WCAG contrast ratio, theme tokens) that both the Tauri shell and the audit tools consume.
//! No UI framework dependency lives here (law L30: `unsafe` only in `fpm-win`).

#![forbid(unsafe_code)]

mod appearance;
mod contrast;
mod design;
mod motion;
mod theme;
mod tokens;

pub use appearance::{
    ACCENT_PRESETS, AccentPreset, AccentReport, AccentTheme, DARK_ACCENT_TEXT, DEFAULT_ACCENT,
    FONT_SCALE_MAX, FONT_SCALE_MIN, LIGHT_ACCENT_TEXT, WINDOW_MAX_HEIGHT, WINDOW_MAX_WIDTH,
    WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH, accent_passes, accent_text_for, accent_theme,
    check_accent, clamp_window_size, density_scale, is_hex_colour, validate_font_scale,
    validate_window_position, validate_window_size,
};
pub use contrast::{ContrastLevel, contrast_ratio, meets_contrast};
pub use design::{DESIGN_TOKENS_JSON, DesignError, check_contrast, parse_design_tokens};
pub use motion::{DurationPreset, MotionEnvironment, MotionKit, MotionLevel, MotionPolicy};
pub use theme::{
    DEFAULT_FPMTHEME_JSON, THEME_SCHEMA_JSON, ThemeDensity, ThemeError, ThemeFile, ThemeIconPack,
    ThemeModeName, ThemeMotion, ThemeWindow, parse_theme, validate_theme,
};
pub use tokens::{MotionTimings, Radius, Spacing, ThemeMode, TokenPair, Tokens, TypeScale};
