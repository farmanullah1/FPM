// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme tokens and mode (ported from `data/design/default.fpmtheme` and the XAML themes).

/// Theme mode stored in settings (matches C# `ThemeOption` integer values).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// Product default theme.
    Default = 0,
    /// Light theme.
    Light = 1,
    /// Dark theme.
    Dark = 2,
    /// Follow the operating system.
    #[default]
    System = 3,
    /// High contrast.
    HighContrast = 4,
}

/// Resolved theme tokens (colours as `#RRGGBB` strings, sizes in logical pixels).
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTokens {
    /// Accent colour.
    pub accent: String,
    /// Surface (backdrop) colour.
    pub surface_0: String,
    /// Card surface colour.
    pub surface_1: String,
    /// Raised surface colour.
    pub surface_2: String,
    /// Body text colour.
    pub text: String,
    /// Density multiplier (compact 0.9, standard 1.0, roomy 1.1).
    pub density: f32,
    /// Font scale (0.8..=1.5).
    pub font_scale: f32,
    /// Corner radius in logical pixels.
    pub radius: u8,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self {
            accent: "#F5A300".to_owned(),
            surface_0: "#F2F2F2".to_owned(),
            surface_1: "#FFFFFF".to_owned(),
            surface_2: "#FAFAFA".to_owned(),
            text: "#1F1F1F".to_owned(),
            density: 1.0,
            font_scale: 1.0,
            radius: 10,
        }
    }
}

impl ThemeTokens {
    /// Solar-gold defaults matching `data/design/default.fpmtheme`.
    #[must_use]
    pub fn solar_gold() -> Self {
        Self::default()
    }
}
