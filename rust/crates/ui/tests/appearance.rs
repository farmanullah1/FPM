// SPDX-License-Identifier: GPL-3.0-or-later
//! Appearance, accent contrast gate and theme schema tests for `fpm-ui` (card V10-R1-09).

use fpm_ui::{
    ACCENT_PRESETS, DEFAULT_ACCENT, DEFAULT_FPMTHEME_JSON, THEME_SCHEMA_JSON, ThemeDensity,
    ThemeError, ThemeIconPack, ThemeModeName, ThemeMotion, accent_passes, accent_text_for,
    accent_theme, check_accent, clamp_window_size, contrast_ratio, density_scale, is_hex_colour,
    parse_theme, validate_font_scale, validate_window_position, validate_window_size,
};
use serde_json::Value;

#[test]
fn default_theme_file_parses_and_matches_solar_gold() {
    let theme = parse_theme(DEFAULT_FPMTHEME_JSON).expect("default.fpmtheme must be valid");
    assert_eq!(theme.schema, 1);
    assert_eq!(theme.name, "Solar gold");
    assert_eq!(theme.mode, ThemeModeName::System);
    assert_eq!(theme.accent, DEFAULT_ACCENT);
    assert_eq!(theme.density, Some(ThemeDensity::Standard));
    assert_eq!(theme.font_scale, Some(1.0));
    assert_eq!(theme.radius, Some(10));
    assert_eq!(theme.motion, Some(ThemeMotion::Full));
    assert_eq!(theme.icon_pack, Some(ThemeIconPack::ThreeD));
    let window = theme.window.expect("window defaults");
    assert_eq!(window.width, Some(1100));
    assert_eq!(window.height, Some(720));
    assert_eq!(window.remember_last, Some(true));
    assert!(check_accent(&theme.accent).ok);
}

#[test]
fn theme_schema_file_lists_required_fields_and_enums() {
    let schema: Value = serde_json::from_str(THEME_SCHEMA_JSON).expect("schema JSON");
    let required = schema["required"].as_array().unwrap();
    for key in ["schema", "name", "mode", "accent"] {
        assert!(required.iter().any(|value| value == key), "missing {key}");
    }
    let properties = &schema["properties"];
    assert_eq!(properties["schema"]["const"], 1);
    assert_eq!(
        properties["density"]["enum"],
        serde_json::json!(["compact", "standard", "roomy"])
    );
    assert_eq!(
        properties["mode"]["enum"],
        serde_json::json!(["light", "dark", "system", "high-contrast"])
    );
    assert_eq!(properties["font_scale"]["minimum"], 0.8);
    assert_eq!(properties["font_scale"]["maximum"], 1.5);
}

#[test]
fn theme_file_rules_reject_bad_values() {
    let base = r##"{"schema":1,"name":"Test","mode":"dark","accent":"#0078D4"}"##;
    assert!(parse_theme(base).is_ok());

    let wrong_schema = base.replace("\"schema\":1", "\"schema\":2");
    assert_eq!(parse_theme(&wrong_schema), Err(ThemeError::Schema(2)));

    let bad_accent = base.replace("#0078D4", "blue");
    assert!(matches!(
        parse_theme(&bad_accent),
        Err(ThemeError::Field {
            field: "accent",
            ..
        })
    ));

    let long_name = base.replace("Test", &"x".repeat(41));
    assert!(matches!(
        parse_theme(&long_name),
        Err(ThemeError::Field { field: "name", .. })
    ));

    let bad_scale = base.replace("\"accent\"", "\"font_scale\":1.8,\"accent\"");
    assert!(matches!(
        parse_theme(&bad_scale),
        Err(ThemeError::Field {
            field: "font_scale",
            ..
        })
    ));

    let bad_radius = base.replace("\"accent\"", "\"radius\":25,\"accent\"");
    assert!(matches!(
        parse_theme(&bad_radius),
        Err(ThemeError::Field {
            field: "radius",
            ..
        })
    ));

    let bad_width = base.replace("\"accent\"", "\"window\":{\"width\":200},\"accent\"");
    assert!(matches!(
        parse_theme(&bad_width),
        Err(ThemeError::Field {
            field: "window.width",
            ..
        })
    ));

    let bad_height = base.replace("\"accent\"", "\"window\":{\"height\":100},\"accent\"");
    assert!(matches!(
        parse_theme(&bad_height),
        Err(ThemeError::Field {
            field: "window.height",
            ..
        })
    ));

    let duplicate_cards = base.replace(
        "\"accent\"",
        "\"home_cards\":[\"boost\",\"boost\"],\"accent\"",
    );
    assert!(matches!(
        parse_theme(&duplicate_cards),
        Err(ThemeError::Field {
            field: "home_cards",
            ..
        })
    ));

    let unknown = base.replace("\"accent\"", "\"extra\":true,\"accent\"");
    assert!(matches!(parse_theme(&unknown), Err(ThemeError::Json(_))));
}

#[test]
fn every_accent_preset_passes_the_contrast_gate() {
    for preset in ACCENT_PRESETS {
        let report = check_accent(preset.hex);
        assert!(
            report.ok,
            "{} ({}) failed: {}",
            preset.name, preset.hex, report.reason
        );
        assert!(
            report.ratio >= 4.5,
            "{} ratio {}",
            preset.name,
            report.ratio
        );
        assert_eq!(report.reason, "");
        assert!(is_hex_colour(&report.theme.accent));
    }
    assert!(
        ACCENT_PRESETS
            .iter()
            .any(|preset| preset.hex == DEFAULT_ACCENT)
    );
    let ids: Vec<&str> = ACCENT_PRESETS.iter().map(|preset| preset.id).collect();
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(ids.len(), unique.len(), "preset ids must be unique");
}

#[test]
fn solar_gold_uses_dark_text_and_light_accent_uses_white_text() {
    assert_eq!(accent_text_for("#F5A300"), Some("#121212"));
    assert_eq!(accent_text_for("#0078D4"), Some("#FFFFFF"));
    let gold = accent_theme("#f5a300").expect("valid accent");
    assert_eq!(gold.accent, "#F5A300");
    assert_eq!(gold.accent_text, "#121212");
    assert_ne!(gold.accent_hover, "");
    let ocean = accent_theme("#0078D4").expect("valid accent");
    assert_eq!(ocean.accent_text, "#FFFFFF");
    assert_eq!(accent_theme("nope"), None);
}

#[test]
fn accent_gate_rejects_unreadable_colour_and_keeps_default() {
    // #808080 passes on its base shade but its pressed shade drops below 4.5:1 with dark text.
    let report = check_accent("#808080");
    assert!(!report.ok, "expected #808080 to fail the gate");
    assert!(
        report.reason.starts_with("Hard to read:"),
        "{}",
        report.reason
    );
    assert!(report.ratio < 4.5, "ratio {}", report.ratio);
    assert!(!accent_passes("#808080"));

    let invalid = check_accent("not-a-colour");
    assert!(!invalid.ok);
    assert_eq!(invalid.reason, "Use a colour like #F5A300.");
    assert_eq!(invalid.theme.accent, DEFAULT_ACCENT);
    assert_eq!(invalid.theme.accent_text, "#121212");

    let valid = check_accent(" #005a9e ");
    assert!(valid.ok, "{}", valid.reason);
    assert_eq!(valid.theme.accent, "#005A9E");
    assert!(contrast_ratio(&valid.theme.accent_text, &valid.theme.accent).unwrap() >= 4.5);
}

#[test]
fn font_scale_and_density_rules() {
    assert!(validate_font_scale(80).is_ok());
    assert!(validate_font_scale(100).is_ok());
    assert!(validate_font_scale(150).is_ok());
    assert!(validate_font_scale(79).is_err());
    assert!(validate_font_scale(151).is_err());
    assert!((density_scale("compact") - 0.9).abs() < f64::EPSILON);
    assert!((density_scale("standard") - 1.0).abs() < f64::EPSILON);
    assert!((density_scale("roomy") - 1.1).abs() < f64::EPSILON);
}

#[test]
fn window_defaults_validate_and_clamp() {
    assert_eq!(validate_window_size(1100.0, 720.0), Ok((1100.0, 720.0)));
    assert_eq!(validate_window_size(1100.4, 720.6), Ok((1100.0, 721.0)));
    assert!(validate_window_size(359.0, 720.0).is_err());
    assert!(validate_window_size(1100.0, 479.0).is_err());
    assert!(validate_window_size(3841.0, 720.0).is_err());
    assert!(validate_window_size(f64::NAN, 720.0).is_err());

    assert!(validate_window_position(None, None).is_ok());
    assert!(validate_window_position(Some(20.0), Some(-10.0)).is_ok());
    assert!(validate_window_position(Some(200_000.0), None).is_err());
    assert!(validate_window_position(None, Some(f64::INFINITY)).is_err());

    assert_eq!(clamp_window_size(10.0, 9999.0), (360.0, 2160.0));
    assert_eq!(clamp_window_size(f64::NAN, 0.0), (1100.0, 720.0));
    assert_eq!(clamp_window_size(1000.0, 700.0), (1000.0, 700.0));
}

#[test]
fn shipped_tokens_accent_matches_default_theme_accent() {
    let tokens = fpm_ui::parse_design_tokens(fpm_ui::DESIGN_TOKENS_JSON).unwrap();
    let theme = parse_theme(DEFAULT_FPMTHEME_JSON).unwrap();
    assert_eq!(tokens.light.accent, theme.accent);
    assert_eq!(tokens.dark.accent, theme.accent);
}
