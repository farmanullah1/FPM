// SPDX-License-Identifier: GPL-3.0-or-later
//! `.fpmtheme` file loader and validator (card V10-R1-09, `data/design/theme.schema.json`).

use std::collections::BTreeSet;

use serde::Deserialize;
use thiserror::Error;

use crate::appearance::{FONT_SCALE_MAX, FONT_SCALE_MIN, is_hex_colour};

/// The shipped default theme file (`data/design/default.fpmtheme`).
pub const DEFAULT_FPMTHEME_JSON: &str = include_str!("../../../../data/design/default.fpmtheme");
/// The shipped JSON Schema for `.fpmtheme` files (`data/design/theme.schema.json`).
pub const THEME_SCHEMA_JSON: &str = include_str!("../../../../data/design/theme.schema.json");

/// Mode values allowed in a `.fpmtheme` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeModeName {
    /// Light theme.
    Light,
    /// Dark theme.
    Dark,
    /// Follow Windows.
    System,
    /// High-contrast palette.
    HighContrast,
}

/// Density values allowed in a `.fpmtheme` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeDensity {
    /// Compact spacing.
    Compact,
    /// Standard spacing.
    Standard,
    /// Roomy spacing.
    Roomy,
}

/// Motion values allowed in a `.fpmtheme` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMotion {
    /// Full motion.
    Full,
    /// Reduced motion.
    Reduced,
    /// No motion.
    Off,
}

/// Icon pack values allowed in a `.fpmtheme` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ThemeIconPack {
    /// 3D icons (default).
    #[serde(rename = "3d")]
    ThreeD,
    /// Flat icons.
    #[serde(rename = "flat")]
    Flat,
    /// Outline icons.
    #[serde(rename = "outline")]
    Outline,
}

/// Window section of a `.fpmtheme` file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeWindow {
    /// Default width (`360..=3840`).
    pub width: Option<u32>,
    /// Default height (`480..=2160`).
    pub height: Option<u32>,
    /// Remember the last window size and position.
    pub remember_last: Option<bool>,
}

/// A parsed `.fpmtheme` file (matching `data/design/theme.schema.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeFile {
    /// Schema version (must be `1`).
    pub schema: u32,
    /// Theme name (`1..=40` characters).
    pub name: String,
    /// Colour mode.
    pub mode: ThemeModeName,
    /// Accent colour `#RRGGBB`.
    pub accent: String,
    /// Optional surface override `#RRGGBB`.
    pub surface: Option<String>,
    /// Optional text override `#RRGGBB`.
    pub text: Option<String>,
    /// Optional density.
    pub density: Option<ThemeDensity>,
    /// Optional font scale (`0.8..=1.5`).
    pub font_scale: Option<f64>,
    /// Optional corner radius (`0..=24`).
    pub radius: Option<u32>,
    /// Optional motion setting.
    pub motion: Option<ThemeMotion>,
    /// Optional icon pack.
    pub icon_pack: Option<ThemeIconPack>,
    /// Optional window defaults.
    pub window: Option<ThemeWindow>,
    /// Optional ordered Home card ids (`<= 24`, unique).
    pub home_cards: Option<Vec<String>>,
}

/// Errors from parsing or validating a `.fpmtheme` file.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ThemeError {
    /// The JSON is invalid or has an unknown field.
    #[error("theme JSON is invalid: {0}")]
    Json(String),
    /// The schema number is not supported.
    #[error("unsupported theme schema version: {0}")]
    Schema(u32),
    /// A field failed a schema rule.
    #[error("theme field {field} is invalid: {reason}")]
    Field {
        /// Field name.
        field: &'static str,
        /// Plain reason.
        reason: String,
    },
}

fn field_error(field: &'static str, reason: impl Into<String>) -> ThemeError {
    ThemeError::Field {
        field,
        reason: reason.into(),
    }
}

/// Parses and validates a `.fpmtheme` JSON file against the rules in `theme.schema.json`.
///
/// # Errors
///
/// Returns [`ThemeError`] when the JSON is invalid, the schema is not `1`, a colour is not
/// `#RRGGBB`, or a value is outside the schema range.
pub fn parse_theme(json: &str) -> Result<ThemeFile, ThemeError> {
    let file: ThemeFile =
        serde_json::from_str(json).map_err(|error| ThemeError::Json(error.to_string()))?;
    validate_theme(&file)?;
    Ok(file)
}

/// Validates an already-parsed theme file.
///
/// # Errors
///
/// Returns [`ThemeError`] when any schema rule fails.
pub fn validate_theme(file: &ThemeFile) -> Result<(), ThemeError> {
    if file.schema != 1 {
        return Err(ThemeError::Schema(file.schema));
    }
    let name_len = file.name.chars().count();
    if !(1..=40).contains(&name_len) {
        return Err(field_error("name", "must be 1 to 40 characters"));
    }
    if !is_hex_colour(&file.accent) {
        return Err(field_error("accent", "must be #RRGGBB"));
    }
    for (field, value) in [("surface", &file.surface), ("text", &file.text)] {
        if let Some(colour) = value
            && !is_hex_colour(colour)
        {
            return Err(field_error(field, "must be #RRGGBB"));
        }
    }
    if let Some(scale) = file.font_scale {
        let percent = (scale * 100.0).round();
        if !scale.is_finite()
            || !(0.8..=1.5).contains(&scale)
            || !(f64::from(FONT_SCALE_MIN)..=f64::from(FONT_SCALE_MAX)).contains(&percent)
        {
            return Err(field_error("font_scale", "must be between 0.8 and 1.5"));
        }
    }
    if let Some(radius) = file.radius
        && radius > 24
    {
        return Err(field_error("radius", "must be between 0 and 24"));
    }
    if let Some(window) = &file.window {
        if let Some(width) = window.width
            && !(360..=3840).contains(&width)
        {
            return Err(field_error("window.width", "must be between 360 and 3840"));
        }
        if let Some(height) = window.height
            && !(480..=2160).contains(&height)
        {
            return Err(field_error("window.height", "must be between 480 and 2160"));
        }
    }
    if let Some(cards) = &file.home_cards {
        let mut seen = BTreeSet::new();
        if cards.len() > 24 {
            return Err(field_error("home_cards", "must have at most 24 entries"));
        }
        if !cards.iter().all(|card| seen.insert(card.as_str())) {
            return Err(field_error("home_cards", "entries must be unique"));
        }
    }
    Ok(())
}
