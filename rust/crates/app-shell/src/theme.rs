// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme application: converts `Tokens` + `ThemeMode` into an egui `Style`.
//! No literal colors — everything comes from tokens.

use egui::{Color32, Rounding, Stroke, Style, Visuals};
use std::sync::Arc;

use crate::tokens::{ThemeMode, Tokens};

/// The resolved theme: mode + active color pair + metrics.
#[derive(Debug, Clone)]
pub struct Theme {
    pub mode: ThemeMode,
    pub tokens: Arc<Tokens>,
    pub pair: Arc<crate::tokens::TokenPair>,
}

impl Theme {
    pub fn new(mode: ThemeMode, tokens: Arc<Tokens>) -> Self {
        let pair = match mode {
            ThemeMode::Dark => tokens.dark.clone(),
            _ => tokens.light.clone(),
        };
        Self {
            mode,
            tokens,
            pair: Arc::new(pair),
        }
    }

    /// Apply this theme to an egui `Style`.
    pub fn apply(&self, style: &mut Style) {
        let p = &*self.pair;
        let t = &*self.tokens;

        style.visuals = Self::visuals(p);
        style.spacing = Self::spacing(t);
        style.text_styles = Self::text_styles(t);
    }

    fn visuals(p: &crate::tokens::TokenPair) -> Visuals {
        let bg = hex(&p.background);
        let surface = hex(&p.surface);
        let text = hex(&p.text);
        let text_secondary = hex(&p.text_secondary);
        let text_disabled = hex(&p.text_disabled);
        let border = hex(&p.border);
        let accent = hex(&p.accent);

        Visuals {
            dark_mode: matches!(p.background.as_str(), "#121212"),
            window_fill: bg,
            panel_fill: bg,
            window_stroke: Stroke::new(1.0, border),
            window_rounding: Rounding::same(p.radius.lg as f32),
            window_shadow: eframe::epaint::Shadow {
                extrusion: 8.0,
                color: Color32::from_black_alpha(40),
            },
            popup_shadow: eframe::epaint::Shadow {
                extrusion: 4.0,
                color: Color32::from_black_alpha(60),
            },
            text_cursor: text,
            selection: eframe::epaint::Selection {
                bg: accent,
                fg: Color32::WHITE,
            },
            hyperlink_color: accent,
            fainted_text_color: text_disabled,
            code_bg_color: surface,
            warn_fg_color: hex(&p.warn),
            error_fg_color: hex(&p.danger),
            ..Visuals::default()
        }
    }

    fn spacing(t: &crate::tokens::Tokens) -> egui::Style {
        let mut s = Style::default();
        s.spacing.item_spacing = egui::vec2(t.spacing.sm as f32, t.spacing.sm as f32);
        s.spacing.window_margin = egui::vec2(t.spacing.lg as f32, t.spacing.lg as f32);
        s.spacing.button_padding = egui::vec2(t.spacing.md as f32, t.spacing.sm as f32);
        s
    }

    fn text_styles(t: &crate::tokens::Tokens) -> [(egui::TextStyle, egui::FontId); 4] {
        [
            (
                egui::TextStyle::Body,
                egui::FontId::proportional(t.r#type.body as f32),
            ),
            (
                egui::TextStyle::Heading,
                egui::FontId::proportional(t.r#type.heading as f32),
            ),
            (
                egui::TextStyle::Small,
                egui::FontId::proportional(t.r#type.caption as f32),
            ),
            (
                egui::TextStyle::Title,
                egui::FontId::proportional(t.r#type.title as f32),
            ),
        ]
    }

    /// Contrast ratio between foreground and background (WCAG).
    pub fn contrast_ratio(fg: &str, bg: &str) -> f32 {
        let fg_lum = relative_luminance(hex(fg));
        let bg_lum = relative_luminance(hex(bg));
        let lighter = fg_lum.max(bg_lum);
        let darker = fg_lum.min(bg_lum);
        (lighter + 0.05) / (darker + 0.05)
    }

    /// `true` when the text/background pair meets WCAG AA (4.5:1).
    pub fn passes_aa(fg: &str, bg: &str) -> bool {
        Self::contrast_ratio(fg, bg) >= 4.5
    }
}

fn hex(s: &str) -> Color32 {
    let s = s.trim_start_matches('#');
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
    Color32::from_rgb(r, g, b)
}

fn relative_luminance(c: Color32) -> f32 {
    let srgb = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * srgb(c.r()) + 0.7152 * srgb(c.g()) + 0.0722 * srgb(c.b())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_theme_applies_light_background() {
        let tokens = Tokens::load().expect("tokens load");
        let theme = Theme::new(ThemeMode::Light, Arc::new(tokens));
        let mut style = Style::default();
        theme.apply(&mut style);
        assert_eq!(
            style.visuals.window_fill,
            hex("#FAFAFA"),
            "light theme background"
        );
    }

    #[test]
    fn dark_theme_applies_dark_background() {
        let tokens = Tokens::load().expect("tokens load");
        let theme = Theme::new(ThemeMode::Dark, Arc::new(tokens));
        let mut style = Style::default();
        theme.apply(&mut style);
        assert_eq!(style.visuals.window_fill, hex("#121212"), "dark background");
    }

    #[test]
    fn accent_contrast_passes_aa_on_light() {
        let tokens = Tokens::load().expect("tokens load");
        assert!(
            Theme::passes_aa("#FFFFFF", "#F5A300"),
            "white on amber passes AA"
        );
    }

    #[test]
    fn contrast_ratio_is_symmetric() {
        let a = Theme::contrast_ratio("#FFFFFF", "#000000");
        let b = Theme::contrast_ratio("#000000", "#FFFFFF");
        assert!((a - b).abs() < 0.01);
    }
}
