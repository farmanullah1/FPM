// SPDX-License-Identifier: GPL-3.0-or-later
//! Loads and validates the design tokens in `data/design/tokens.json`.

use serde::Deserialize;
use thiserror::Error;

use crate::contrast::{ContrastLevel, contrast_ratio};
use crate::tokens::{MotionTimings, Radius, Spacing, TokenPair, Tokens, TypeScale};

/// The shipped design token file (source of truth: `data/design/tokens.json`).
pub const DESIGN_TOKENS_JSON: &str = include_str!("../../../../data/design/tokens.json");

/// Errors from reading the design token file.
#[derive(Debug, Error)]
pub enum DesignError {
    /// The JSON text is not valid or does not match the token schema.
    #[error("design tokens JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
    /// The file has an unsupported `schema` value.
    #[error("unsupported design tokens schema version: {0}")]
    Schema(u32),
    /// A colour is not `#RRGGBB`.
    #[error("colour {value:?} for {field} is not #RRGGBB")]
    Colour {
        /// Token name.
        field: String,
        /// Offending value.
        value: String,
    },
    /// A numeric token is outside the range the theme structs can hold.
    #[error("token {field} is out of range: {value}")]
    Range {
        /// Token name.
        field: &'static str,
        /// Offending value.
        value: u64,
    },
    /// A documented text/background pair does not meet the WCAG ratio.
    #[error("{mode} pair {foreground} on {background} is {ratio:.2}:1, below {minimum:.1}:1")]
    Contrast {
        /// Theme name (`light` or `dark`).
        mode: &'static str,
        /// Foreground token name.
        foreground: &'static str,
        /// Background token name.
        background: &'static str,
        /// Measured contrast ratio.
        ratio: f64,
        /// Required ratio.
        minimum: f64,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DesignFile {
    schema: u32,
    #[allow(dead_code)]
    name: String,
    light: Colours,
    dark: Colours,
    spacing: SpacingFile,
    radius: RadiusFile,
    #[serde(rename = "type")]
    type_scale: TypeFile,
    motion: MotionFile,
    #[allow(dead_code)]
    breakpoints: Breakpoints,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Colours {
    accent: String,
    accent_hover: String,
    accent_active: String,
    surface: String,
    surface_hover: String,
    surface_active: String,
    background: String,
    text: String,
    text_secondary: String,
    text_disabled: String,
    border: String,
    border_focus: String,
    danger: String,
    danger_surface: String,
    warn: String,
    warn_surface: String,
    ok: String,
    ok_surface: String,
    rail: String,
    accent_soft: String,
    accent_text: String,
    link: String,
    track: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpacingFile {
    xs: u32,
    sm: u32,
    md: u32,
    lg: u32,
    xl: u32,
    xxl: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RadiusFile {
    sm: u32,
    md: u32,
    lg: u32,
    xl: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeFile {
    caption: u32,
    body: u32,
    heading: u32,
    title: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MotionFile {
    #[serde(rename = "fast_ms")]
    fast: u32,
    #[serde(rename = "base_ms")]
    base: u32,
    #[serde(rename = "slow_ms")]
    slow: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Breakpoints {
    #[allow(dead_code)]
    xs: u32,
    #[allow(dead_code)]
    sm: u32,
    #[allow(dead_code)]
    md: u32,
    #[allow(dead_code)]
    lg: u32,
}

fn is_hex_colour(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn checked_colour(mode: &str, field: &str, value: &str) -> Result<String, DesignError> {
    if is_hex_colour(value) {
        Ok(value.to_owned())
    } else {
        Err(DesignError::Colour {
            field: format!("{mode}.{field}"),
            value: value.to_owned(),
        })
    }
}

fn checked_u8(field: &'static str, value: u32) -> Result<u8, DesignError> {
    u8::try_from(value).map_err(|_| DesignError::Range {
        field,
        value: u64::from(value),
    })
}

fn checked_u16(field: &'static str, value: u32) -> Result<u16, DesignError> {
    u16::try_from(value).map_err(|_| DesignError::Range {
        field,
        value: u64::from(value),
    })
}

fn to_pair(mode: &str, c: &Colours) -> Result<TokenPair, DesignError> {
    let all = [
        ("accent", &c.accent),
        ("accent_hover", &c.accent_hover),
        ("accent_active", &c.accent_active),
        ("surface", &c.surface),
        ("surface_hover", &c.surface_hover),
        ("surface_active", &c.surface_active),
        ("background", &c.background),
        ("text", &c.text),
        ("text_secondary", &c.text_secondary),
        ("text_disabled", &c.text_disabled),
        ("border", &c.border),
        ("border_focus", &c.border_focus),
        ("danger", &c.danger),
        ("danger_surface", &c.danger_surface),
        ("warn", &c.warn),
        ("warn_surface", &c.warn_surface),
        ("ok", &c.ok),
        ("ok_surface", &c.ok_surface),
        ("rail", &c.rail),
        ("accent_soft", &c.accent_soft),
        ("accent_text", &c.accent_text),
        ("link", &c.link),
        ("track", &c.track),
    ];
    for (field, value) in all {
        checked_colour(mode, field, value)?;
    }
    Ok(TokenPair {
        accent: c.accent.clone(),
        background: c.background.clone(),
        surface: c.surface.clone(),
        text: c.text.clone(),
        text_secondary: c.text_secondary.clone(),
        text_disabled: c.text_disabled.clone(),
        border: c.border.clone(),
        warn: c.warn.clone(),
        danger: c.danger.clone(),
        rail: c.rail.clone(),
        accent_soft: c.accent_soft.clone(),
        accent_text: c.accent_text.clone(),
        link: c.link.clone(),
        track: c.track.clone(),
    })
}

/// Parse `tokens.json` text into [`Tokens`]. Unknown fields, a wrong schema,
/// non-`#RRGGBB` colours and out-of-range sizes are rejected.
///
/// # Errors
/// Returns [`DesignError`] when the JSON is invalid or a token is not valid.
pub fn parse_design_tokens(json: &str) -> Result<Tokens, DesignError> {
    let file: DesignFile = serde_json::from_str(json)?;
    if file.schema != 1 {
        return Err(DesignError::Schema(file.schema));
    }
    let light = to_pair("light", &file.light)?;
    let dark = to_pair("dark", &file.dark)?;
    Ok(Tokens {
        light,
        dark,
        spacing: Spacing {
            xs: checked_u8("spacing.xs", file.spacing.xs)?,
            sm: checked_u8("spacing.sm", file.spacing.sm)?,
            md: checked_u8("spacing.md", file.spacing.md)?,
            lg: checked_u8("spacing.lg", file.spacing.lg)?,
            xl: checked_u8("spacing.xl", file.spacing.xl)?,
            xxl: checked_u8("spacing.xxl", file.spacing.xxl)?,
        },
        radius: Radius {
            sm: checked_u8("radius.sm", file.radius.sm)?,
            md: checked_u8("radius.md", file.radius.md)?,
            lg: checked_u8("radius.lg", file.radius.lg)?,
            xl: checked_u8("radius.xl", file.radius.xl)?,
        },
        r#type: {
            let t = file.type_scale;
            TypeScale {
                caption: checked_u8("type.caption", t.caption)?,
                body: checked_u8("type.body", t.body)?,
                heading: checked_u8("type.heading", t.heading)?,
                title: checked_u8("type.title", t.title)?,
            }
        },
        motion: MotionTimings {
            fast_ms: checked_u16("motion.fast_ms", file.motion.fast)?,
            base_ms: checked_u16("motion.base_ms", file.motion.base)?,
            slow_ms: checked_u16("motion.slow_ms", file.motion.slow)?,
        },
        density: 1.0,
        font_scale: 1.0,
    })
}

/// Check the documented text/background pairs for both themes at WCAG AA body level.
///
/// # Errors
/// Returns [`DesignError::Contrast`] for the first pair below 4.5:1.
pub fn check_contrast(tokens: &Tokens) -> Result<(), DesignError> {
    for (mode, pair) in [("light", &tokens.light), ("dark", &tokens.dark)] {
        let pairs = [
            ("text", &pair.text, "surface", &pair.surface),
            ("text", &pair.text, "background", &pair.background),
            (
                "text_secondary",
                &pair.text_secondary,
                "surface",
                &pair.surface,
            ),
            (
                "text_secondary",
                &pair.text_secondary,
                "background",
                &pair.background,
            ),
            ("danger", &pair.danger, "surface", &pair.surface),
        ];
        for (fg_name, fg, bg_name, bg) in pairs {
            let Some(ratio) = contrast_ratio(fg, bg) else {
                return Err(DesignError::Colour {
                    field: format!("{mode}.{fg_name}/{bg_name}"),
                    value: format!("{fg}/{bg}"),
                });
            };
            let minimum = ContrastLevel::Body.minimum();
            if ratio < minimum {
                return Err(DesignError::Contrast {
                    mode,
                    foreground: fg_name,
                    background: bg_name,
                    ratio,
                    minimum,
                });
            }
        }
    }
    Ok(())
}
