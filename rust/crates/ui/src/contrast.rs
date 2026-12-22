// SPDX-License-Identifier: GPL-3.0-or-later
//! WCAG 2.1 contrast helpers ported from `tools/contrast-check.ps1`.

/// Minimum contrast ratios from the gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContrastLevel {
    /// Body text: 4.5:1.
    Body,
    /// Large text / meaningful graphics: 3.0:1.
    Large,
}

impl ContrastLevel {
    /// The numeric minimum ratio for this level.
    #[must_use]
    pub fn minimum(self) -> f64 {
        match self {
            Self::Body => 4.5,
            Self::Large => 3.0,
        }
    }
}

/// Relative luminance of an sRGB channel value in 0..=255.
fn channel_luminance(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative luminance of a `#RRGGBB` (or `#AARRGGBB`) colour.
///
/// Returns `None` when the hex is not a supported colour.
#[must_use]
pub fn relative_luminance(hex: &str) -> Option<f64> {
    let value = hex.trim().trim_start_matches('#');
    let rgb = if value.len() == 8 {
        &value[2..]
    } else if value.len() == 6 {
        value
    } else {
        return None;
    };
    if rgb.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&rgb[0..2], 16).ok()?;
    let g = u8::from_str_radix(&rgb[2..4], 16).ok()?;
    let b = u8::from_str_radix(&rgb[4..6], 16).ok()?;
    let lr = channel_luminance(r);
    let lg = channel_luminance(g);
    let lb = channel_luminance(b);
    Some(0.2126 * lr + 0.7152 * lg + 0.0722 * lb)
}

/// Contrast ratio between two `#RRGGBB` colours (always >= 1.0).
#[must_use]
pub fn contrast_ratio(foreground: &str, background: &str) -> Option<f64> {
    let a = relative_luminance(foreground)?;
    let b = relative_luminance(background)?;
    let lighter = a.max(b);
    let darker = a.min(b);
    Some((lighter + 0.05) / (darker + 0.05))
}

/// Whether a foreground/background pair meets the given level.
#[must_use]
pub fn meets_contrast(foreground: &str, background: &str, level: ContrastLevel) -> bool {
    contrast_ratio(foreground, background).is_some_and(|ratio| ratio >= level.minimum())
}
