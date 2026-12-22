// SPDX-License-Identifier: GPL-3.0-or-later
//! Appearance state and commands (card V10-R1-09): accent contrast gate, density, font scale,
//! window defaults and last-window remembering.

use fpm_settings::{AppSettings, LoadedSettings, SettingsStore, ThemeMode};
use fpm_ui::{
    ACCENT_PRESETS, DEFAULT_ACCENT, check_accent as gate_check_accent, clamp_window_size,
    density_scale, validate_font_scale, validate_window_position, validate_window_size,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::shell;

fn theme_mode_value(mode: ThemeMode) -> i32 {
    match mode {
        ThemeMode::Light => 1,
        ThemeMode::Dark => 2,
        ThemeMode::Default | ThemeMode::System => 3,
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn report_accent(settings: &AppSettings) -> fpm_ui::AccentReport {
    let report = gate_check_accent(&settings.accent_color);
    if report.ok {
        report
    } else {
        gate_check_accent(DEFAULT_ACCENT)
    }
}

/// Appearance JSON for the web front end: resolved accent shades, density, font scale, window
/// defaults and the accent presets.
pub fn appearance_json(settings: &AppSettings) -> Value {
    let report = report_accent(settings);
    let density = settings.density.as_str();
    let presets: Vec<Value> = ACCENT_PRESETS
        .iter()
        .map(|preset| {
            let preset_report = gate_check_accent(preset.hex);
            json!({
                "id": preset.id,
                "name": preset.name,
                "hex": preset_report.theme.accent,
                "ratio": round2(preset_report.ratio)
            })
        })
        .collect();
    json!({
        "themeMode": theme_mode_value(settings.theme),
        "accent": report.theme.accent,
        "accentHover": report.theme.accent_hover,
        "accentActive": report.theme.accent_active,
        "accentText": report.theme.accent_text,
        "accentOk": report.ok,
        "accentRatio": round2(report.ratio),
        "density": density,
        "densityScale": density_scale(density),
        "fontScalePercent": settings.font_scale_percent,
        "windowWidth": settings.main_window_width,
        "windowHeight": settings.main_window_height,
        "windowX": settings.main_window_left,
        "windowY": settings.main_window_top,
        "windowRemember": settings.remember_window_position,
        "windowMaximized": settings.main_window_maximized,
        "presets": presets
    })
}

/// JSON report for the accent contrast gate (`{ok, ratio, reason, accent, accentHover, ...}`).
pub fn check_accent(colour: &str) -> String {
    let report = gate_check_accent(colour);
    json!({
        "ok": report.ok,
        "ratio": round2(report.ratio),
        "reason": report.reason,
        "accent": report.theme.accent,
        "accentHover": report.theme.accent_hover,
        "accentActive": report.theme.accent_active,
        "accentText": report.theme.accent_text
    })
    .to_string()
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
struct AppearanceRequest {
    reset: bool,
    theme: Option<i32>,
    accent: Option<String>,
    density: Option<String>,
    font_scale_percent: Option<u16>,
    window: Option<WindowRequest>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WindowRequest {
    width: f64,
    height: f64,
    x: Option<f64>,
    y: Option<f64>,
    remember: bool,
    maximized: bool,
}

fn reset_appearance(settings: &mut AppSettings) {
    let defaults = AppSettings::default();
    settings.theme = defaults.theme;
    settings.accent_color = defaults.accent_color;
    settings.density = defaults.density;
    settings.font_scale_percent = defaults.font_scale_percent;
    settings.main_window_width = defaults.main_window_width;
    settings.main_window_height = defaults.main_window_height;
    settings.main_window_left = defaults.main_window_left;
    settings.main_window_top = defaults.main_window_top;
    settings.main_window_maximized = defaults.main_window_maximized;
    settings.remember_window_position = defaults.remember_window_position;
}

fn apply_request(settings: &mut AppSettings, request: &AppearanceRequest) -> Result<(), String> {
    if request.reset {
        reset_appearance(settings);
        return Ok(());
    }
    if let Some(theme) = request.theme {
        settings.theme = match theme {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            3 => ThemeMode::System,
            _ => return Err("Unknown theme mode.".to_owned()),
        };
    }
    if let Some(accent) = request.accent.as_deref() {
        let report = gate_check_accent(accent);
        if !report.ok {
            return Err(report.reason);
        }
        settings.accent_color = report.theme.accent;
    }
    if let Some(density) = request.density.as_deref() {
        settings.density = fpm_settings::Density::parse(&density.to_ascii_lowercase())
            .ok_or_else(|| format!("Unknown density {density}."))?;
    }
    if let Some(percent) = request.font_scale_percent {
        validate_font_scale(percent)?;
        settings.font_scale_percent = percent;
    }
    if let Some(window) = &request.window {
        let (width, height) = validate_window_size(window.width, window.height)?;
        validate_window_position(window.x, window.y)?;
        settings.main_window_width = width;
        settings.main_window_height = height;
        settings.main_window_left = window.x;
        settings.main_window_top = window.y;
        settings.remember_window_position = window.remember;
        settings.main_window_maximized = window.maximized;
    }
    Ok(())
}

/// Applies an appearance request (`{reset, theme, accent, density, fontScalePercent, window}`),
/// validates it, saves settings and returns the refreshed shell data.
///
/// # Errors
///
/// Returns a plain message for bad request JSON, a failing contrast/schema rule or a failed save.
pub fn save_appearance(request: &str) -> Result<String, String> {
    let request: AppearanceRequest = serde_json::from_str(request)
        .map_err(|error| format!("bad appearance request: {error}"))?;
    let store = shell::settings_store();
    let loaded = store.load();
    let mut settings = loaded.settings;
    apply_request(&mut settings, &request)?;
    store.save(&settings).map_err(|error| error.to_string())?;
    shell::state_json_for(&settings)
}

/// Restores the saved window size, position and maximised state at startup.
pub fn apply_window_settings(window: &tauri::WebviewWindow) {
    let loaded = shell::settings_store().load();
    let settings = &loaded.settings;
    let (width, height) =
        clamp_window_size(settings.main_window_width, settings.main_window_height);
    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(width, height)));
    if let (Some(x), Some(y)) = (settings.main_window_left, settings.main_window_top)
        && x.is_finite()
        && y.is_finite()
    {
        let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, y)));
    }
    if settings.main_window_maximized {
        let _ = window.maximize();
    }
}

/// Saves the current window size and position on close when "remember last" is on.
pub fn remember_window_bounds(window: &tauri::Window) {
    let store: SettingsStore = shell::settings_store();
    let loaded: LoadedSettings = store.load();
    let mut settings = loaded.settings;
    if !settings.remember_window_position {
        return;
    }
    let Ok(maximized) = window.is_maximized() else {
        return;
    };
    settings.main_window_maximized = maximized;
    if !maximized {
        let scale = window.scale_factor().unwrap_or(1.0);
        let Ok(size) = window.outer_size() else {
            return;
        };
        let Ok(position) = window.outer_position() else {
            return;
        };
        if scale <= 0.0 {
            return;
        }
        let width = f64::from(size.width) / scale;
        let height = f64::from(size.height) / scale;
        let Ok((width, height)) = validate_window_size(width, height) else {
            return;
        };
        let left = f64::from(position.x) / scale;
        let top = f64::from(position.y) / scale;
        if validate_window_position(Some(left), Some(top)).is_err() {
            return;
        }
        settings.main_window_width = width;
        settings.main_window_height = height;
        settings.main_window_left = Some(left);
        settings.main_window_top = Some(top);
    }
    let _ = store.save(&settings);
}
