// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for `fpm-ui`.

use fpm_ui::{
    ContrastLevel, DESIGN_TOKENS_JSON, DurationPreset, MotionEnvironment, MotionKit, MotionLevel,
    MotionPolicy, Tokens, check_contrast, contrast_ratio, meets_contrast, parse_design_tokens,
};

#[test]
fn motion_none_when_system_animations_disabled() {
    let env = MotionEnvironment {
        system_animations_enabled: false,
        ..MotionEnvironment::default()
    };
    assert_eq!(MotionPolicy::resolve(&env), MotionLevel::None);
}

#[test]
fn motion_reduced_when_reduce_motion() {
    let env = MotionEnvironment {
        reduce_motion: true,
        ..MotionEnvironment::default()
    };
    assert_eq!(MotionPolicy::resolve(&env), MotionLevel::Reduced);
}

#[test]
fn motion_full_when_all_enabled() {
    assert_eq!(
        MotionPolicy::resolve(&MotionEnvironment::default()),
        MotionLevel::Full
    );
}

#[test]
fn motion_allows_fades_and_transforms() {
    assert!(MotionPolicy::allows_fades(MotionLevel::Reduced));
    assert!(!MotionPolicy::allows_transforms(MotionLevel::Reduced));
    assert!(MotionPolicy::allows_transforms(MotionLevel::Full));
}

#[test]
fn motion_duration_zero_when_none() {
    assert_eq!(
        MotionPolicy::duration(MotionLevel::None, MotionPolicy::STANDARD_DURATION),
        std::time::Duration::ZERO
    );
}

#[test]
fn motion_stagger_delay_caps_at_12() {
    assert_eq!(
        MotionPolicy::stagger_delay(0, None),
        std::time::Duration::ZERO
    );
    assert_eq!(
        MotionPolicy::stagger_delay(1, None),
        MotionPolicy::STAGGER_STEP
    );
    assert_eq!(
        MotionPolicy::stagger_delay(100, None),
        MotionPolicy::STAGGER_STEP * 11
    );
}

#[test]
fn contrast_ratio_black_white_is_21() {
    let r = contrast_ratio("#000000", "#FFFFFF").unwrap();
    assert!((r - 21.0).abs() < 0.01);
}

#[test]
fn contrast_meets_body() {
    assert!(meets_contrast("#1F1F1F", "#FFFFFF", ContrastLevel::Body));
    assert!(!meets_contrast("#CCCCCC", "#FFFFFF", ContrastLevel::Body));
}

#[test]
fn design_tokens_file_matches_solar_gold_defaults() {
    let parsed = parse_design_tokens(DESIGN_TOKENS_JSON).expect("shipped tokens.json must parse");
    assert_eq!(parsed, Tokens::solar_gold());
}

#[test]
fn design_tokens_pass_the_contrast_gate() {
    let parsed = parse_design_tokens(DESIGN_TOKENS_JSON).expect("shipped tokens.json must parse");
    check_contrast(&parsed).expect("documented pairs must meet WCAG AA");
}

#[test]
fn design_tokens_reject_a_wrong_schema() {
    let wrong = DESIGN_TOKENS_JSON.replacen("\"schema\": 1", "\"schema\": 2", 1);
    assert!(parse_design_tokens(&wrong).is_err());
}

#[test]
fn design_tokens_reject_a_bad_colour() {
    let wrong = DESIGN_TOKENS_JSON.replacen("\"accent\": \"#F5A300\"", "\"accent\": \"gold\"", 1);
    assert!(parse_design_tokens(&wrong).is_err());
}

#[test]
fn design_tokens_reject_unknown_fields() {
    let wrong = DESIGN_TOKENS_JSON.replacen("\"name\":", "\"extra\": true, \"name\":", 1);
    assert!(parse_design_tokens(&wrong).is_err());
}

#[test]
fn motion_kit_uses_the_preset_when_motion_is_on() {
    let kit = MotionKit::new(false);
    assert_eq!(
        kit.duration(DurationPreset::Micro),
        MotionPolicy::MICRO_DURATION
    );
    assert_eq!(
        kit.duration(DurationPreset::Hero),
        MotionPolicy::HERO_DURATION
    );
}

#[test]
fn motion_kit_is_zero_when_reduced() {
    let kit = MotionKit::new(true);
    assert!(kit.is_reduced());
    assert_eq!(
        kit.duration(DurationPreset::Base),
        std::time::Duration::ZERO
    );
}
