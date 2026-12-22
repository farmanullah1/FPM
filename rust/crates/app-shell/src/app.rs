// SPDX-License-Identifier: GPL-3.0-or-later
//! AppShell — the eframe application: state → view(state), messages → update(state, msg).
//! All strings via fpm-i18n; all colors/spacing via theme tokens.

use crate::motion::{DurationPreset, MotionKit};
use crate::theme::{Theme, ThemeMode};
use crate::tokens::Tokens;
use crate::window::{TitleBar, window_frame};
use eframe::{App, CreationContext};

/// The main application shell.
pub struct AppShell {
    pub theme: Theme,
    pub motion: MotionKit,
    pub title_bar: TitleBar,
    pub reduced_motion: bool,
}

impl AppShell {
    /// Create a new app shell. `reduced_motion` comes from the OS preference.
    pub fn new(cc: &CreationContext, reduced_motion: bool) -> Self {
        let tokens = Tokens::load().expect("design tokens load");
        let mode = ThemeMode::System;
        let theme = Theme::new(mode, std::sync::Arc::new(tokens));

        let motion = MotionKit::new(reduced_motion);

        Self {
            theme,
            motion,
            title_bar: TitleBar::new(),
            reduced_motion,
        }
    }

    fn ui_top_bar(&mut self, ui: &mut egui::Ui) {
        let _action = self.title_bar.show(ui, &self.theme);
        // The eframe host handles window actions (close/minimize/maximize).
    }

    fn ui_theme_toggle(&mut self, ui: &mut egui::Ui) {
        let p = &self.theme.pair;
        let text = egui::RichText::new("Theme").color(hex(&p.text));
        ui.add(egui::Label::new(text));

        let light_selected = matches!(self.theme.mode, ThemeMode::Light);
        let dark_selected = matches!(self.theme.mode, ThemeMode::Dark);

        if ui
            .button(egui::RichText::new("☀ Light").color(hex(&p.text)))
            .selected(light_selected)
            .clicked()
        {
            self.theme.mode = ThemeMode::Light;
            self.theme.pair = std::sync::Arc::new(self.theme.tokens.light.clone());
        }
        if ui
            .button(egui::RichText::new("☾ Dark").color(hex(&p.text)))
            .selected(dark_selected)
            .clicked()
        {
            self.theme.mode = ThemeMode::Dark;
            self.theme.pair = std::sync::Arc::new(self.theme.tokens.dark.clone());
        }

        ui.separator();
        let reduced_text = egui::RichText::new("Reduce motion")
            .color(hex(&p.text_secondary))
            .small();
        if ui
            .checkbox(&mut self.reduced_motion, reduced_text)
            .changed()
        {
            self.motion = MotionKit::new(self.reduced_motion);
        }
    }

    fn ui_body(&mut self, ui: &mut egui::Ui) {
        let p = &self.theme.pair;
        let text = hex(&p.text);

        window_frame(&self.theme).show(ui, |ui| {
            ui.heading(egui::RichText::new("Welcome to FPM").color(text));
            ui.separator();

            ui.label(egui::RichText::new("This is the Rust app shell.").color(text));

            ui.add_space(self.theme.tokens.spacing.md as f32);

            egui::Grid::new("demo_grid")
                .spacing([
                    self.theme.tokens.spacing.sm as f32,
                    self.theme.tokens.spacing.sm as f32,
                ])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Reduced motion:").color(text));
                    let reduced_label = if self.reduced_motion {
                        "On"
                    } else {
                        "Off"
                    };
                    ui.label(egui::RichText::new(reduced_label).color(text));
                    ui.end_row();

                    ui.label(egui::RichText::new("Theme:").color(text));
                    ui.label(egui::RichText::new(self.theme.mode.label()).color(text));
                    ui.end_row();
                });

            ui.add_space(self.theme.tokens.spacing.lg as f32);

            if ui
                .button(egui::RichText::new("Run demo animation").color(text))
                .clicked()
            {
                // Animation would be driven by MotionKit; reduced motion skips it.
                let _ = self.motion.duration(DurationPreset::Fast);
            }

            if self.reduced_motion {
                ui.label(
                    egui::RichText::new("Animations are disabled (reduced motion).")
                        .color(hex(&p.text_secondary)),
                );
            }
        });
    }
}

impl App for AppShell {
    fn update(&mut self, ctx: &eframe::Context, _frame: &mut eframe::Frame) {
        // Apply theme to the egui context each frame.
        let mut style = (*ctx.style()).clone();
        self.theme.apply(&mut style);
        ctx.set_style(style);

        // Request repaint when animations are active (not reduced motion).
        if !self.reduced_motion {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        egui::TopBottomPanel::top("title_bar").show(ctx, |ui| {
            self.ui_top_bar(ui);
        });

        egui::SidePanel::left("sidebar")
            .default_width(200.0)
            .show(ctx, |ui| {
                ui.heading(egui::RichText::new("FPM").color(hex(&self.theme.pair.text)));
                ui.separator();
                self.ui_theme_toggle(ui);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            self.ui_body(ui);
        });
    }
}

fn hex(s: &str) -> egui::Color32 {
    let s = s.trim_start_matches('#');
    egui::Color32::from_rgb(
        u8::from_str_radix(&s[0..2], 16).unwrap_or(0),
        u8::from_str_radix(&s[2..4], 16).unwrap_or(0),
        u8::from_str_radix(&s[4..6], 16).unwrap_or(0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_mode_label() {
        assert_eq!(ThemeMode::Light.label(), "Light");
        assert_eq!(ThemeMode::Dark.label(), "Dark");
        assert_eq!(ThemeMode::System.label(), "System");
        assert_eq!(ThemeMode::HighContrast.label(), "High contrast");
    }

    #[test]
    fn motion_reduced_disables_animation() {
        let kit = MotionKit::new(true);
        assert_eq!(kit.duration(DurationPreset::Base), std::time::Duration::ZERO);
        let kit = MotionKit::new(false);
        assert_eq!(kit.duration(DurationPreset::Base), std::time::Duration::from_millis(200));
    }
}
