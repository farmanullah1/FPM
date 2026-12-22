// SPDX-License-Identifier: GPL-3.0-or-later
//! Appearance settings schema tests for `fpm-settings` (card V10-R1-09).

use std::fs;

use fpm_settings::{AppSettings, Density, SettingsStore, SettingsTarget, ThemeMode};
use serde_json::json;
use tempfile::TempDir;

fn store() -> (TempDir, SettingsStore) {
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });
    (tmp, store)
}

#[test]
fn appearance_defaults_match_solar_gold() {
    let settings = AppSettings::default();
    assert_eq!(settings.accent_color, "#F5A300");
    assert_eq!(settings.density, Density::Standard);
    assert_eq!(settings.font_scale_percent, 100);
    assert_eq!(settings.main_window_width, 1100.0);
    assert_eq!(settings.main_window_height, 720.0);
    assert_eq!(settings.main_window_left, None);
    assert_eq!(settings.main_window_top, None);
    assert!(!settings.main_window_maximized);
    assert!(settings.remember_window_position);
    assert_eq!(settings.theme, ThemeMode::System);
}

#[test]
fn appearance_round_trips_and_serializes_csharp_compatible_fields() {
    let (_tmp, store) = store();
    let settings = AppSettings {
        theme: ThemeMode::Dark,
        accent_color: "#0078D4".to_owned(),
        density: Density::Roomy,
        font_scale_percent: 125,
        main_window_width: 980.0,
        main_window_height: 700.0,
        main_window_left: Some(40.0),
        main_window_top: Some(60.0),
        main_window_maximized: true,
        remember_window_position: false,
        ..AppSettings::default()
    };
    store.save(&settings).unwrap();

    let text = fs::read_to_string(store.settings_path()).unwrap();
    assert!(text.contains("\"AccentColor\": \"#0078D4\""));
    assert!(text.contains("\"Density\": 2"));
    assert!(text.contains("\"FontScalePercent\": 125"));
    assert!(text.contains("\"MainWindowWidth\": 980.0"));
    assert!(text.contains("\"MainWindowHeight\": 700.0"));
    assert!(text.contains("\"MainWindowLeft\": 40.0"));
    assert!(text.contains("\"MainWindowTop\": 60.0"));
    assert!(text.contains("\"MainWindowMaximized\": true"));
    assert!(text.contains("\"RememberWindowPosition\": false"));

    let loaded = store.load().settings;
    assert_eq!(loaded.theme, ThemeMode::Dark);
    assert_eq!(loaded.accent_color, "#0078D4");
    assert_eq!(loaded.density, Density::Roomy);
    assert_eq!(loaded.font_scale_percent, 125);
    assert_eq!(loaded.main_window_width, 980.0);
    assert_eq!(loaded.main_window_height, 700.0);
    assert_eq!(loaded.main_window_left, Some(40.0));
    assert_eq!(loaded.main_window_top, Some(60.0));
    assert!(loaded.main_window_maximized);
    assert!(!loaded.remember_window_position);
}

#[test]
fn csharp_density_numbers_and_missing_fields_are_read() {
    let (_tmp, store) = store();
    let fixture = json!({
        "SchemaVersion": 1,
        "Density": 1,
        "MainWindowWidth": 462.0,
        "MainWindowHeight": 681.0,
        "MainWindowLeft": 12.0,
        "MainWindowTop": 34.0,
        "MainWindowMaximized": true
    });
    fs::write(
        store.settings_path(),
        serde_json::to_string(&fixture).unwrap(),
    )
    .unwrap();
    let loaded = store.load();
    assert!(loaded.notice.is_none());
    assert_eq!(loaded.settings.density, Density::Compact);
    assert_eq!(loaded.settings.main_window_width, 462.0);
    assert_eq!(loaded.settings.main_window_height, 681.0);
    assert_eq!(loaded.settings.main_window_left, Some(12.0));
    assert_eq!(loaded.settings.main_window_top, Some(34.0));
    assert!(loaded.settings.main_window_maximized);
    // Fields added in R1-09 fall back to their defaults.
    assert_eq!(loaded.settings.accent_color, "#F5A300");
    assert_eq!(loaded.settings.font_scale_percent, 100);
    assert!(loaded.settings.remember_window_position);
}

#[test]
fn density_names_and_unknown_values_are_handled() {
    for (text, expected) in [
        ("compact", Density::Compact),
        ("standard", Density::Standard),
        ("roomy", Density::Roomy),
    ] {
        assert_eq!(Density::parse(text), Some(expected));
        assert_eq!(expected.as_str(), text);
    }
    assert_eq!(Density::parse("huge"), None);

    let (_tmp, store) = store();
    fs::write(
        store.settings_path(),
        r#"{"SchemaVersion":1,"Density":"compact"}"#,
    )
    .unwrap();
    assert_eq!(store.load().settings.density, Density::Compact);
    fs::write(store.settings_path(), r#"{"SchemaVersion":1,"Density":99}"#).unwrap();
    assert_eq!(store.load().settings.density, Density::Standard);
}
