// SPDX-License-Identifier: GPL-3.0-or-later
//! Appearance values and the accent contrast gate (card V10-R1-09, plan §23).
//!
//! Accent colours are checked with WCAG AA at save time: the button text colour must reach
//! 4.5:1 on the accent and on its derived hover and active shades for both themes. A failing
//! colour is reported as "Hard to read" and is rejected before it is saved.

use crate::contrast::{ContrastLevel, contrast_ratio};

/// Solar-gold default accent (`data/design/tokens.json`).
pub const DEFAULT_ACCENT: &str = "#F5A300";
/// Dark text used on light accents (matches the token `accent-text`).
pub const DARK_ACCENT_TEXT: &str = "#121212";
/// White text used on dark accents.
pub const LIGHT_ACCENT_TEXT: &str = "#FFFFFF";
/// Minimum font scale percentage (80 %).
pub const FONT_SCALE_MIN: u16 = 80;
/// Maximum font scale percentage (150 %).
pub const FONT_SCALE_MAX: u16 = 150;
/// Minimum window width in logical pixels.
pub const WINDOW_MIN_WIDTH: f64 = 360.0;
/// Maximum window width in logical pixels.
pub const WINDOW_MAX_WIDTH: f64 = 3840.0;
/// Minimum window height in logical pixels.
pub const WINDOW_MIN_HEIGHT: f64 = 480.0;
/// Maximum window height in logical pixels.
pub const WINDOW_MAX_HEIGHT: f64 = 2160.0;

/// A named accent preset shown on the Appearance page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentPreset {
    /// Stable id (`solar-gold`, `ocean`, …).
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Base colour as `#RRGGBB`.
    pub hex: &'static str,
}

/// Built-in accent presets. Every preset passes [`check_accent`] (covered by tests).
pub const ACCENT_PRESETS: &[AccentPreset] = &[
    AccentPreset {
        id: "solar-gold",
        name: "Solar gold",
        hex: "#F5A300",
    },
    AccentPreset {
        id: "ocean",
        name: "Ocean blue",
        hex: "#0078D4",
    },
    AccentPreset {
        id: "emerald",
        name: "Emerald",
        hex: "#107C10",
    },
    AccentPreset {
        id: "violet",
        name: "Violet",
        hex: "#8764B8",
    },
    AccentPreset {
        id: "teal",
        name: "Teal",
        hex: "#008272",
    },
    AccentPreset {
        id: "crimson",
        name: "Crimson",
        hex: "#D13438",
    },
    AccentPreset {
        id: "slate",
        name: "Slate",
        hex: "#5C6BC0",
    },
];

/// Accent-derived colours applied to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccentTheme {
    /// Normalised `#RRGGBB` accent.
    pub accent: String,
    /// Hover shade.
    pub accent_hover: String,
    /// Active/pressed shade.
    pub accent_active: String,
    /// Text colour on top of the accent (`#121212` or `#FFFFFF`).
    pub accent_text: String,
}

/// Result of the accent contrast gate.
#[derive(Debug, Clone, PartialEq)]
pub struct AccentReport {
    /// True when the accent and its derived shades pass WCAG AA (4.5:1).
    pub ok: bool,
    /// Derived theme colours (solar gold fallback when the input is not `#RRGGBB`).
    pub theme: AccentTheme,
    /// Lowest text contrast ratio across accent, hover and active.
    pub ratio: f64,
    /// Empty when `ok`; otherwise the plain reason shown to the user.
    pub reason: String,
}

/// Whether `text` is a `#RRGGBB` colour.
#[must_use]
pub fn is_hex_colour(text: &str) -> bool {
    text.len() == 7
        && text.starts_with('#')
        && text[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn channels(hex: &str) -> Option<(u8, u8, u8)> {
    if !is_hex_colour(hex) {
        return None;
    }
    let r = u8::from_str_radix(&hex[1..3], 16).ok()?;
    let g = u8::from_str_radix(&hex[3..5], 16).ok()?;
    let b = u8::from_str_radix(&hex[5..7], 16).ok()?;
    Some((r, g, b))
}

fn to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped to 0..=255.
fn rounded_channel(value: f64) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

fn mix(hex: &str, target: u8, fraction: f64) -> String {
    let Some((r, g, b)) = channels(hex) else {
        return hex.to_ascii_uppercase();
    };
    let blend = |channel: u8| -> u8 {
        let value = f64::from(channel) + (f64::from(target) - f64::from(channel)) * fraction;
        rounded_channel(value)
    };
    to_hex(blend(r), blend(g), blend(b))
}

/// Picks dark or white text for `accent`, whichever has the higher contrast ratio.
#[must_use]
pub fn accent_text_for(accent: &str) -> Option<&'static str> {
    let dark = contrast_ratio(accent, DARK_ACCENT_TEXT)?;
    let light = contrast_ratio(accent, LIGHT_ACCENT_TEXT)?;
    if dark >= light {
        Some(DARK_ACCENT_TEXT)
    } else {
        Some(LIGHT_ACCENT_TEXT)
    }
}

/// Builds the accent, hover, active and text colours for a valid `#RRGGBB` accent.
///
/// Hover and active shades move away from the text colour so contrast never drops on press.
#[must_use]
pub fn accent_theme(accent: &str) -> Option<AccentTheme> {
    if !is_hex_colour(accent) {
        return None;
    }
    let upper = accent.to_ascii_uppercase();
    let text = accent_text_for(&upper)?;
    let (hover, active) = if text == DARK_ACCENT_TEXT {
        (mix(&upper, 255, 0.12), mix(&upper, 0, 0.12))
    } else {
        (mix(&upper, 0, 0.10), mix(&upper, 0, 0.20))
    };
    Some(AccentTheme {
        accent: upper,
        accent_hover: hover,
        accent_active: active,
        accent_text: text.to_owned(),
    })
}

/// Runs the contrast gate for an accent colour.
#[must_use]
pub fn check_accent(input: &str) -> AccentReport {
    let trimmed = input.trim();
    let Some(theme) = accent_theme(trimmed) else {
        let fallback = accent_theme(DEFAULT_ACCENT).unwrap_or(AccentTheme {
            accent: DEFAULT_ACCENT.to_owned(),
            accent_hover: DEFAULT_ACCENT.to_owned(),
            accent_active: DEFAULT_ACCENT.to_owned(),
            accent_text: DARK_ACCENT_TEXT.to_owned(),
        });
        return AccentReport {
            ok: false,
            theme: fallback,
            ratio: 0.0,
            reason: "Use a colour like #F5A300.".to_owned(),
        };
    };
    let minimum = ContrastLevel::Body.minimum();
    let mut lowest = f64::MAX;
    for shade in [
        theme.accent.clone(),
        theme.accent_hover.clone(),
        theme.accent_active.clone(),
    ] {
        let Some(ratio) = contrast_ratio(&theme.accent_text, &shade) else {
            return AccentReport {
                ok: false,
                theme,
                ratio: 0.0,
                reason: "Use a colour like #F5A300.".to_owned(),
            };
        };
        if ratio < lowest {
            lowest = ratio;
        }
    }
    if lowest < minimum {
        return AccentReport {
            ok: false,
            theme,
            ratio: lowest,
            reason: format!("Hard to read: contrast ratio {lowest:.1}:1 is below {minimum:.1}:1."),
        };
    }
    AccentReport {
        ok: true,
        theme,
        ratio: lowest,
        reason: String::new(),
    }
}

/// Validates a font scale percentage (`80..=150`).
///
/// # Errors
///
/// Returns a plain message when the value is out of range.
pub fn validate_font_scale(percent: u16) -> Result<(), String> {
    if (FONT_SCALE_MIN..=FONT_SCALE_MAX).contains(&percent) {
        Ok(())
    } else {
        Err(format!(
            "Font scale must be between {FONT_SCALE_MIN}% and {FONT_SCALE_MAX}%."
        ))
    }
}

/// Validates and clamps a window size; returns `(width, height)`.
///
/// # Errors
///
/// Returns a plain message when the width or height is outside the allowed range or not finite.
pub fn validate_window_size(width: f64, height: f64) -> Result<(f64, f64), String> {
    if !width.is_finite() || !height.is_finite() {
        return Err("Window size must be a number.".to_owned());
    }
    if !(WINDOW_MIN_WIDTH..=WINDOW_MAX_WIDTH).contains(&width) {
        return Err(format!(
            "Window width must be between {WINDOW_MIN_WIDTH:.0} and {WINDOW_MAX_WIDTH:.0}."
        ));
    }
    if !(WINDOW_MIN_HEIGHT..=WINDOW_MAX_HEIGHT).contains(&height) {
        return Err(format!(
            "Window height must be between {WINDOW_MIN_HEIGHT:.0} and {WINDOW_MAX_HEIGHT:.0}."
        ));
    }
    Ok((width.round(), height.round()))
}

/// Validates a window position (`None` means centered). Positions must be finite and sane.
///
/// # Errors
///
/// Returns a plain message when a coordinate is not finite or out of range.
pub fn validate_window_position(x: Option<f64>, y: Option<f64>) -> Result<(), String> {
    let limit = 100_000.0;
    for value in [x, y].into_iter().flatten() {
        if !value.is_finite() || value.abs() > limit {
            return Err("Window position must be a number within -100000 and 100000.".to_owned());
        }
    }
    Ok(())
}

/// Density spacing multiplier: compact 0.9, standard 1.0, roomy 1.1.
#[must_use]
pub fn density_scale(density: &str) -> f64 {
    match density {
        "compact" => 0.9,
        "roomy" => 1.1,
        _ => 1.0,
    }
}

/// Clamps a saved window size into the supported range (for startup restore).
#[must_use]
pub fn clamp_window_size(width: f64, height: f64) -> (f64, f64) {
    let w = if width.is_finite() && width > 0.0 {
        width.clamp(WINDOW_MIN_WIDTH, WINDOW_MAX_WIDTH)
    } else {
        1100.0
    };
    let h = if height.is_finite() && height > 0.0 {
        height.clamp(WINDOW_MIN_HEIGHT, WINDOW_MAX_HEIGHT)
    } else {
        720.0
    };
    (w.round(), h.round())
}

/// True when an accent passes the gate (helper for callers that only need a yes/no answer).
#[must_use]
pub fn accent_passes(input: &str) -> bool {
    check_accent(input).ok
}
