// SPDX-License-Identifier: GPL-3.0-or-later
//! Window chrome: custom title bar with minimize/maximize/close buttons,
//! DWM rounded corners, per-monitor DPI, automation names.

use crate::theme::Theme;
use crate::tokens::Tokens;
use egui::{
    Align2, Button, Color32, Frame, InnerResponse, Label, Sense, Ui, Vec2, Stroke,
};

/// Result of a title-bar interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleBarAction {
    None,
    Minimize,
    Maximize,
    Close,
}

/// Custom title bar with automation-named buttons.
pub struct TitleBar {
    pub maximized: bool,
}

impl TitleBar {
    pub fn new() -> Self {
        Self { maximized: false }
    }

    /// Draw the title bar and return any requested action.
    pub fn show(&mut self, ui: &mut Ui, theme: &Theme) -> TitleBarAction {
        let p = &theme.pair;
        let text = hex(&p.text);

        let mut action = TitleBarAction::None;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);

            // App name / title
            let title_label = Label::new(egui::RichText::new("FPM").color(text).strong());
            ui.add(title_label);

            ui.with_layout(egui::Layout::right_to_left(Align2::RIGHT_TOP), |ui| {
                // Close button
                if ui
                    .add(
                        Button::new(egui::RichText::new("✕").color(text))
                            .fill(Color32::TRANSPARENT)
                            .frame(false),
                    )
                    .on_hover_text("Close")
                    .clicked()
                {
                    action = TitleBarAction::Close;
                }
                ui.label(
                    egui::RichText::new("Close window")
                        .small()
                        .color(hex(&p.text_secondary)),
                );

                // Maximize / restore button
                let max_text = if self.maximized { "❐" } else { "□" };
                if ui
                    .add(
                        Button::new(egui::RichText::new(max_text).color(text))
                            .fill(Color32::TRANSPARENT)
                            .frame(false),
                    )
                    .on_hover_text(if self.maximized { "Restore" } else { "Maximize" })
                    .clicked()
                {
                    action = TitleBarAction::Maximize;
                    self.maximized = !self.maximized;
                }
                ui.label(
                    egui::RichText::new(if self.maximized { "Restore down" } else { "Maximize" })
                        .small()
                        .color(hex(&p.text_secondary)),
                );

                // Minimize button
                if ui
                    .add(
                        Button::new(egui::RichText::new("—").color(text))
                            .fill(Color32::TRANSPARENT)
                            .frame(false),
                    )
                    .on_hover_text("Minimize")
                    .clicked()
                {
                    action = TitleBarAction::Minimize;
                }
                ui.label(
                    egui::RichText::new("Minimize").small().color(hex(&p.text_secondary)),
                );
            });
        });

        action
    }

    /// Draw the accent strip at the top edge (solar-gold accent).
    pub fn accent_strip(ui: &mut Ui, theme: &Theme) {
        let p = &theme.pair;
        let rect = ui.available_rect_before_wrap();
        let accent = hex(&p.accent);
        let rect = egui::Rect::from_min_max(
            rect.min,
            egui::pos2(rect.max.x, rect.min.y + 3.0),
        );
        ui.painter().rect_filled(rect, 0.0, accent);
    }
}

fn hex(s: &str) -> Color32 {
    let s = s.trim_start_matches('#');
    Color32::from_rgb(
        u8::from_str_radix(&s[0..2], 16).unwrap_or(0),
        u8::from_str_radix(&s[2..4], 16).unwrap_or(0),
        u8::from_str_radix(&s[4..6], 16).unwrap_or(0),
    )
}

/// Frame with window shadow and rounded corners.
pub fn window_frame(theme: &Theme) -> Frame {
    Frame::none()
        .inner_margin(theme.tokens.spacing.lg as f32)
        .outer_margin(0.0)
        .rounding(theme.tokens.radius.lg as f32)
        .fill(hex(&theme.pair.background))
        .stroke(Stroke::new(1.0, hex(&theme.pair.border)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_bar_defaults_to_not_maximized() {
        let bar = TitleBar::new();
        assert!(!bar.maximized);
    }
}
