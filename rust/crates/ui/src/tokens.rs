// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme tokens and mode (ported from `data/design/default.fpmtheme` and the XAML themes).
//! Mirrors `data/design/tokens.json`: Light/Dark color pairs, spacing, radius, type scale,
//! motion timings, density and font scale.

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

impl ThemeMode {
    /// Human-readable label for the mode.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
            Self::HighContrast => "High contrast",
        }
    }
}

/// A resolved Light/Dark color pair.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenPair {
    /// Accent colour for primary actions and highlights.
    pub accent: String,
    /// Page backdrop colour.
    pub background: String,
    /// Card surface colour.
    pub surface: String,
    /// Primary text colour.
    pub text: String,
    /// Secondary text colour.
    pub text_secondary: String,
    /// Disabled text colour.
    pub text_disabled: String,
    /// Border and divider colour.
    pub border: String,
    /// Warning colour.
    pub warn: String,
    /// Danger colour.
    pub danger: String,
    /// Navigation rail backdrop.
    pub rail: String,
    /// Soft accent surface.
    pub accent_soft: String,
    /// Text on the accent surface.
    pub accent_text: String,
    /// Link text colour.
    pub link: String,
    /// Progress and slider track.
    pub track: String,
}

/// Spacing values in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spacing {
    /// Extra-small spacing (4 px).
    pub xs: u8,
    /// Small spacing (8 px).
    pub sm: u8,
    /// Medium spacing (12 px).
    pub md: u8,
    /// Large spacing (16 px).
    pub lg: u8,
    /// Extra-large spacing (24 px).
    pub xl: u8,
    /// Double extra-large spacing (32 px).
    pub xxl: u8,
}

/// Corner radius values in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Radius {
    /// Small radius (4 px).
    pub sm: u8,
    /// Medium radius (8 px).
    pub md: u8,
    /// Large radius (10 px).
    pub lg: u8,
    /// Extra-large radius (16 px).
    pub xl: u8,
}

/// Text size scale in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeScale {
    /// Caption size (11 px).
    pub caption: u8,
    /// Body text size (13 px).
    pub body: u8,
    /// Heading size (16 px).
    pub heading: u8,
    /// Title size (20 px).
    pub title: u8,
}

/// Motion timings in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionTimings {
    /// Fast micro-feedback duration (120 ms).
    pub fast_ms: u16,
    /// Standard transition duration (200 ms).
    pub base_ms: u16,
    /// Slow transition duration (320 ms).
    pub slow_ms: u16,
}

/// Resolved theme tokens (colours as `#RRGGBB` strings, sizes in logical pixels).
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    /// Light theme color pair.
    pub light: TokenPair,
    /// Dark theme color pair.
    pub dark: TokenPair,
    /// Spacing values.
    pub spacing: Spacing,
    /// Corner radius values.
    pub radius: Radius,
    /// Text type scale.
    pub r#type: TypeScale,
    /// Motion timings.
    pub motion: MotionTimings,
    /// Density multiplier (compact 0.9, standard 1.0, roomy 1.1).
    pub density: f32,
    /// Font scale (0.8..=1.5).
    pub font_scale: f32,
}

impl Default for Tokens {
    fn default() -> Self {
        Self::solar_gold()
    }
}

impl Tokens {
    /// Solar-gold defaults matching `data/design/tokens.json` and `data/design/default.fpmtheme`.
    #[must_use]
    pub fn solar_gold() -> Self {
        Self {
            light: TokenPair {
                accent: "#F59E0B".to_owned(),
                background: "#F7F6F2".to_owned(),
                surface: "#FFFFFF".to_owned(),
                text: "#18181B".to_owned(),
                text_secondary: "#57534E".to_owned(),
                text_disabled: "#999999".to_owned(),
                border: "#EAE6DC".to_owned(),
                warn: "#B45309".to_owned(),
                danger: "#B91C1C".to_owned(),
                rail: "#F7F6F2".to_owned(),
                accent_soft: "#FEF3C7".to_owned(),
                accent_text: "#18181B".to_owned(),
                link: "#B45309".to_owned(),
                track: "#F1EDE2".to_owned(),
            },
            dark: TokenPair {
                accent: "#FACC15".to_owned(),
                background: "#121214".to_owned(),
                surface: "#1C1C1F".to_owned(),
                text: "#F9FAFB".to_owned(),
                text_secondary: "#C8C5BE".to_owned(),
                text_disabled: "#666666".to_owned(),
                border: "#3B3730".to_owned(),
                warn: "#FBBF24".to_owned(),
                danger: "#F87171".to_owned(),
                rail: "#171719".to_owned(),
                accent_soft: "#3A3016".to_owned(),
                accent_text: "#18181B".to_owned(),
                link: "#FACC15".to_owned(),
                track: "#3F3F46".to_owned(),
            },
            spacing: Spacing {
                xs: 4,
                sm: 8,
                md: 12,
                lg: 16,
                xl: 24,
                xxl: 32,
            },
            radius: Radius {
                sm: 4,
                md: 8,
                lg: 10,
                xl: 16,
            },
            r#type: TypeScale {
                caption: 11,
                body: 13,
                heading: 16,
                title: 20,
            },
            motion: MotionTimings {
                fast_ms: 120,
                base_ms: 200,
                slow_ms: 320,
            },
            density: 1.0,
            font_scale: 1.0,
        }
    }
}
